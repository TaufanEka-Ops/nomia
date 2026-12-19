//! Scheduled job runner and automation engine (`Tahap 3-D`).
//!
//! Drains due `doc_scheduled_job_type` rows with `FOR UPDATE SKIP LOCKED`, executes built-in
//! handlers for Auto Repeat and Assignment Rule, updates `last_execution`, and records
//! `doc_scheduled_job_log` entries.

use std::sync::Arc;
use std::time::Duration as StdDuration;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Datelike, Duration, Months, NaiveDate, Timelike, Utc};
use countimo_metadata::{
    DoctypeSpec, EntityKind, EvalContext, ExprKind, FieldType, MetadataRegistry, SafeExpr,
};
use countimo_rbac::AuthorizedTx;
use countimo_types::PermissionAction;
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::{Map, Value, json};
use sqlx::{PgConnection, PgPool, Row};
use uuid::Uuid;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;

const AUTO_REPEAT_METHOD: &str = "countimo.automation.process_auto_repeat";
const ASSIGNMENT_RULE_METHOD: &str = "countimo.automation.apply_assignment_rules";
const DEPRECIATION_METHOD: &str = "countimo.assets.post_depreciation_entries";
const DEPRECIATION_METHOD_ALIAS: &str =
    "erpnext.assets.doctype.asset.depreciation.post_depreciation_entries";

/// Router for scheduled automation jobs.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/automation/jobs", get(list_jobs))
        .route("/api/v1/automation/jobs/drain", post(drain_jobs))
        .route("/api/v1/automation/jobs/pending", get(list_pending_jobs))
}

#[derive(Debug, Clone, Serialize)]
pub struct JobOutcome {
    pub job: String,
    pub status: String,
    pub details: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DrainSummary {
    pub succeeded: u64,
    pub failed: u64,
    pub jobs: Vec<JobOutcome>,
}

/// Runs one deterministic scheduler drain cycle on an existing connection/transaction.
async fn drain_due_scheduled_jobs_on_conn(
    conn: &mut PgConnection,
    registry: &MetadataRegistry,
) -> Result<DrainSummary, ServerError> {
    let now = Utc::now();
    let candidate_names: Vec<String> = {
        let rows = sqlx::query(
            "SELECT name, frequency, cron_format, last_execution \
             FROM doc_scheduled_job_type \
             WHERE stopped = FALSE \
             ORDER BY name ASC \
             FOR UPDATE SKIP LOCKED",
        )
        .fetch_all(&mut *conn)
        .await?;
        let mut names = Vec::new();
        for row in rows {
            let name: String = row.try_get("name")?;
            let frequency: Option<String> = row.try_get("frequency")?;
            let cron_format: Option<String> = row.try_get("cron_format")?;
            let last_execution: Option<DateTime<Utc>> = row.try_get("last_execution")?;
            if is_job_due(
                frequency.as_deref(),
                cron_format.as_deref(),
                last_execution,
                now,
            ) {
                names.push(name);
            }
        }
        names
    };

    let mut summary = DrainSummary::default();
    for job_name in candidate_names {
        let row = sqlx::query(
            "SELECT method, frequency, cron_format, create_log, last_execution \
             FROM doc_scheduled_job_type \
             WHERE name = $1 AND stopped = FALSE \
             FOR UPDATE SKIP LOCKED",
        )
        .bind(&job_name)
        .fetch_optional(&mut *conn)
        .await?;
        let Some(row) = row else {
            continue;
        };
        let method: Option<String> = row.try_get("method")?;
        let frequency: Option<String> = row.try_get("frequency")?;
        let cron_format: Option<String> = row.try_get("cron_format")?;
        let create_log: bool = row.try_get("create_log")?;
        let last_execution: Option<DateTime<Utc>> = row.try_get("last_execution")?;
        if !is_job_due(
            frequency.as_deref(),
            cron_format.as_deref(),
            last_execution,
            Utc::now(),
        ) {
            continue;
        }

        let method = method.unwrap_or_default();
        sqlx::query("SAVEPOINT countimo_job")
            .execute(&mut *conn)
            .await?;
        let outcome = execute_job_handler(&mut *conn, registry, &method).await;
        match outcome {
            Ok(details) => {
                sqlx::query("RELEASE SAVEPOINT countimo_job")
                    .execute(&mut *conn)
                    .await?;
                sqlx::query(
                    "UPDATE doc_scheduled_job_type \
                     SET last_execution = NOW(), modified = NOW() \
                     WHERE name = $1",
                )
                .bind(&job_name)
                .execute(&mut *conn)
                .await?;
                if create_log {
                    insert_job_log(&mut *conn, &job_name, "Complete", &details, None).await?;
                }
                summary.succeeded += 1;
                summary.jobs.push(JobOutcome {
                    job: job_name,
                    status: "Complete".to_owned(),
                    details,
                });
            }
            Err(err) => {
                let message = err.to_string();
                sqlx::query("ROLLBACK TO SAVEPOINT countimo_job")
                    .execute(&mut *conn)
                    .await?;
                sqlx::query("RELEASE SAVEPOINT countimo_job")
                    .execute(&mut *conn)
                    .await?;
                sqlx::query(
                    "UPDATE doc_scheduled_job_type \
                     SET last_execution = NOW(), modified = NOW() \
                     WHERE name = $1",
                )
                .bind(&job_name)
                .execute(&mut *conn)
                .await?;
                if create_log {
                    insert_job_log(&mut *conn, &job_name, "Failed", &message, Some(&message))
                        .await?;
                }
                summary.failed += 1;
                summary.jobs.push(JobOutcome {
                    job: job_name,
                    status: "Failed".to_owned(),
                    details: message,
                });
            }
        }
    }
    Ok(summary)
}

/// Runs one deterministic scheduler drain cycle in a system transaction.
pub async fn drain_due_scheduled_jobs(
    pool: &PgPool,
    registry: &MetadataRegistry,
) -> Result<DrainSummary, ServerError> {
    let mut tx = pool.begin().await?;
    let summary = drain_due_scheduled_jobs_on_conn(&mut tx, registry).await?;
    tx.commit().await?;
    Ok(summary)
}

/// Drains due jobs once and returns the number of successful jobs.
pub async fn drain_scheduled_jobs_once(
    pool: &PgPool,
    registry: &MetadataRegistry,
) -> Result<u64, ServerError> {
    Ok(drain_due_scheduled_jobs(pool, registry).await?.succeeded)
}

/// Spawns the background scheduler loop with an explicit interval (used by tests).
pub fn spawn_scheduler_with_interval(
    pool: PgPool,
    registry: Arc<MetadataRegistry>,
    interval: StdDuration,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        if interval.is_zero() {
            return;
        }
        let mut ticker = tokio::time::interval(interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            match drain_due_scheduled_jobs(&pool, &registry).await {
                Ok(summary) => {
                    if summary.failed > 0 {
                        tracing::warn!(
                            succeeded = summary.succeeded,
                            failed = summary.failed,
                            "siklus scheduler selesai dengan job gagal"
                        );
                    } else if summary.succeeded > 0 {
                        tracing::info!(
                            succeeded = summary.succeeded,
                            "siklus scheduler menyelesaikan job"
                        );
                    }
                }
                Err(error) => {
                    tracing::error!(%error, "gagal menjalankan siklus scheduler");
                }
            }
        }
    })
}

/// Spawns the production background scheduler loop.
///
/// Interval is configured via `COUNTIMO_SCHEDULER_INTERVAL_SECS` (default `60`; `0` disables it).
pub fn spawn_scheduler(
    pool: PgPool,
    registry: Arc<MetadataRegistry>,
) -> tokio::task::JoinHandle<()> {
    let seconds = std::env::var("COUNTIMO_SCHEDULER_INTERVAL_SECS")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(60);
    spawn_scheduler_with_interval(pool, registry, StdDuration::from_secs(seconds))
}

pub async fn execute_job_handler(
    conn: &mut PgConnection,
    registry: &MetadataRegistry,
    method: &str,
) -> Result<String, ServerError> {
    match method {
        AUTO_REPEAT_METHOD => process_auto_repeat(conn, registry).await,
        ASSIGNMENT_RULE_METHOD => process_assignment_rules(conn, registry).await,
        DEPRECIATION_METHOD | DEPRECIATION_METHOD_ALIAS | "countimo.assets.depreciation" => {
            crate::assets_lifecycle_routes::post_due_depreciation_entries(conn).await
        }
        "countimo.email.flush_queue" | "countimo.email.flush" | "frappe.email.queue.flush" => {
            let (sent, failed) =
                crate::messaging_routes::flush_email_queue_on_conn(conn, Utc::now()).await?;
            Ok(format!("email: {sent} terkirim, {failed} gagal"))
        }
        "countimo.notifications.process"
        | "countimo.notifications.dispatch"
        | "frappe.email.doctype.notification.notification.trigger_notifications" => {
            let (logs, queues) = crate::messaging_routes::process_notifications_on_conn(
                conn,
                Some(registry),
                Utc::now(),
            )
            .await?;
            Ok(format!(
                "notification: {logs} log dibuat, {queues} email diantrekan"
            ))
        }
        "countimo.webhooks.dispatch"
        | "countimo.webhooks.retry_failed"
        | "frappe.integrations.doctype.webhook.webhook.run_webhooks" => {
            let retried = crate::messaging_routes::retry_failed_webhooks_on_conn(conn).await?;
            Ok(format!("webhook: {retried} antrean diproses"))
        }
        "frappe.desk.notifications.clear_notifications" => clear_read_notifications(conn).await,
        "frappe.sessions.clear_expired_sessions" => clear_expired_sessions(conn).await,
        "frappe.desk.page.backups.backups.delete_downloadable_backups" => {
            delete_old_backup_history(conn).await
        }
        "frappe.desk.doctype.event.event.send_event_digest" => send_event_digest(conn).await,
        "frappe.flow.triggers.dispatch_scheduled" => dispatch_scheduled_flow_triggers(conn).await,
        "erpnext.manufacturing.doctype.bom_update_log.bom_update_log.resume_bom_cost_update_jobs" => {
            resume_bom_cost_update_jobs(conn).await
        }
        "erpnext.manufacturing.doctype.bom_update_tool.bom_update_tool.auto_update_latest_price_in_all_boms" => {
            update_latest_prices_in_boms(conn).await
        }
        "erpnext.support.doctype.service_level_agreement.service_level_agreement.fail_overdue_agreements" => {
            fail_overdue_issues(conn).await
        }
        "erpnext.support.doctype.service_level_agreement.service_level_agreement.check_agreement_status" => {
            check_sla_agreement_status(conn).await
        }
        "erpnext.projects.doctype.project.project.update_project_sales_billing" => {
            update_project_sales_billing(conn).await
        }
        "erpnext.projects.doctype.project.project.collect_project_status" => {
            collect_project_status(conn).await
        }
        "erpnext.projects.doctype.project.project.hourly_reminder"
        | "erpnext.projects.doctype.project.project.project_status_update_reminder" => {
            project_status_reminders(conn).await
        }
        "erpnext.projects.doctype.project.project.send_project_status_email_to_users" => {
            send_project_status_emails(conn).await
        }
        "erpnext.crm.doctype.email_campaign.email_campaign.set_email_campaign_status" => {
            set_email_campaign_status(conn).await
        }
        "erpnext.crm.doctype.email_campaign.email_campaign.send_email_to_leads_or_contacts" => {
            send_campaign_emails(conn).await
        }
        "erpnext.crm.doctype.appointment.appointment.handle_expired_unverified_appointments" => {
            expire_unverified_appointments(conn).await
        }
        "erpnext.stock.doctype.serial_no.serial_no.update_maintenance_status" => {
            update_serial_no_maintenance_status(conn).await
        }
        "erpnext.assets.doctype.asset.asset.update_maintenance_status" => {
            update_asset_maintenance_status(conn).await
        }
        "erpnext.assets.doctype.asset_maintenance_log.asset_maintenance_log.update_asset_maintenance_log_status" => {
            update_asset_maintenance_log_status(conn).await
        }
        "erpnext.crm.doctype.contract.contract.update_status_for_contracts" => {
            update_contract_statuses(conn).await
        }
        "erpnext.support.doctype.issue.issue.auto_close_tickets" => auto_close_issues(conn).await,
        "erpnext.crm.doctype.opportunity.opportunity.auto_close_opportunity" => {
            auto_close_opportunities(conn).await
        }
        "erpnext.buying.doctype.supplier_quotation.supplier_quotation.set_expired_status" => {
            set_expired_quotations(conn, "doc_supplier_quotation").await
        }
        "erpnext.selling.doctype.quotation.quotation.set_expired_status" => {
            set_expired_quotations(conn, "doc_quotation").await
        }
        "erpnext.accounts.doctype.fiscal_year.fiscal_year.auto_create_fiscal_year" => {
            auto_create_fiscal_years(conn).await
        }
        "erpnext.crm.utils.open_leads_opportunities_based_on_todays_event" => {
            open_leads_opportunities_from_events(conn).await
        }
        "erpnext.accounts.doctype.process_statement_of_accounts.process_statement_of_accounts.send_auto_email" => {
            send_statement_of_accounts_emails(conn).await
        }
        "erpnext.accounts.doctype.bank_transaction_rule.bank_transaction_rule.scheduler_run_rule_evaluation" => {
            evaluate_bank_transaction_rules(conn).await
        }
        "erpnext.stock.reorder_item.reorder_item" => create_reorder_material_requests(conn).await,
        "erpnext.projects.doctype.task.task.set_tasks_as_overdue" => mark_tasks_overdue(conn).await,
        "erpnext.setup.doctype.email_digest.email_digest.send" => send_email_digests(conn).await,
        "frappe.email.doctype.auto_email_report.auto_email_report.send_daily" => {
            send_auto_email_reports(conn, "Daily").await
        }
        "frappe.email.doctype.auto_email_report.auto_email_report.send_monthly" => {
            send_auto_email_reports(conn, "Monthly").await
        }
        other => Err(ServerError::NotImplemented(format!(
            "handler scheduled job '{other}' tidak dikenali"
        ))),
    }
}

async fn clear_read_notifications(conn: &mut PgConnection) -> Result<String, ServerError> {
    let result = sqlx::query(
        "DELETE FROM doc_notification_log \
         WHERE read = TRUE AND creation < NOW() - INTERVAL '30 days'",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "notification: {} log dibaca dibersihkan",
        result.rows_affected()
    ))
}

async fn clear_expired_sessions(conn: &mut PgConnection) -> Result<String, ServerError> {
    let tokens = sqlx::query(
        "DELETE FROM sys_refresh_token \
         WHERE expires_at < NOW() OR revoked_at IS NOT NULL",
    )
    .execute(&mut *conn)
    .await?;
    let sessions = sqlx::query(
        "UPDATE sys_device_session s \
         SET revoked = TRUE, revoked_at = COALESCE(revoked_at, NOW()) \
         WHERE s.revoked = FALSE AND s.created_at < NOW() - INTERVAL '30 days' \
           AND NOT EXISTS (\
               SELECT 1 FROM sys_refresh_token t \
               WHERE t.session_id = s.session_id AND t.revoked_at IS NULL AND t.expires_at > NOW())",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "sesi: {} token kedaluwarsa dihapus, {} sesi lama dicabut",
        tokens.rows_affected(),
        sessions.rows_affected()
    ))
}

async fn delete_old_backup_history(conn: &mut PgConnection) -> Result<String, ServerError> {
    let result =
        sqlx::query("DELETE FROM sys_backup_history WHERE created_at < NOW() - INTERVAL '30 days'")
            .execute(&mut *conn)
            .await?;
    Ok(format!(
        "backup: {} riwayat lebih dari 30 hari dihapus",
        result.rows_affected()
    ))
}

async fn send_event_digest(conn: &mut PgConnection) -> Result<String, ServerError> {
    let rows = sqlx::query(
        "SELECT e.name, e.subject, e.owner, e.starts_on \
         FROM doc_event e \
         WHERE COALESCE(e.send_reminder, FALSE) = TRUE \
           AND e.starts_on IS NOT NULL \
           AND e.starts_on >= NOW() \
           AND e.starts_on <= NOW() + INTERVAL '24 hours' \
           AND NOT EXISTS (\
               SELECT 1 FROM doc_notification_log l \
               WHERE l.document_type = 'Event' AND l.document_name = e.name \
                 AND l.creation::date = CURRENT_DATE) \
         ORDER BY e.starts_on ASC LIMIT 200",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut created = 0_u64;
    for row in rows {
        let name: String = row.try_get("name")?;
        let subject: Option<String> = row.try_get("subject")?;
        let owner: String = row
            .try_get::<Option<String>, _>("owner")?
            .unwrap_or_else(|| "Administrator".to_owned());
        let starts_on: Option<DateTime<Utc>> = row.try_get("starts_on")?;
        let title = subject.unwrap_or_else(|| format!("Pengingat acara {name}"));
        let message = match starts_on {
            Some(when) => format!("Acara '{}' dimulai pada {when}", title),
            None => format!("Pengingat acara '{title}'"),
        };
        crate::messaging_routes::create_notification_log(
            &mut *conn,
            "Event Digest",
            Some("Event"),
            Some(&title),
            Some(&message),
            "Event",
            &name,
            Some(&owner),
            &owner,
        )
        .await?;
        created += 1;
    }
    Ok(format!("event: {created} digest pengingat dibuat"))
}

async fn dispatch_scheduled_flow_triggers(conn: &mut PgConnection) -> Result<String, ServerError> {
    let now = Utc::now();
    let rows = sqlx::query(
        "SELECT name, cron_expression, last_fired_at \
         FROM doc_flow_trigger \
         WHERE enabled = TRUE AND cron_expression IS NOT NULL \
           AND TRIM(cron_expression) <> '' \
         ORDER BY name ASC FOR UPDATE SKIP LOCKED",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut fired = 0_u64;
    for row in rows {
        let name: String = row.try_get("name")?;
        let cron: String = row.try_get("cron_expression")?;
        let last_fired: Option<DateTime<Utc>> = row.try_get("last_fired_at")?;
        let due =
            last_fired.is_none_or(|last| now.signed_duration_since(last) >= Duration::minutes(1));
        if !due || !cron_matches(&cron, now) {
            continue;
        }
        sqlx::query(
            "UPDATE doc_flow_trigger SET last_fired_at = $2, modified = NOW() WHERE name = $1",
        )
        .bind(&name)
        .bind(now)
        .execute(&mut *conn)
        .await?;
        fired += 1;
    }
    Ok(format!("flow_trigger: {fired} pemicu terjadwal dijalankan"))
}

async fn recalculate_all_bom_costs(conn: &mut PgConnection) -> Result<u64, ServerError> {
    sqlx::query(
        "UPDATE doc_bom_item bi \
         SET rate = COALESCE(NULLIF(i.last_purchase_rate, 0), NULLIF(i.standard_rate, 0), bi.rate, 0), \
             amount = bi.qty * COALESCE(NULLIF(i.last_purchase_rate, 0), NULLIF(i.standard_rate, 0), bi.rate, 0) \
         FROM doc_item i \
         WHERE i.name = bi.item_code",
    )
    .execute(&mut *conn)
    .await?;
    let updated = sqlx::query(
        "UPDATE doc_bom b \
         SET raw_material_cost = COALESCE((\
                 SELECT SUM(amount) FROM doc_bom_item WHERE parent = b.name), 0), \
             total_cost = COALESCE((\
                 SELECT SUM(amount) FROM doc_bom_item WHERE parent = b.name), 0) \
               + COALESCE(b.operating_cost, 0), \
             modified = NOW()",
    )
    .execute(&mut *conn)
    .await?;
    Ok(updated.rows_affected())
}

async fn resume_bom_cost_update_jobs(conn: &mut PgConnection) -> Result<String, ServerError> {
    let pending: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_bom_update_log \
         WHERE LOWER(COALESCE(status, '')) IN ('queued', 'processing', 'in progress')",
    )
    .fetch_one(&mut *conn)
    .await?;
    let boms = recalculate_all_bom_costs(&mut *conn).await?;
    let logs = sqlx::query(
        "UPDATE doc_bom_update_log \
         SET status = 'Completed', modified = NOW() \
         WHERE LOWER(COALESCE(status, '')) IN ('queued', 'processing', 'in progress')",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "bom_update: {} job tertunda selesai, {} BOM dihitung ulang",
        pending.max(logs.rows_affected() as i64),
        boms
    ))
}

async fn update_latest_prices_in_boms(conn: &mut PgConnection) -> Result<String, ServerError> {
    let boms = recalculate_all_bom_costs(&mut *conn).await?;
    Ok(format!("bom: {boms} BOM diperbarui dengan harga terbaru"))
}

async fn fail_overdue_issues(conn: &mut PgConnection) -> Result<String, ServerError> {
    let result = sqlx::query(
        "UPDATE doc_issue \
         SET agreement_status = 'Failed', modified = NOW() \
         WHERE COALESCE(agreement_status, '') <> 'Failed' \
           AND (\
               (response_by IS NOT NULL AND response_by < NOW() AND first_responded_on IS NULL) \
               OR (sla_resolution_by IS NOT NULL AND sla_resolution_by < NOW() \
                   AND LOWER(COALESCE(status, '')) NOT IN ('closed', 'resolved'))\
           )",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "sla: {} tiket melewati batas SLA ditandai gagal",
        result.rows_affected()
    ))
}

async fn check_sla_agreement_status(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let result = sqlx::query(
        "UPDATE doc_service_level_agreement \
         SET enabled = FALSE, modified = NOW() \
         WHERE enabled = TRUE AND end_date IS NOT NULL AND end_date < $1",
    )
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "sla: {} perjanjian kedaluwarsa dinonaktifkan",
        result.rows_affected()
    ))
}

async fn update_project_sales_billing(conn: &mut PgConnection) -> Result<String, ServerError> {
    let result = sqlx::query(
        "UPDATE doc_project p \
         SET total_sales_amount = COALESCE((\
                 SELECT SUM(so.grand_total) FROM doc_sales_order so \
                 WHERE so.project = p.name AND so.docstatus = 1), 0), \
             total_billed_amount = COALESCE((\
                 SELECT SUM(si.grand_total) FROM doc_sales_invoice si \
                 WHERE si.project = p.name AND si.docstatus = 1), 0), \
             total_costing_amount = COALESCE((\
                 SELECT SUM(ts.total_costing_amount) FROM doc_timesheet ts \
                 WHERE ts.parent_project = p.name AND ts.docstatus = 1), p.total_costing_amount, 0), \
             modified = NOW() \
         WHERE EXISTS (SELECT 1 FROM doc_sales_order so WHERE so.project = p.name) \
            OR EXISTS (SELECT 1 FROM doc_sales_invoice si WHERE si.project = p.name) \
            OR EXISTS (SELECT 1 FROM doc_timesheet ts WHERE ts.parent_project = p.name)",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "project: {} ringkasan tagihan proyek diperbarui",
        result.rows_affected()
    ))
}

async fn collect_project_status(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let result = sqlx::query(
        "WITH progress AS ( \
             SELECT p.name, \
                    COALESCE(AVG(CASE WHEN LOWER(COALESCE(t.status, '')) <> 'cancelled' \
                                      THEN COALESCE(t.progress, 0) END), \
                             p.percent_complete, 0) AS pct \
             FROM doc_project p \
             LEFT JOIN doc_task t ON t.project = p.name \
             GROUP BY p.name, p.percent_complete \
         ) \
         UPDATE doc_project p \
         SET percent_complete = pr.pct, \
             status = CASE \
                 WHEN pr.pct >= 100 THEN 'Completed' \
                 WHEN LOWER(COALESCE(p.status, '')) IN ('completed', 'cancelled', 'on hold') THEN p.status \
                 ELSE 'Open' \
             END, \
             modified = NOW() \
         FROM progress pr WHERE p.name = pr.name",
    )
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "project: {} status proyek dikumpulkan",
        result.rows_affected()
    ))
}

async fn project_status_reminders(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT p.name, p.project_name, p.owner \
         FROM doc_project p \
         WHERE COALESCE(p.collect_progress, FALSE) = TRUE \
           AND p.expected_end_date IS NOT NULL \
           AND p.expected_end_date <= $1 + INTERVAL '7 days' \
           AND LOWER(COALESCE(p.status, '')) NOT IN ('completed', 'cancelled') \
           AND NOT EXISTS (\
               SELECT 1 FROM doc_notification_log l \
               WHERE l.document_type = 'Project' AND l.document_name = p.name \
                 AND l.type = 'Project Reminder' AND l.creation::date = CURRENT_DATE) \
         ORDER BY p.expected_end_date ASC LIMIT 200",
    )
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;
    let mut created = 0_u64;
    for row in rows {
        let name: String = row.try_get("name")?;
        let project_name: Option<String> = row.try_get("project_name")?;
        let owner: String = row
            .try_get::<Option<String>, _>("owner")?
            .unwrap_or_else(|| "Administrator".to_owned());
        let title = format!(
            "Pengingat status proyek: {}",
            project_name.unwrap_or_else(|| name.clone())
        );
        crate::messaging_routes::create_notification_log(
            &mut *conn,
            "Project Reminder",
            Some("Project Reminder"),
            Some(&title),
            Some("Proyek mendekati atau melewati tenggat; perbarui progres proyek."),
            "Project",
            &name,
            Some(&owner),
            &owner,
        )
        .await?;
        created += 1;
    }
    Ok(format!("project: {created} pengingat status dibuat"))
}

async fn send_project_status_emails(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT p.name, p.project_name, p.owner \
         FROM doc_project p \
         WHERE COALESCE(p.collect_progress, FALSE) = TRUE \
           AND p.expected_end_date IS NOT NULL \
           AND p.expected_end_date <= $1 + INTERVAL '7 days' \
           AND LOWER(COALESCE(p.status, '')) NOT IN ('completed', 'cancelled') \
           AND NOT EXISTS (\
               SELECT 1 FROM doc_email_queue q \
               WHERE q.reference_doctype = 'Project' AND q.reference_name = p.name \
                 AND q.creation::date = CURRENT_DATE) \
         ORDER BY p.expected_end_date ASC LIMIT 100",
    )
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;
    let mut queued = 0_u64;
    for row in rows {
        let name: String = row.try_get("name")?;
        let project_name: Option<String> = row.try_get("project_name")?;
        let owner: String = row
            .try_get::<Option<String>, _>("owner")?
            .unwrap_or_else(|| "Administrator".to_owned());
        let mut recipients: Vec<String> = sqlx::query_scalar(
            "SELECT email FROM doc_project_user \
             WHERE parent = $1 AND email IS NOT NULL AND TRIM(email) <> ''",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        if owner.contains('@') {
            recipients.push(owner.clone());
        }
        recipients.sort();
        recipients.dedup();
        if recipients.is_empty() {
            continue;
        }
        let message = format!(
            "Ringkasan status proyek '{}' ({}). Silakan periksa progres di Countimo.",
            project_name.unwrap_or_else(|| name.clone()),
            name
        );
        let _ = crate::messaging_routes::queue_notification_email(
            &mut *conn,
            "Project Status",
            None,
            None,
            None,
            Some(&message),
            "Project",
            &name,
            &recipients,
            &owner,
        )
        .await?;
        queued += 1;
    }
    Ok(format!("project: {queued} email status proyek diantrekan"))
}

async fn set_email_campaign_status(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let result = sqlx::query(
        "WITH calc AS ( \
             SELECT name, CASE \
                 WHEN end_date IS NOT NULL AND end_date < $1 THEN 'Completed' \
                 WHEN start_date IS NOT NULL AND start_date > $1 THEN 'Scheduled' \
                 ELSE 'In Progress' END AS new_status \
             FROM doc_email_campaign \
         ) \
         UPDATE doc_email_campaign c \
         SET status = calc.new_status, modified = NOW() \
         FROM calc \
         WHERE c.name = calc.name \
           AND LOWER(COALESCE(c.status, '')) NOT IN ('cancelled') \
           AND c.status IS DISTINCT FROM calc.new_status",
    )
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "email_campaign: {} status kampanye diperbarui",
        result.rows_affected()
    ))
}

async fn send_campaign_emails(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let campaigns = sqlx::query(
        "SELECT name, campaign_name, email_campaign_for, sender, owner \
         FROM doc_email_campaign \
         WHERE LOWER(COALESCE(status, '')) = 'in progress' \
           AND (start_date IS NULL OR start_date <= $1) \
           AND (end_date IS NULL OR end_date >= $1) \
           AND NOT EXISTS (\
               SELECT 1 FROM doc_email_queue q \
               WHERE q.reference_doctype = 'Email Campaign' AND q.reference_name = doc_email_campaign.name \
                 AND q.creation::date = CURRENT_DATE) \
         ORDER BY name ASC LIMIT 100",
    )
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;
    let mut queued = 0_u64;
    for row in campaigns {
        let name: String = row.try_get("name")?;
        let campaign_name: Option<String> = row.try_get("campaign_name")?;
        let target: Option<String> = row.try_get("email_campaign_for")?;
        let sender: Option<String> = row.try_get("sender")?;
        let owner: String = row
            .try_get::<Option<String>, _>("owner")?
            .unwrap_or_else(|| "Administrator".to_owned());
        let target_lower = target.unwrap_or_default().to_lowercase();
        let recipients: Vec<String> = if target_lower.contains("lead") {
            sqlx::query_scalar(
                "SELECT email_id FROM doc_lead \
                 WHERE email_id IS NOT NULL AND TRIM(email_id) <> '' \
                 ORDER BY name ASC LIMIT 200",
            )
            .fetch_all(&mut *conn)
            .await?
        } else if target_lower.contains("contact") || target_lower.contains("customer") {
            sqlx::query_scalar(
                "SELECT email_id FROM doc_contact \
                 WHERE email_id IS NOT NULL AND TRIM(email_id) <> '' \
                 ORDER BY name ASC LIMIT 200",
            )
            .fetch_all(&mut *conn)
            .await?
        } else {
            Vec::new()
        };
        if recipients.is_empty() {
            continue;
        }
        let message = format!(
            "Kampanye email '{}' ({}) sedang berjalan.",
            campaign_name.unwrap_or_else(|| name.clone()),
            name
        );
        let _ = crate::messaging_routes::queue_notification_email(
            &mut *conn,
            "Email Campaign",
            sender.as_deref(),
            None,
            None,
            Some(&message),
            "Email Campaign",
            &name,
            &recipients,
            &owner,
        )
        .await?;
        queued += 1;
    }
    Ok(format!("email_campaign: {queued} kampanye diantrekan"))
}

async fn expire_unverified_appointments(conn: &mut PgConnection) -> Result<String, ServerError> {
    let result = sqlx::query(
        "UPDATE doc_appointment \
         SET status = 'Closed', modified = NOW() \
         WHERE COALESCE(email_verified, FALSE) = FALSE \
           AND scheduled_time IS NOT NULL AND scheduled_time < NOW() \
           AND LOWER(COALESCE(status, '')) <> 'closed'",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "appointment: {} janji tanpa verifikasi kedaluwarsa",
        result.rows_affected()
    ))
}

async fn update_serial_no_maintenance_status(
    conn: &mut PgConnection,
) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let result = sqlx::query(
        "WITH calc AS ( \
             SELECT name, CASE \
                 WHEN amc_expiry_date IS NOT NULL AND amc_expiry_date >= $1 THEN 'Under AMC' \
                 WHEN warranty_expiry_date IS NOT NULL AND warranty_expiry_date >= $1 THEN 'Under Warranty' \
                 WHEN warranty_expiry_date IS NOT NULL THEN 'Out of Warranty' \
                 ELSE maintenance_status END AS new_status \
             FROM doc_serial_no \
         ) \
         UPDATE doc_serial_no s \
         SET maintenance_status = calc.new_status, modified = NOW() \
         FROM calc \
         WHERE s.name = calc.name \
           AND calc.new_status IS NOT NULL \
           AND s.maintenance_status IS DISTINCT FROM calc.new_status",
    )
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "serial_no: {} status pemeliharaan diperbarui",
        result.rows_affected()
    ))
}

async fn update_asset_maintenance_status(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let result = sqlx::query(
        "UPDATE doc_asset a \
         SET status = 'In Maintenance', modified = NOW() \
         WHERE LOWER(COALESCE(a.status, '')) NOT IN ('in maintenance', 'scrapped', 'sold', 'cancelled') \
           AND EXISTS (\
               SELECT 1 FROM doc_asset_maintenance m \
               JOIN doc_asset_maintenance_task t ON t.parent = m.name \
               WHERE m.asset_name = a.name \
                 AND t.next_due_date IS NOT NULL AND t.next_due_date <= $1 \
                 AND LOWER(COALESCE(t.maintenance_status, '')) NOT IN ('completed', 'cancelled'))",
    )
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "asset: {} aset masuk status pemeliharaan",
        result.rows_affected()
    ))
}

async fn update_asset_maintenance_log_status(
    conn: &mut PgConnection,
) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let result = sqlx::query(
        "UPDATE doc_asset_maintenance_log \
         SET maintenance_status = 'Overdue', modified = NOW() \
         WHERE due_date IS NOT NULL AND due_date < $1 \
           AND completion_date IS NULL \
           AND LOWER(COALESCE(maintenance_status, '')) NOT IN ('completed', 'cancelled', 'overdue')",
    )
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "asset_maintenance: {} log pemeliharaan terlambat",
        result.rows_affected()
    ))
}

async fn update_contract_statuses(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let result = sqlx::query(
        "WITH calc AS ( \
             SELECT name, CASE \
                 WHEN end_date IS NOT NULL AND end_date < $1 THEN 'Inactive' \
                 WHEN start_date IS NOT NULL AND start_date > $1 THEN 'Unsigned' \
                 ELSE 'Active' END AS new_status \
             FROM doc_contract \
             WHERE LOWER(COALESCE(status, '')) NOT IN ('cancelled', 'terminated') \
         ) \
         UPDATE doc_contract c \
         SET status = calc.new_status, modified = NOW() \
         FROM calc \
         WHERE c.name = calc.name AND c.status IS DISTINCT FROM calc.new_status",
    )
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "contract: {} status kontrak diperbarui",
        result.rows_affected()
    ))
}

async fn auto_close_issues(conn: &mut PgConnection) -> Result<String, ServerError> {
    let result = sqlx::query(
        "UPDATE doc_issue \
         SET status = 'Closed', modified = NOW() \
         WHERE LOWER(COALESCE(status, '')) = 'replied' \
           AND modified < NOW() - INTERVAL '7 days'",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "support: {} tiket ditutup otomatis",
        result.rows_affected()
    ))
}

async fn auto_close_opportunities(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let result = sqlx::query(
        "UPDATE doc_opportunity \
         SET status = 'Lost', modified = NOW() \
         WHERE expected_closing IS NOT NULL AND expected_closing < $1 \
           AND docstatus <> 2 \
           AND LOWER(COALESCE(status, '')) NOT IN ('converted', 'lost', 'closed')",
    )
    .bind(today)
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "crm: {} peluang ditutup karena lewat tanggal",
        result.rows_affected()
    ))
}

async fn set_expired_quotations(
    conn: &mut PgConnection,
    table: &str,
) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let sql = format!(
        "UPDATE \"{table}\" \
         SET status = 'Expired', modified = NOW() \
         WHERE valid_till IS NOT NULL AND valid_till < $1 \
           AND docstatus <> 2 \
           AND LOWER(COALESCE(status, '')) NOT IN ('expired', 'lost', 'ordered', 'cancelled')"
    );
    let result = sqlx::query(&sql).bind(today).execute(&mut *conn).await?;
    Ok(format!(
        "{table}: {} penawaran kedaluwarsa",
        result.rows_affected()
    ))
}

async fn auto_create_fiscal_years(conn: &mut PgConnection) -> Result<String, ServerError> {
    let year = Utc::now().year();
    let mut created = 0_u64;
    for candidate in [year, year + 1] {
        let name = format!("FY-{candidate}");
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM doc_fiscal_year \
             WHERE year = $1 OR (year_start_date <= $2 AND year_end_date >= $2))",
        )
        .bind(candidate.to_string())
        .bind(NaiveDate::from_ymd_opt(candidate, 1, 1))
        .fetch_one(&mut *conn)
        .await?;
        if exists {
            continue;
        }
        let start = NaiveDate::from_ymd_opt(candidate, 1, 1)
            .ok_or_else(|| ServerError::Internal("tanggal awal tahun tidak valid".to_owned()))?;
        let end = NaiveDate::from_ymd_opt(candidate, 12, 31)
            .ok_or_else(|| ServerError::Internal("tanggal akhir tahun tidak valid".to_owned()))?;
        sqlx::query(
            "INSERT INTO doc_fiscal_year \
                (name, year, disabled, is_short_year, year_start_date, year_end_date, \
                 auto_created, owner, modified_by) \
             VALUES ($1, $2, FALSE, FALSE, $3, $4, TRUE, 'Administrator', 'Administrator')",
        )
        .bind(&name)
        .bind(candidate.to_string())
        .bind(start)
        .bind(end)
        .execute(&mut *conn)
        .await?;
        created += 1;
    }
    Ok(format!("fiscal_year: {created} tahun buku dibuat"))
}

async fn open_leads_opportunities_from_events(
    conn: &mut PgConnection,
) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT DISTINCT reference_doctype, reference_docname \
         FROM doc_event \
         WHERE starts_on IS NOT NULL AND starts_on::date = $1 \
           AND reference_doctype IN ('Lead', 'Opportunity') \
           AND reference_docname IS NOT NULL \
           AND TRIM(reference_docname) <> ''",
    )
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;
    let mut updated = 0_u64;
    for row in rows {
        let doctype: String = row.try_get("reference_doctype")?;
        let name: String = row.try_get("reference_docname")?;
        let result = if doctype == "Lead" {
            sqlx::query(
                "UPDATE doc_lead SET status = 'Open', modified = NOW() \
                 WHERE name = $1 AND LOWER(COALESCE(status, '')) NOT IN ('converted', 'do not contact')",
            )
            .bind(&name)
            .execute(&mut *conn)
            .await?
        } else {
            sqlx::query(
                "UPDATE doc_opportunity SET status = 'Open', modified = NOW() \
                 WHERE name = $1 AND LOWER(COALESCE(status, '')) \
                   NOT IN ('converted', 'lost', 'closed')",
            )
            .bind(&name)
            .execute(&mut *conn)
            .await?
        };
        updated += result.rows_affected();
    }
    Ok(format!(
        "crm: {updated} prospek/peluang dibuka dari acara hari ini"
    ))
}

async fn send_statement_of_accounts_emails(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT ps.name, ps.company, ps.subject, ps.body \
         FROM doc_process_statement_of_accounts ps \
         WHERE COALESCE(ps.enable_auto_email, FALSE) = TRUE \
           AND (ps.start_date IS NULL OR ps.start_date <= $1) \
           AND NOT EXISTS (\
               SELECT 1 FROM doc_email_queue q \
               WHERE q.reference_doctype = 'Process Statement Of Accounts' \
                 AND q.reference_name = ps.name AND q.creation::date = CURRENT_DATE) \
         ORDER BY ps.name ASC LIMIT 100",
    )
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;
    let mut queued = 0_u64;
    for row in rows {
        let name: String = row.try_get("name")?;
        let company: Option<String> = row.try_get("company")?;
        let subject: Option<String> = row.try_get("subject")?;
        let body: Option<String> = row.try_get("body")?;
        let recipients: Vec<String> = sqlx::query_scalar(
            "SELECT COALESCE(NULLIF(TRIM(primary_email), ''), NULLIF(TRIM(billing_email), '')) \
             FROM doc_process_statement_of_accounts_customer \
             WHERE parent = $1 \
               AND COALESCE(NULLIF(TRIM(primary_email), ''), NULLIF(TRIM(billing_email), '')) IS NOT NULL",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        if recipients.is_empty() {
            continue;
        }
        let message = format!(
            "{}\n\n{}",
            subject.unwrap_or_else(|| format!("Statement of Account {name}")),
            body.unwrap_or_default()
        );
        let _ = crate::messaging_routes::queue_notification_email(
            &mut *conn,
            "Statement Of Accounts",
            None,
            None,
            None,
            Some(&message),
            "Process Statement Of Accounts",
            &name,
            &recipients,
            company.as_deref().unwrap_or("Administrator"),
        )
        .await?;
        queued += 1;
    }
    Ok(format!(
        "statement_of_accounts: {queued} email pernyataan akun diantrekan"
    ))
}

struct BankRule {
    name: String,
    transaction_type: Option<String>,
    classify_as: Option<String>,
    min_amount: Decimal,
    max_amount: Decimal,
    company: Option<String>,
    party_type: Option<String>,
    party: Option<String>,
}

async fn evaluate_bank_transaction_rules(conn: &mut PgConnection) -> Result<String, ServerError> {
    let rules_rows = sqlx::query(
        "SELECT name, transaction_type, classify_as, min_amount, max_amount, company, \
                party_type, party \
         FROM doc_bank_transaction_rule \
         ORDER BY priority DESC, name ASC",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut rules = Vec::with_capacity(rules_rows.len());
    for row in rules_rows {
        rules.push(BankRule {
            name: row.try_get("name")?,
            transaction_type: row.try_get("transaction_type")?,
            classify_as: row.try_get("classify_as")?,
            min_amount: row.try_get("min_amount")?,
            max_amount: row.try_get("max_amount")?,
            company: row.try_get("company")?,
            party_type: row.try_get("party_type")?,
            party: row.try_get("party")?,
        });
    }
    if rules.is_empty() {
        return Ok("bank_rule: 0 transaksi dievaluasi (tidak ada aturan)".to_owned());
    }
    let tx_rows = sqlx::query(
        "SELECT name, transaction_type, deposit, withdrawal, company \
         FROM doc_bank_transaction \
         WHERE COALESCE(is_rule_evaluated, FALSE) = FALSE \
         ORDER BY date ASC, name ASC LIMIT 500 FOR UPDATE SKIP LOCKED",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut evaluated = 0_u64;
    let mut matched = 0_u64;
    for row in tx_rows {
        let name: String = row.try_get("name")?;
        let tx_type: Option<String> = row.try_get("transaction_type")?;
        let deposit: Decimal = row.try_get("deposit")?;
        let withdrawal: Decimal = row.try_get("withdrawal")?;
        let company: Option<String> = row.try_get("company")?;
        let amount = deposit.max(withdrawal);
        let hit = rules.iter().find(|rule| {
            let type_ok = rule
                .transaction_type
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .is_none_or(|wanted| {
                    tx_type
                        .as_deref()
                        .is_none_or(|actual| actual.trim().eq_ignore_ascii_case(wanted))
                });
            let company_ok = rule
                .company
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .is_none_or(|wanted| company.as_deref() == Some(wanted));
            let min_ok = rule.min_amount <= Decimal::ZERO || amount >= rule.min_amount;
            let max_ok = rule.max_amount <= Decimal::ZERO || amount <= rule.max_amount;
            type_ok && company_ok && min_ok && max_ok
        });
        let rule_name = hit.map(|rule| rule.name.clone());
        sqlx::query(
            "UPDATE doc_bank_transaction \
             SET is_rule_evaluated = TRUE, \
                 matched_transaction_rule = COALESCE($2, matched_transaction_rule), \
                 transaction_type = COALESCE($3, transaction_type), \
                 party_type = COALESCE($4, party_type), \
                 party = COALESCE($5, party), \
                 modified = NOW() \
             WHERE name = $1",
        )
        .bind(&name)
        .bind(rule_name.as_deref())
        .bind(hit.and_then(|rule| rule.classify_as.as_deref()))
        .bind(hit.and_then(|rule| rule.party_type.as_deref()))
        .bind(hit.and_then(|rule| rule.party.as_deref()))
        .execute(&mut *conn)
        .await?;
        evaluated += 1;
        if rule_name.is_some() {
            matched += 1;
        }
    }
    Ok(format!(
        "bank_rule: {evaluated} transaksi dievaluasi, {matched} cocok dengan aturan"
    ))
}

async fn create_reorder_material_requests(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT r.parent AS item_code, b.name AS bin_name, b.warehouse, b.company, \
                b.actual_qty, b.projected_qty, b.stock_uom, \
                r.warehouse_reorder_level, r.warehouse_reorder_qty \
         FROM doc_item_reorder r \
         JOIN doc_bin b ON b.item_code = r.parent \
           AND (r.warehouse IS NULL OR TRIM(r.warehouse) = '' OR b.warehouse = r.warehouse) \
         WHERE COALESCE(r.warehouse_reorder_level, 0) > 0 \
           AND COALESCE(b.projected_qty, b.actual_qty, 0) <= r.warehouse_reorder_level \
           AND NOT EXISTS (\
               SELECT 1 FROM doc_material_request mr \
               JOIN doc_material_request_item mri ON mri.parent = mr.name \
               WHERE COALESCE(mr.auto_created_via_reorder, FALSE) = TRUE \
                 AND mr.docstatus = 0 AND mri.item_code = r.parent \
                 AND COALESCE(mri.warehouse, '') = COALESCE(b.warehouse, '')) \
         ORDER BY r.parent ASC, b.name ASC LIMIT 100",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut created = 0_u64;
    for row in rows {
        let item_code: String = row.try_get("item_code")?;
        let warehouse: Option<String> = row.try_get("warehouse")?;
        let company: Option<String> = row.try_get("company")?;
        let actual_qty: Decimal = row.try_get("actual_qty")?;
        let stock_uom: Option<String> = row.try_get("stock_uom")?;
        let reorder_level: Decimal = row.try_get("warehouse_reorder_level")?;
        let reorder_qty: Decimal = row.try_get("warehouse_reorder_qty")?;
        let qty = if reorder_qty > Decimal::ZERO {
            reorder_qty
        } else {
            (reorder_level - actual_qty).max(Decimal::ONE)
        };
        let mr_name = format!("MR-REORDER-{}", Uuid::new_v4().simple());
        let schedule = today + Duration::days(7);
        sqlx::query(
            "INSERT INTO doc_material_request \
                (name, title, material_request_type, company, auto_created_via_reorder, \
                 transaction_date, schedule_date, set_warehouse, status, owner, modified_by) \
             VALUES ($1, $2, 'Purchase', $3, TRUE, $4, $5, $6, 'Pending', \
                     'Administrator', 'Administrator')",
        )
        .bind(&mr_name)
        .bind(format!("Reorder otomatis {item_code}"))
        .bind(company.as_deref())
        .bind(today)
        .bind(schedule)
        .bind(warehouse.as_deref())
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "INSERT INTO doc_material_request_item \
                (name, parent, parenttype, parentfield, idx, item_code, qty, stock_uom, \
                 warehouse, from_warehouse, uom, conversion_factor, stock_qty, \
                 projected_qty, reorder_level, reorder_qty, rate, amount, \
                 owner, modified_by) \
             VALUES ($1, $2, 'Material Request', 'items', 1, $3, $4, $5, \
                     $6, $6, $5, 1, $4, $7, $8, $9, 0, 0, \
                     'Administrator', 'Administrator')",
        )
        .bind(format!("{mr_name}-1"))
        .bind(&mr_name)
        .bind(&item_code)
        .bind(qty)
        .bind(stock_uom.as_deref())
        .bind(warehouse.as_deref())
        .bind(actual_qty)
        .bind(reorder_level)
        .bind(reorder_qty)
        .execute(&mut *conn)
        .await?;
        created += 1;
    }
    Ok(format!(
        "reorder: {created} permintaan material otomatis dibuat"
    ))
}

async fn mark_tasks_overdue(conn: &mut PgConnection) -> Result<String, ServerError> {
    let result = sqlx::query(
        "UPDATE doc_task \
         SET status = 'Overdue', modified = NOW() \
         WHERE exp_end_date IS NOT NULL AND exp_end_date < NOW() \
           AND docstatus <> 2 \
           AND LOWER(COALESCE(status, '')) NOT IN ('completed', 'cancelled', 'template', 'overdue')",
    )
    .execute(&mut *conn)
    .await?;
    Ok(format!(
        "task: {} tugas ditandai terlambat",
        result.rows_affected()
    ))
}

async fn send_email_digests(conn: &mut PgConnection) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT d.name, d.company \
         FROM doc_email_digest d \
         WHERE COALESCE(d.enabled, FALSE) = TRUE \
           AND NOT EXISTS (\
               SELECT 1 FROM doc_email_queue q \
               WHERE q.reference_doctype = 'Email Digest' AND q.reference_name = d.name \
                 AND q.creation::date = CURRENT_DATE) \
         ORDER BY d.name ASC LIMIT 100",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut queued = 0_u64;
    for row in rows {
        let name: String = row.try_get("name")?;
        let company: Option<String> = row.try_get("company")?;
        let recipients: Vec<String> = sqlx::query_scalar(
            "SELECT recipient FROM doc_email_digest_recipient \
             WHERE parent = $1 AND recipient IS NOT NULL AND TRIM(recipient) <> ''",
        )
        .bind(&name)
        .fetch_all(&mut *conn)
        .await?;
        if recipients.is_empty() {
            continue;
        }
        let message = format!(
            "Ringkasan harian Countimo {} untuk {}. Tanggal: {today}",
            name,
            company.unwrap_or_else(|| "perusahaan".to_owned())
        );
        let _ = crate::messaging_routes::queue_notification_email(
            &mut *conn,
            "Email Digest",
            None,
            None,
            None,
            Some(&message),
            "Email Digest",
            &name,
            &recipients,
            "Administrator",
        )
        .await?;
        queued += 1;
    }
    Ok(format!("email_digest: {queued} ringkasan email diantrekan"))
}

async fn send_auto_email_reports(
    conn: &mut PgConnection,
    frequency: &str,
) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT r.name, r.report, r.user, r.sender, r.email_to, r.filters \
         FROM doc_auto_email_report r \
         WHERE COALESCE(r.enabled, FALSE) = TRUE \
           AND LOWER(COALESCE(r.frequency, '')) = LOWER($1) \
           AND r.email_to IS NOT NULL AND TRIM(r.email_to) <> '' \
           AND NOT EXISTS (\
               SELECT 1 FROM doc_email_queue q \
               WHERE q.reference_doctype = 'Auto Email Report' AND q.reference_name = r.name \
                 AND q.creation::date = CURRENT_DATE) \
         ORDER BY r.name ASC LIMIT 100",
    )
    .bind(frequency)
    .fetch_all(&mut *conn)
    .await?;
    let mut queued = 0_u64;
    for row in rows {
        let name: String = row.try_get("name")?;
        let report: Option<String> = row.try_get("report")?;
        let sender: Option<String> = row.try_get("sender")?;
        let email_to: Option<String> = row.try_get("email_to")?;
        let filters: Option<String> = row.try_get("filters")?;
        let recipients: Vec<String> = email_to
            .unwrap_or_default()
            .split([',', ';'])
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect();
        if recipients.is_empty() {
            continue;
        }
        let message = format!(
            "Laporan otomatis {} ({}) tanggal {}. Filter: {}",
            report.unwrap_or_else(|| "-".to_owned()),
            name,
            today,
            filters.unwrap_or_default()
        );
        let _ = crate::messaging_routes::queue_notification_email(
            &mut *conn,
            "Auto Email Report",
            sender.as_deref(),
            None,
            None,
            Some(&message),
            "Auto Email Report",
            &name,
            &recipients,
            "Administrator",
        )
        .await?;
        queued += 1;
    }
    Ok(format!(
        "auto_email_report: {queued} laporan {frequency} diantrekan"
    ))
}

async fn insert_job_log(
    conn: &mut PgConnection,
    job_name: &str,
    status: &str,
    details: &str,
    debug_log: Option<&str>,
) -> Result<(), ServerError> {
    let log_name = format!("JOBLOG-{}", Uuid::new_v4().simple());
    sqlx::query(
        "INSERT INTO doc_scheduled_job_log \
            (name, status, scheduled_job_type, details, debug_log, owner, modified_by) \
         VALUES ($1, $2, $3, $4, $5, 'Administrator', 'Administrator')",
    )
    .bind(&log_name)
    .bind(status)
    .bind(job_name)
    .bind(details)
    .bind(debug_log)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

fn frequency_interval(frequency: &str) -> Option<Duration> {
    match frequency {
        "All" => Some(Duration::zero()),
        "Hourly" | "Hourly Long" | "Hourly Maintenance" => Some(Duration::hours(1)),
        "Daily" | "Daily Long" | "Daily Maintenance" => Some(Duration::days(1)),
        "Weekly" | "Weekly Long" => Some(Duration::days(7)),
        "Monthly" | "Monthly Long" => Some(Duration::days(30)),
        "Yearly" | "Annual" => Some(Duration::days(365)),
        _ => None,
    }
}

fn is_job_due(
    frequency: Option<&str>,
    cron_format: Option<&str>,
    last_execution: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> bool {
    let Some(frequency) = frequency.map(str::trim).filter(|f| !f.is_empty()) else {
        return false;
    };
    if frequency == "Cron" {
        return match last_execution {
            None => true,
            Some(last) => {
                now.signed_duration_since(last) >= Duration::minutes(1)
                    && cron_format
                        .map(|expr| cron_matches(expr, now))
                        .unwrap_or(true)
            }
        };
    }
    let Some(last) = last_execution else {
        return true;
    };
    frequency_interval(frequency).is_some_and(|interval| now >= last + interval)
}

fn next_execution_time(
    frequency: Option<&str>,
    last_execution: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let frequency = frequency.map(str::trim).filter(|f| !f.is_empty())?;
    if frequency == "Cron" {
        return Some(now + Duration::minutes(1));
    }
    let interval = frequency_interval(frequency)?;
    match last_execution {
        Some(last) => Some((last + interval).max(now)),
        None => Some(now),
    }
}

fn cron_field_matches(spec: &str, value: u32, min: u32, max: u32) -> bool {
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (range, step) = match part.split_once('/') {
            Some((range, step)) => (range.trim(), step.parse::<u32>().unwrap_or(1).max(1)),
            None => (part, 1),
        };
        let (start, end) = if range == "*" {
            (min, max)
        } else if let Some((a, b)) = range.split_once('-') {
            (
                a.trim().parse::<u32>().unwrap_or(min),
                b.trim().parse::<u32>().unwrap_or(max),
            )
        } else {
            let parsed = range.parse::<u32>().unwrap_or(u32::MAX);
            (parsed, parsed)
        };
        if start <= value && value <= end && (value - start).is_multiple_of(step) {
            return true;
        }
    }
    false
}

fn cron_matches(expr: &str, now: DateTime<Utc>) -> bool {
    let parts: Vec<&str> = expr.split_whitespace().collect();
    if parts.len() != 5 {
        return false;
    }
    let dow = now.weekday().num_days_from_sunday();
    cron_field_matches(parts[0], now.minute(), 0, 59)
        && cron_field_matches(parts[1], now.hour(), 0, 23)
        && cron_field_matches(parts[2], now.day(), 1, 31)
        && cron_field_matches(parts[3], now.month(), 1, 12)
        && (cron_field_matches(parts[4], dow, 0, 6)
            || (dow == 0 && cron_field_matches(parts[4], 7, 0, 7)))
}

async fn column_exists_in_conn(
    conn: &mut PgConnection,
    table: &str,
    column: &str,
) -> Result<bool, ServerError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(\
            SELECT 1 FROM information_schema.columns \
            WHERE table_schema = ANY(current_schemas(false)) \
              AND table_name = $1 AND column_name = $2)",
    )
    .bind(table)
    .bind(column)
    .fetch_one(&mut *conn)
    .await?;
    Ok(exists)
}

#[derive(Debug, Clone)]
struct AutoRepeatRow {
    name: String,
    reference_doctype: String,
    reference_document: String,
    submit_on_creation: bool,
    end_date: Option<NaiveDate>,
    frequency: Option<String>,
    repeat_on_day: i64,
    repeat_on_last_day: bool,
    next_schedule_date: Option<NaiveDate>,
    owner: String,
}

async fn process_auto_repeat(
    conn: &mut PgConnection,
    registry: &MetadataRegistry,
) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT name, reference_doctype, reference_document, submit_on_creation, \
                start_date, end_date, frequency, repeat_on_day, repeat_on_last_day, \
                next_schedule_date, status, owner \
         FROM doc_auto_repeat \
         WHERE disabled = FALSE AND status = 'Active' \
           AND (start_date IS NULL OR start_date <= $1) \
           AND (end_date IS NULL OR end_date >= $1) \
           AND COALESCE(next_schedule_date, start_date, $1) <= $1 \
         ORDER BY name ASC \
         FOR UPDATE",
    )
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;

    let mut processed = 0_u64;
    for row in rows {
        let auto_repeat = AutoRepeatRow {
            name: row.try_get("name")?,
            reference_doctype: row
                .try_get::<Option<String>, _>("reference_doctype")?
                .unwrap_or_default(),
            reference_document: row
                .try_get::<Option<String>, _>("reference_document")?
                .unwrap_or_default(),
            submit_on_creation: row.try_get("submit_on_creation")?,
            end_date: row.try_get("end_date")?,
            frequency: row.try_get("frequency")?,
            repeat_on_day: row.try_get("repeat_on_day")?,
            repeat_on_last_day: row.try_get("repeat_on_last_day")?,
            next_schedule_date: row.try_get("next_schedule_date")?,
            owner: row
                .try_get::<Option<String>, _>("owner")?
                .unwrap_or_else(|| "Administrator".to_owned()),
        };

        if auto_repeat.reference_doctype.trim().is_empty()
            || auto_repeat.reference_document.trim().is_empty()
        {
            return Err(ServerError::Validation(format!(
                "Auto Repeat '{}' tidak memiliki dokumen referensi yang lengkap",
                auto_repeat.name
            )));
        }
        let spec = registry
            .get_by_name(&auto_repeat.reference_doctype)
            .ok_or_else(|| {
                ServerError::Validation(format!(
                    "DocType referensi Auto Repeat '{}' tidak ditemukan",
                    auto_repeat.reference_doctype
                ))
            })?;
        if !spec.is_physical_table() || spec.kind == EntityKind::ChildTable {
            return Err(ServerError::Validation(format!(
                "DocType referensi Auto Repeat '{}' tidak dapat diduplikasi",
                spec.name
            )));
        }
        let table = format!("doc_{}", spec.slug);
        let source_exists: bool = sqlx::query_scalar(&format!(
            "SELECT EXISTS(SELECT 1 FROM \"{table}\" WHERE \"name\" = $1)"
        ))
        .bind(&auto_repeat.reference_document)
        .fetch_one(&mut *conn)
        .await?;
        if !source_exists {
            return Err(ServerError::Validation(format!(
                "dokumen referensi Auto Repeat '{}' tidak ditemukan",
                auto_repeat.reference_document
            )));
        }

        let prefix: String = auto_repeat.reference_document.chars().take(60).collect();
        let new_name = format!("{prefix}-AR-{}", Uuid::new_v4().simple());
        clone_auto_repeat_document(conn, registry, spec, &auto_repeat, &new_name).await?;

        let base_date = auto_repeat.next_schedule_date.unwrap_or(today);
        let frequency = auto_repeat.frequency.as_deref().unwrap_or("Daily");
        let candidate = advance_repeat_date(
            base_date,
            frequency,
            auto_repeat.repeat_on_day,
            auto_repeat.repeat_on_last_day,
        )?;
        let completed = auto_repeat
            .end_date
            .is_some_and(|end_date| candidate > end_date);
        let (status, next_date) = if completed {
            ("Completed", None)
        } else {
            ("Active", Some(candidate))
        };
        sqlx::query(
            "UPDATE doc_auto_repeat \
             SET next_schedule_date = $2, status = $3, disabled = FALSE, \
                 modified = NOW(), modified_by = $4 \
             WHERE name = $1",
        )
        .bind(&auto_repeat.name)
        .bind(next_date)
        .bind(status)
        .bind(&auto_repeat.owner)
        .execute(&mut *conn)
        .await?;
        processed += 1;
    }
    Ok(format!(
        "auto_repeat: {processed} dokumen berulang diproses"
    ))
}

async fn clone_auto_repeat_document(
    conn: &mut PgConnection,
    registry: &MetadataRegistry,
    spec: &DoctypeSpec,
    auto_repeat: &AutoRepeatRow,
    new_name: &str,
) -> Result<(), ServerError> {
    let table = format!("doc_{}", spec.slug);
    let excluded_parent = [
        "name",
        "creation",
        "modified",
        "modified_by",
        "owner",
        "idx",
        "docstatus",
        "amended_from",
    ];
    let parent_cols: Vec<String> = sqlx::query_scalar(
        "SELECT column_name FROM information_schema.columns \
         WHERE table_schema = ANY(current_schemas(false)) AND table_name = $1 \
           AND NOT (column_name = ANY($2)) \
         ORDER BY ordinal_position",
    )
    .bind(&table)
    .bind(&excluded_parent[..])
    .fetch_all(&mut *conn)
    .await?;
    let quoted_parent: Vec<String> = parent_cols
        .iter()
        .map(|column| format!("\"{column}\""))
        .collect();
    let parent_extra = if quoted_parent.is_empty() {
        String::new()
    } else {
        format!(", {}", quoted_parent.join(", "))
    };
    let docstatus: i16 = if auto_repeat.submit_on_creation && spec.kind == EntityKind::Submittable {
        1
    } else {
        0
    };
    sqlx::query(&format!(
        "INSERT INTO \"{table}\" (\"name\", \"docstatus\", \"owner\", \"modified_by\"{parent_extra}) \
         SELECT $1, $2, $3, $3{parent_extra} \
         FROM \"{table}\" WHERE \"name\" = $4"
    ))
    .bind(new_name)
    .bind(docstatus)
    .bind(&auto_repeat.owner)
    .bind(&auto_repeat.reference_document)
    .execute(&mut *conn)
    .await?;

    let excluded_child = [
        "name",
        "parent",
        "parenttype",
        "parentfield",
        "idx",
        "docstatus",
        "creation",
        "modified",
        "modified_by",
        "owner",
    ];
    for field in &spec.fields {
        if field.fieldtype != FieldType::Table {
            continue;
        }
        let Some(child_name) = field.options.child_doctype.as_deref() else {
            continue;
        };
        let Some(child_spec) = registry.get_by_name(child_name) else {
            continue;
        };
        let child_table = format!("doc_{}", child_spec.slug);
        if !column_exists_in_conn(conn, &child_table, "parent").await? {
            continue;
        }
        let child_cols: Vec<String> = sqlx::query_scalar(
            "SELECT column_name FROM information_schema.columns \
             WHERE table_schema = ANY(current_schemas(false)) AND table_name = $1 \
               AND NOT (column_name = ANY($2)) \
             ORDER BY ordinal_position",
        )
        .bind(&child_table)
        .bind(&excluded_child[..])
        .fetch_all(&mut *conn)
        .await?;
        let quoted_child: Vec<String> = child_cols
            .iter()
            .map(|column| format!("\"{column}\""))
            .collect();
        let child_extra = if quoted_child.is_empty() {
            String::new()
        } else {
            format!(", {}", quoted_child.join(", "))
        };
        sqlx::query(&format!(
            "INSERT INTO \"{child_table}\" \
                (\"name\", \"parent\", \"parenttype\", \"parentfield\", \"idx\", \"docstatus\"{child_extra}) \
             SELECT $1 || '-ITM-' || (row_number() OVER (ORDER BY idx))::text, \
                    $1, $2, $3, idx, 0{child_extra} \
             FROM \"{child_table}\" WHERE \"parent\" = $4"
        ))
        .bind(new_name)
        .bind(&spec.name)
        .bind(&field.fieldname)
        .bind(&auto_repeat.reference_document)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

fn adjust_repeat_day(date: NaiveDate, repeat_on_day: i64, repeat_on_last_day: bool) -> NaiveDate {
    if repeat_on_last_day {
        return last_day_of_month(date);
    }
    if repeat_on_day > 0 {
        let last = last_day_of_month(date).day();
        let day = (repeat_on_day as u32).min(last).max(1);
        return date.with_day(day).unwrap_or(date);
    }
    date
}

fn last_day_of_month(date: NaiveDate) -> NaiveDate {
    let next_month = date
        .checked_add_months(Months::new(1))
        .unwrap_or(date + Duration::days(30));
    let first_next = next_month.with_day(1).unwrap_or(next_month);
    first_next - Duration::days(1)
}

fn advance_repeat_date(
    date: NaiveDate,
    frequency: &str,
    repeat_on_day: i64,
    repeat_on_last_day: bool,
) -> Result<NaiveDate, ServerError> {
    let add_months = |months: u32| {
        date.checked_add_months(Months::new(months))
            .unwrap_or(date + Duration::days(30 * i64::from(months)))
    };
    let next = match frequency {
        "Daily" => date + Duration::days(1),
        "Weekly" => date + Duration::days(7),
        "Fortnightly" => date + Duration::days(14),
        "Monthly" => add_months(1),
        "Quarterly" => add_months(3),
        "Half-yearly" => add_months(6),
        "Yearly" => add_months(12),
        other => {
            return Err(ServerError::Validation(format!(
                "frekuensi Auto Repeat '{other}' tidak dikenali"
            )));
        }
    };
    if matches!(
        frequency,
        "Monthly" | "Quarterly" | "Half-yearly" | "Yearly"
    ) {
        Ok(adjust_repeat_day(next, repeat_on_day, repeat_on_last_day))
    } else {
        Ok(next)
    }
}

#[derive(Debug, Clone)]
struct AssignmentRuleRow {
    name: String,
    document_type: String,
    description: Option<String>,
    assign_condition: Option<String>,
    unassign_condition: Option<String>,
    close_condition: Option<String>,
    rule: Option<String>,
    field: Option<String>,
    last_user: Option<String>,
    current_index: i64,
    owner: String,
}

fn parse_condition(condition: Option<&str>) -> Result<Option<SafeExpr>, ServerError> {
    let Some(raw) = condition.map(str::trim).filter(|c| !c.is_empty()) else {
        return Ok(None);
    };
    let expr: SafeExpr = serde_json::from_str(raw).map_err(|err| {
        ServerError::Validation(format!(
            "kondisi aturan penugasan bukan SafeExpr valid: {err}"
        ))
    })?;
    Ok(Some(expr))
}

fn evaluate_assignment_condition(
    condition: Option<&SafeExpr>,
    doc: &Map<String, Value>,
    default_when_missing: bool,
) -> bool {
    let Some(expr) = condition else {
        return default_when_missing;
    };
    let docstatus = doc.get("docstatus").and_then(Value::as_i64).unwrap_or(0) as i16;
    let ctx = EvalContext {
        doc,
        parent: None,
        parent_doctype: None,
        is_local: false,
        docstatus,
        current_user: None,
    };
    expr.evaluate(ExprKind::Visibility, &ctx)
}

async fn process_assignment_rules(
    conn: &mut PgConnection,
    registry: &MetadataRegistry,
) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let rows = sqlx::query(
        "SELECT name, document_type, description, assign_condition, unassign_condition, \
                close_condition, rule, field, last_user, current_index, owner \
         FROM doc_assignment_rule \
         WHERE disabled = FALSE \
         ORDER BY priority DESC, name ASC \
         FOR UPDATE",
    )
    .fetch_all(&mut *conn)
    .await?;

    let mut created_total = 0_u64;
    for row in rows {
        let rule = AssignmentRuleRow {
            name: row.try_get("name")?,
            document_type: row
                .try_get::<Option<String>, _>("document_type")?
                .unwrap_or_default(),
            description: row.try_get("description")?,
            assign_condition: row.try_get("assign_condition")?,
            unassign_condition: row.try_get("unassign_condition")?,
            close_condition: row.try_get("close_condition")?,
            rule: row.try_get("rule")?,
            field: row.try_get("field")?,
            last_user: row.try_get("last_user")?,
            current_index: row.try_get("current_index")?,
            owner: row
                .try_get::<Option<String>, _>("owner")?
                .unwrap_or_else(|| "Administrator".to_owned()),
        };
        if rule.document_type.trim().is_empty() {
            return Err(ServerError::Validation(format!(
                "Assignment Rule '{}' tidak memiliki document_type",
                rule.name
            )));
        }
        let spec = registry.get_by_name(&rule.document_type).ok_or_else(|| {
            ServerError::Validation(format!(
                "DocType '{}' pada Assignment Rule '{}' tidak ditemukan",
                rule.document_type, rule.name
            ))
        })?;
        if !spec.is_physical_table() || spec.kind == EntityKind::ChildTable {
            return Err(ServerError::Validation(format!(
                "DocType '{}' pada Assignment Rule '{}' tidak dapat diberi penugasan",
                spec.name, rule.name
            )));
        }

        let users: Vec<String> = sqlx::query_scalar(
            "SELECT \"user\" FROM doc_assignment_rule_user \
             WHERE parent = $1 AND \"user\" IS NOT NULL AND \"user\" <> '' \
             ORDER BY idx ASC, name ASC",
        )
        .bind(&rule.name)
        .fetch_all(&mut *conn)
        .await?;
        if users.is_empty() {
            continue;
        }

        let assign_expr = parse_condition(rule.assign_condition.as_deref())?;
        let unassign_expr = parse_condition(rule.unassign_condition.as_deref())?;
        let close_expr = parse_condition(rule.close_condition.as_deref())?;

        let table = format!("doc_{}", spec.slug);
        let cols = crate::crud::select_column_list(spec);
        let doc_rows = sqlx::query(&format!(
            "SELECT {cols} FROM \"{table}\" WHERE \"docstatus\" <> 2 ORDER BY \"name\" ASC"
        ))
        .fetch_all(&mut *conn)
        .await?;

        let mut current_index = rule.current_index;
        let mut last_user = rule.last_user.clone();
        let mut changed = false;

        for doc_row in doc_rows {
            let doc = crate::crud::row_to_json(&doc_row, spec)?;
            let Some(doc_name) = doc
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
            else {
                continue;
            };

            if evaluate_assignment_condition(close_expr.as_ref(), &doc, false)
                || evaluate_assignment_condition(unassign_expr.as_ref(), &doc, false)
            {
                let closed = sqlx::query(
                    "UPDATE doc_todo \
                     SET status = 'Closed', modified = NOW(), modified_by = $3 \
                     WHERE reference_type = $1 AND reference_name = $2 \
                       AND status = 'Open' AND assignment_rule = $4",
                )
                .bind(&spec.name)
                .bind(&doc_name)
                .bind(&rule.owner)
                .bind(&rule.name)
                .execute(&mut *conn)
                .await?;
                if closed.rows_affected() > 0 {
                    changed = true;
                }
                continue;
            }

            if !evaluate_assignment_condition(assign_expr.as_ref(), &doc, true) {
                continue;
            }

            let already_assigned: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM doc_todo \
                 WHERE reference_type = $1 AND reference_name = $2 AND status = 'Open')",
            )
            .bind(&spec.name)
            .bind(&doc_name)
            .fetch_one(&mut *conn)
            .await?;
            if already_assigned {
                continue;
            }

            let mode = rule.rule.as_deref().unwrap_or("Round Robin");
            let chosen = match mode {
                "Based on Field" => {
                    let Some(field_name) = rule.field.as_deref().map(str::trim) else {
                        continue;
                    };
                    let Some(user) = doc
                        .get(field_name)
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|u| !u.is_empty())
                        .map(str::to_owned)
                    else {
                        continue;
                    };
                    user
                }
                "Load Balancing" => {
                    let counts: Vec<(Option<String>, i64)> = sqlx::query_as(
                        "SELECT allocated_to, COUNT(*) FROM doc_todo \
                         WHERE status = 'Open' AND allocated_to = ANY($1) \
                         GROUP BY allocated_to",
                    )
                    .bind(&users)
                    .fetch_all(&mut *conn)
                    .await?;
                    let mut count_map: std::collections::HashMap<String, i64> =
                        std::collections::HashMap::new();
                    for (user, count) in counts {
                        if let Some(user) = user {
                            count_map.insert(user, count);
                        }
                    }
                    users
                        .iter()
                        .min_by_key(|user| count_map.get(*user).copied().unwrap_or(0))
                        .cloned()
                        .unwrap_or_else(|| users[0].clone())
                }
                _ => {
                    let len = users.len();
                    let safe_index = if current_index < 0 {
                        0
                    } else {
                        (current_index as usize) % len
                    };
                    let user = users[safe_index].clone();
                    current_index += 1;
                    user
                }
            };

            let todo_name = format!("TSK-{}", Uuid::new_v4().simple());
            let description = rule
                .description
                .as_deref()
                .map(str::trim)
                .filter(|d| !d.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    format!("Penugasan otomatis {} oleh aturan {}", spec.name, rule.name)
                });
            sqlx::query(
                "INSERT INTO doc_todo \
                    (name, status, priority, date, allocated_to, description, reference_type, \
                     reference_name, assigned_by, sender, assignment_rule, owner, modified_by) \
                 VALUES ($1, 'Open', 'Medium', $2, $3, $4, $5, $6, $7, $8, $9, $7, $7)",
            )
            .bind(&todo_name)
            .bind(today)
            .bind(&chosen)
            .bind(&description)
            .bind(&spec.name)
            .bind(&doc_name)
            .bind(&rule.owner)
            .bind(&spec.name)
            .bind(&rule.name)
            .execute(&mut *conn)
            .await?;
            last_user = Some(chosen);
            changed = true;
            created_total += 1;
        }

        if changed {
            sqlx::query(
                "UPDATE doc_assignment_rule \
                 SET last_user = $2, current_index = $3, modified = NOW(), modified_by = $4 \
                 WHERE name = $1",
            )
            .bind(&rule.name)
            .bind(last_user)
            .bind(current_index)
            .bind(&rule.owner)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(format!("assignment_rule: {created_total} penugasan dibuat"))
}

async fn list_jobs(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    crate::lifecycle::ensure_policy(
        &state,
        &principal,
        "scheduled_job_type",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, method, frequency, cron_format, stopped, create_log, last_execution \
         FROM doc_scheduled_job_type \
         ORDER BY name ASC",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;

    let now = Utc::now();
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let name: String = row.try_get("name")?;
        let method: Option<String> = row.try_get("method")?;
        let frequency: Option<String> = row.try_get("frequency")?;
        let cron_format: Option<String> = row.try_get("cron_format")?;
        let stopped: bool = row.try_get("stopped")?;
        let create_log: bool = row.try_get("create_log")?;
        let last_execution: Option<DateTime<Utc>> = row.try_get("last_execution")?;
        let due = !stopped
            && is_job_due(
                frequency.as_deref(),
                cron_format.as_deref(),
                last_execution,
                now,
            );
        let next_execution = next_execution_time(frequency.as_deref(), last_execution, now)
            .map(|dt| dt.to_rfc3339());
        items.push(json!({
            "name": name,
            "method": method,
            "frequency": frequency,
            "cron_format": cron_format,
            "stopped": stopped,
            "create_log": create_log,
            "last_execution": last_execution.map(|dt| dt.to_rfc3339()),
            "next_execution": next_execution,
            "due": due,
        }));
    }
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

async fn list_pending_jobs(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    crate::lifecycle::ensure_policy(
        &state,
        &principal,
        "scheduled_job_type",
        PermissionAction::Read,
    )
    .await?;
    crate::lifecycle::ensure_policy(&state, &principal, "auto_repeat", PermissionAction::Read)
        .await?;

    let now = Utc::now();
    let today = now.date_naive();
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let job_rows = sqlx::query(
        "SELECT name, method, frequency, cron_format, last_execution \
         FROM doc_scheduled_job_type \
         WHERE stopped = FALSE \
         ORDER BY name ASC",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    let auto_repeat_rows = sqlx::query(
        "SELECT name, reference_doctype, reference_document, frequency, next_schedule_date \
         FROM doc_auto_repeat \
         WHERE disabled = FALSE AND status = 'Active' \
           AND (start_date IS NULL OR start_date <= $1) \
           AND (end_date IS NULL OR end_date >= $1) \
           AND COALESCE(next_schedule_date, start_date, $1) <= $1 \
         ORDER BY name ASC",
    )
    .bind(today)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;

    let mut items = Vec::new();
    for row in job_rows {
        let frequency: Option<String> = row.try_get("frequency")?;
        let cron_format: Option<String> = row.try_get("cron_format")?;
        let last_execution: Option<DateTime<Utc>> = row.try_get("last_execution")?;
        if is_job_due(
            frequency.as_deref(),
            cron_format.as_deref(),
            last_execution,
            now,
        ) {
            items.push(json!({
                "name": row.try_get::<String, _>("name")?,
                "method": row.try_get::<Option<String>, _>("method")?,
                "frequency": frequency,
                "last_execution": last_execution.map(|dt| dt.to_rfc3339()),
            }));
        }
    }
    let mut auto_repeats = Vec::new();
    for row in auto_repeat_rows {
        auto_repeats.push(json!({
            "name": row.try_get::<String, _>("name")?,
            "reference_doctype": row.try_get::<Option<String>, _>("reference_doctype")?,
            "reference_document": row.try_get::<Option<String>, _>("reference_document")?,
            "frequency": row.try_get::<Option<String>, _>("frequency")?,
            "next_schedule_date": row
                .try_get::<Option<NaiveDate>, _>("next_schedule_date")?
                .map(|d| d.to_string()),
        }));
    }
    let total = items.len() + auto_repeats.len();
    Ok(Json(json!({
        "items": items,
        "auto_repeats": auto_repeats,
        "total": total,
    })))
}

async fn drain_jobs(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    crate::lifecycle::ensure_policy(
        &state,
        &principal,
        "scheduled_job_type",
        PermissionAction::Write,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let summary = drain_due_scheduled_jobs_on_conn(tx.tx_mut(), &state.registry).await?;
    tx.commit().await?;
    Ok(Json(json!(summary)))
}
