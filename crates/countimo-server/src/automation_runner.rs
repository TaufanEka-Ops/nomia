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

async fn execute_job_handler(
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
        other => Err(ServerError::NotImplemented(format!(
            "handler scheduled job '{other}' tidak dikenali"
        ))),
    }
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
