//! PG16 integration: Tahap 3-K scheduled job handlers (expiry, status, reminders, health).

use std::path::Path;
use std::sync::Arc;

use chrono::{Datelike, Duration, NaiveDate, Utc};
use countimo_metadata::MetadataRegistry;
use countimo_server::automation_runner::execute_job_handler;
use rust_decimal::Decimal;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&db_url)
        .await
        .expect("connect PostgreSQL 16");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
}

fn registry() -> Arc<MetadataRegistry> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    Arc::new(MetadataRegistry::load_from_dir(&specs).expect("load specs"))
}

fn unique_suffix() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
        .to_string();
    nanos[nanos.len().saturating_sub(10)..].to_owned()
}

async fn run_job(pool: &PgPool, registry: &MetadataRegistry, method: &str) -> String {
    let mut tx = pool.begin().await.unwrap();
    let result = execute_job_handler(tx.as_mut(), registry, method)
        .await
        .unwrap_or_else(|err| panic!("method {method} gagal: {err}"));
    tx.commit().await.unwrap();
    result
}

#[tokio::test]
async fn scheduled_job_handlers_update_real_rows() {
    let pool = setup_pool().await;
    let registry = registry();
    let suffix = unique_suffix();
    let today = Utc::now().date_naive();
    let yesterday = today - Duration::days(1);
    let tomorrow = today + Duration::days(1);

    // --- Expiry: quotation + supplier quotation ---
    let quote = format!("Q-EXP-{suffix}");
    let sq = format!("SQ-EXP-{suffix}");
    sqlx::query(
        "INSERT INTO doc_quotation (name, status, valid_till, docstatus) \
         VALUES ($1, 'Open', $2, 0)",
    )
    .bind(&quote)
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_supplier_quotation (name, status, valid_till, docstatus) \
         VALUES ($1, 'Submitted', $2, 0)",
    )
    .bind(&sq)
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.selling.doctype.quotation.quotation.set_expired_status",
    )
    .await;
    run_job(
        &pool,
        &registry,
        "erpnext.buying.doctype.supplier_quotation.supplier_quotation.set_expired_status",
    )
    .await;
    let quote_status: String =
        sqlx::query_scalar("SELECT status FROM doc_quotation WHERE name = $1")
            .bind(&quote)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(quote_status, "Expired");
    let sq_status: String =
        sqlx::query_scalar("SELECT status FROM doc_supplier_quotation WHERE name = $1")
            .bind(&sq)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(sq_status, "Expired");

    // --- Contract status ---
    let contract_active = format!("CTR-A-{suffix}");
    let contract_expired = format!("CTR-E-{suffix}");
    sqlx::query(
        "INSERT INTO doc_contract (name, status, start_date, end_date) \
         VALUES ($1, 'Unsigned', $2, $3)",
    )
    .bind(&contract_active)
    .bind(yesterday)
    .bind(tomorrow)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_contract (name, status, start_date, end_date) \
         VALUES ($1, 'Active', $2, $3)",
    )
    .bind(&contract_expired)
    .bind(today - Duration::days(30))
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.crm.doctype.contract.contract.update_status_for_contracts",
    )
    .await;
    let active: String = sqlx::query_scalar("SELECT status FROM doc_contract WHERE name = $1")
        .bind(&contract_active)
        .fetch_one(&pool)
        .await
        .unwrap();
    let expired: String = sqlx::query_scalar("SELECT status FROM doc_contract WHERE name = $1")
        .bind(&contract_expired)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(active, "Active");
    assert_eq!(expired, "Inactive");

    // --- Project billing, status, reminders, email ---
    let project = format!("PROJ-{suffix}");
    let owner = format!("owner-{suffix}@example.id");
    sqlx::query(
        "INSERT INTO doc_project \
            (name, project_name, status, collect_progress, expected_end_date, owner) \
         VALUES ($1, $1, 'Open', TRUE, $2, $3)",
    )
    .bind(&project)
    .bind(tomorrow)
    .bind(&owner)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_order \
            (name, project, company, docstatus, grand_total) \
         VALUES ($1, $2, 'PT Test', 1, 150000)",
    )
    .bind(format!("SO-{suffix}"))
    .bind(&project)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_invoice \
            (name, project, company, docstatus, grand_total) \
         VALUES ($1, $2, 'PT Test', 1, 100000)",
    )
    .bind(format!("SI-{suffix}"))
    .bind(&project)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_task \
            (name, project, subject, status, progress, docstatus) \
         VALUES ($1, $2, 'Tugas 1', 'Open', 40, 0), ($3, $2, 'Tugas 2', 'Completed', 100, 0)",
    )
    .bind(format!("TASK-A-{suffix}"))
    .bind(&project)
    .bind(format!("TASK-B-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_project_user \
            (name, parent, parenttype, parentfield, idx, \"user\", email) \
         VALUES ($1, $2, 'Project', 'users', 1, 'proj-user', $3)",
    )
    .bind(format!("PU-{suffix}"))
    .bind(&project)
    .bind(format!("user-{suffix}@example.id"))
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.projects.doctype.project.project.update_project_sales_billing",
    )
    .await;
    run_job(
        &pool,
        &registry,
        "erpnext.projects.doctype.project.project.collect_project_status",
    )
    .await;
    run_job(
        &pool,
        &registry,
        "erpnext.projects.doctype.project.project.hourly_reminder",
    )
    .await;
    run_job(
        &pool,
        &registry,
        "erpnext.projects.doctype.project.project.send_project_status_email_to_users",
    )
    .await;
    let project_row = sqlx::query(
        "SELECT total_sales_amount, total_billed_amount, percent_complete, status \
         FROM doc_project WHERE name = $1",
    )
    .bind(&project)
    .fetch_one(&pool)
    .await
    .unwrap();
    let total_sales: Decimal = project_row.try_get("total_sales_amount").unwrap();
    let total_billed: Decimal = project_row.try_get("total_billed_amount").unwrap();
    let percent: Decimal = project_row.try_get("percent_complete").unwrap();
    assert_eq!(total_sales, Decimal::from(150_000));
    assert_eq!(total_billed, Decimal::from(100_000));
    assert_eq!(percent, Decimal::from(70));
    let reminder_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_notification_log \
         WHERE document_type = 'Project' AND document_name = $1 AND type = 'Project Reminder'",
    )
    .bind(&project)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reminder_count, 1);
    let queue_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_email_queue q \
         JOIN doc_email_queue_recipient r ON r.parent = q.name \
         WHERE q.reference_doctype = 'Project' AND q.reference_name = $1 \
           AND r.recipient = $2",
    )
    .bind(&project)
    .bind(format!("user-{suffix}@example.id"))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(queue_count, 1);

    // --- SLA agreements and issues ---
    let sla = format!("SLA-{suffix}");
    sqlx::query(
        "INSERT INTO doc_service_level_agreement (name, enabled, end_date) \
         VALUES ($1, TRUE, $2)",
    )
    .bind(&sla)
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.support.doctype.service_level_agreement.service_level_agreement.check_agreement_status",
    )
    .await;
    let sla_enabled: bool =
        sqlx::query_scalar("SELECT enabled FROM doc_service_level_agreement WHERE name = $1")
            .bind(&sla)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!sla_enabled);

    let issue_overdue = format!("ISS-OVER-{suffix}");
    let issue_closed = format!("ISS-CLOSE-{suffix}");
    sqlx::query(
        "INSERT INTO doc_issue \
            (name, subject, status, response_by, agreement_status) \
         VALUES ($1, 'Keluhan A', 'Open', NOW() - INTERVAL '2 hours', 'First Response Due'), \
                ($2, 'Keluhan B', 'Replied', NULL, 'Fulfilled')",
    )
    .bind(&issue_overdue)
    .bind(&issue_closed)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE doc_issue SET modified = NOW() - INTERVAL '10 days' WHERE name = $1")
        .bind(&issue_closed)
        .execute(&pool)
        .await
        .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.support.doctype.service_level_agreement.service_level_agreement.fail_overdue_agreements",
    )
    .await;
    run_job(
        &pool,
        &registry,
        "erpnext.support.doctype.issue.issue.auto_close_tickets",
    )
    .await;
    let overdue_status: String =
        sqlx::query_scalar("SELECT agreement_status FROM doc_issue WHERE name = $1")
            .bind(&issue_overdue)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(overdue_status, "Failed");
    let ticket_status: String = sqlx::query_scalar("SELECT status FROM doc_issue WHERE name = $1")
        .bind(&issue_closed)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(ticket_status, "Closed");

    // --- Opportunity auto close ---
    let opp = format!("OPP-{suffix}");
    sqlx::query(
        "INSERT INTO doc_opportunity (name, status, expected_closing, docstatus) \
         VALUES ($1, 'Open', $2, 0)",
    )
    .bind(&opp)
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.crm.doctype.opportunity.opportunity.auto_close_opportunity",
    )
    .await;
    let opp_status: String =
        sqlx::query_scalar("SELECT status FROM doc_opportunity WHERE name = $1")
            .bind(&opp)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(opp_status, "Lost");

    // --- Appointment expiry ---
    let appointment = format!("APT-{suffix}");
    sqlx::query(
        "INSERT INTO doc_appointment (name, scheduled_time, email_verified, status) \
         VALUES ($1, NOW() - INTERVAL '1 hour', FALSE, 'Open')",
    )
    .bind(&appointment)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.crm.doctype.appointment.appointment.handle_expired_unverified_appointments",
    )
    .await;
    let apt_status: String =
        sqlx::query_scalar("SELECT status FROM doc_appointment WHERE name = $1")
            .bind(&appointment)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(apt_status, "Closed");

    // --- Serial no maintenance status ---
    let serial = format!("SN-{suffix}");
    sqlx::query(
        "INSERT INTO doc_serial_no (name, serial_no, warranty_expiry_date, amc_expiry_date) \
         VALUES ($1, $1, $2, $2)",
    )
    .bind(&serial)
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.stock.doctype.serial_no.serial_no.update_maintenance_status",
    )
    .await;
    let serial_status: String =
        sqlx::query_scalar("SELECT maintenance_status FROM doc_serial_no WHERE name = $1")
            .bind(&serial)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(serial_status, "Out of Warranty");

    // --- Asset maintenance status + maintenance log ---
    let asset = format!("AST-{suffix}");
    let maint = format!("AM-{suffix}");
    let maint_log = format!("AML-{suffix}");
    sqlx::query("INSERT INTO doc_asset (name, status) VALUES ($1, 'Submitted')")
        .bind(&asset)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO doc_asset_maintenance (name, asset_name) VALUES ($1, $2)")
        .bind(&maint)
        .bind(&asset)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO doc_asset_maintenance_task \
            (name, parent, parenttype, parentfield, idx, next_due_date, maintenance_status) \
         VALUES ($1, $2, 'Asset Maintenance', 'asset_maintenance_tasks', 1, $3, 'Planned')",
    )
    .bind(format!("AMT-{suffix}"))
    .bind(&maint)
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_asset_maintenance_log \
            (name, due_date, maintenance_status) \
         VALUES ($1, $2, 'Planned')",
    )
    .bind(&maint_log)
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.assets.doctype.asset.asset.update_maintenance_status",
    )
    .await;
    run_job(
        &pool,
        &registry,
        "erpnext.assets.doctype.asset_maintenance_log.asset_maintenance_log.update_asset_maintenance_log_status",
    )
    .await;
    let asset_status: String = sqlx::query_scalar("SELECT status FROM doc_asset WHERE name = $1")
        .bind(&asset)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(asset_status, "In Maintenance");
    let log_status: String = sqlx::query_scalar(
        "SELECT maintenance_status FROM doc_asset_maintenance_log WHERE name = $1",
    )
    .bind(&maint_log)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(log_status, "Overdue");

    // --- Task overdue ---
    let overdue_task = format!("TASK-OV-{suffix}");
    sqlx::query(
        "INSERT INTO doc_task (name, subject, status, exp_end_date, docstatus) \
         VALUES ($1, 'Terlambat', 'Open', NOW() - INTERVAL '1 day', 0)",
    )
    .bind(&overdue_task)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.projects.doctype.task.task.set_tasks_as_overdue",
    )
    .await;
    let task_status: String = sqlx::query_scalar("SELECT status FROM doc_task WHERE name = $1")
        .bind(&overdue_task)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(task_status, "Overdue");

    // --- Email campaign status + campaign send ---
    let campaign_active = format!("CMP-A-{suffix}");
    let campaign_done = format!("CMP-D-{suffix}");
    let lead = format!("LEAD-{suffix}");
    sqlx::query(
        "INSERT INTO doc_email_campaign \
            (name, campaign_name, email_campaign_for, start_date, end_date, status) \
         VALUES ($1, 'Aktif', 'Lead', $2, $3, 'Scheduled'), \
                ($4, 'Selesai', 'Lead', $5, $6, 'In Progress')",
    )
    .bind(&campaign_active)
    .bind(yesterday)
    .bind(tomorrow)
    .bind(&campaign_done)
    .bind(today - Duration::days(10))
    .bind(yesterday)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_lead (name, lead_name, email_id, status) VALUES ($1, $1, $2, 'Open')",
    )
    .bind(&lead)
    .bind(format!("lead-{suffix}@example.id"))
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.crm.doctype.email_campaign.email_campaign.set_email_campaign_status",
    )
    .await;
    run_job(
        &pool,
        &registry,
        "erpnext.crm.doctype.email_campaign.email_campaign.send_email_to_leads_or_contacts",
    )
    .await;
    let active_status: String =
        sqlx::query_scalar("SELECT status FROM doc_email_campaign WHERE name = $1")
            .bind(&campaign_active)
            .fetch_one(&pool)
            .await
            .unwrap();
    let done_status: String =
        sqlx::query_scalar("SELECT status FROM doc_email_campaign WHERE name = $1")
            .bind(&campaign_done)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(active_status, "In Progress");
    assert_eq!(done_status, "Completed");
    let campaign_queue: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_email_queue \
         WHERE reference_doctype = 'Email Campaign' AND reference_name = $1",
    )
    .bind(&campaign_active)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(campaign_queue, 1);

    // --- BOM latest price recalculation ---
    let item = format!("ITEM-BOM-{suffix}");
    let bom = format!("BOM-{suffix}");
    sqlx::query(
        "INSERT INTO doc_item (name, item_code, item_name, last_purchase_rate, standard_rate) \
         VALUES ($1, $1, 'Bahan', 5000, 4000)",
    )
    .bind(&item)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bom (name, item, operating_cost, raw_material_cost, total_cost) \
         VALUES ($1, $2, 100, 0, 0)",
    )
    .bind(&bom)
    .bind(&item)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bom_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, amount) \
         VALUES ($1, $2, 'BOM', 'items', 1, $3, 2, 100, 200)",
    )
    .bind(format!("BOMI-{suffix}"))
    .bind(&bom)
    .bind(&item)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.manufacturing.doctype.bom_update_tool.bom_update_tool.auto_update_latest_price_in_all_boms",
    )
    .await;
    let bom_row = sqlx::query("SELECT raw_material_cost, total_cost FROM doc_bom WHERE name = $1")
        .bind(&bom)
        .fetch_one(&pool)
        .await
        .unwrap();
    let raw_cost: Decimal = bom_row.try_get("raw_material_cost").unwrap();
    let total_cost: Decimal = bom_row.try_get("total_cost").unwrap();
    assert_eq!(raw_cost, Decimal::from(10_000));
    assert_eq!(total_cost, Decimal::from(10_100));

    // --- Bank transaction rule evaluation ---
    let rule = format!("BTR-{suffix}");
    let bt = format!("BT-RULE-{suffix}");
    sqlx::query(
        "INSERT INTO doc_bank_transaction_rule \
            (name, rule_name, transaction_type, min_amount, max_amount, company, \
             classify_as, party_type, party) \
         VALUES ($1, $1, 'Withdrawal', 100, 1000, $2, 'Payment Entry', 'Supplier', 'SUP-1')",
    )
    .bind(&rule)
    .bind(format!("PT Rule {suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bank_transaction \
            (name, date, deposit, withdrawal, company, transaction_type, is_rule_evaluated) \
         VALUES ($1, $2, 0, 500, $3, 'Withdrawal', FALSE)",
    )
    .bind(&bt)
    .bind(today)
    .bind(format!("PT Rule {suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.accounts.doctype.bank_transaction_rule.bank_transaction_rule.scheduler_run_rule_evaluation",
    )
    .await;
    let bt_row = sqlx::query(
        "SELECT is_rule_evaluated, matched_transaction_rule, party \
         FROM doc_bank_transaction WHERE name = $1",
    )
    .bind(&bt)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(bt_row.try_get::<bool, _>("is_rule_evaluated").unwrap());
    assert_eq!(
        bt_row
            .try_get::<Option<String>, _>("matched_transaction_rule")
            .unwrap()
            .as_deref(),
        Some(rule.as_str())
    );
    assert_eq!(
        bt_row
            .try_get::<Option<String>, _>("party")
            .unwrap()
            .as_deref(),
        Some("SUP-1")
    );

    // --- Reorder item -> material request ---
    let reorder_item = format!("ITEM-REORD-{suffix}");
    let warehouse = format!("WH-{suffix}");
    let mr_company = format!("PT Reorder {suffix}");
    sqlx::query(
        "INSERT INTO doc_item (name, item_code, item_name, safety_stock) \
         VALUES ($1, $1, 'Barang Reorder', 2)",
    )
    .bind(&reorder_item)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bin \
            (name, item_code, warehouse, actual_qty, projected_qty, company, stock_uom) \
         VALUES ($1, $2, $3, 2, 2, $4, 'Unit')",
    )
    .bind(format!("BIN-{suffix}"))
    .bind(&reorder_item)
    .bind(&warehouse)
    .bind(&mr_company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_item_reorder \
            (name, parent, parenttype, parentfield, idx, warehouse, \
             warehouse_reorder_level, warehouse_reorder_qty) \
         VALUES ($1, $2, 'Item', 'reorder_levels', 1, $3, 5, 10)",
    )
    .bind(format!("IR-{suffix}"))
    .bind(&reorder_item)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    run_job(&pool, &registry, "erpnext.stock.reorder_item.reorder_item").await;
    let reorder_qty: Decimal = sqlx::query_scalar(
        "SELECT mri.qty FROM doc_material_request mr \
         JOIN doc_material_request_item mri ON mri.parent = mr.name \
         WHERE mr.auto_created_via_reorder = TRUE AND mri.item_code = $1 \
           AND mri.warehouse = $2",
    )
    .bind(&reorder_item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reorder_qty, Decimal::from(10));

    // --- Flow trigger scheduled dispatch ---
    let trigger = format!("TRG-{suffix}");
    sqlx::query(
        "INSERT INTO doc_flow_trigger (name, title, enabled, cron_expression) \
         VALUES ($1, $1, TRUE, '* * * * *')",
    )
    .bind(&trigger)
    .execute(&pool)
    .await
    .unwrap();
    run_job(&pool, &registry, "frappe.flow.triggers.dispatch_scheduled").await;
    let last_fired: Option<chrono::DateTime<Utc>> =
        sqlx::query_scalar("SELECT last_fired_at FROM doc_flow_trigger WHERE name = $1")
            .bind(&trigger)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(last_fired.is_some());

    // --- Event digest notification ---
    let event = format!("EVT-{suffix}");
    let event_owner = format!("event-{suffix}@example.id");
    sqlx::query(
        "INSERT INTO doc_event \
            (name, subject, starts_on, send_reminder, owner) \
         VALUES ($1, 'Rapat', $2, TRUE, $3)",
    )
    .bind(&event)
    .bind(Utc::now() + Duration::hours(1))
    .bind(&event_owner)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "frappe.desk.doctype.event.event.send_event_digest",
    )
    .await;
    let event_log: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_notification_log \
         WHERE document_type = 'Event' AND document_name = $1 AND for_user = $2",
    )
    .bind(&event)
    .bind(&event_owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(event_log, 1);

    // --- Statement of accounts auto email ---
    let soa = format!("SOA-{suffix}");
    sqlx::query(
        "INSERT INTO doc_process_statement_of_accounts \
            (name, company, subject, body, enable_auto_email, start_date) \
         VALUES ($1, 'PT Soa', 'Pernyataan', 'Isi', TRUE, $2)",
    )
    .bind(&soa)
    .bind(today)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_process_statement_of_accounts_customer \
            (name, parent, parenttype, parentfield, idx, customer, primary_email) \
         VALUES ($1, $2, 'Process Statement Of Accounts', 'customers', 1, 'CUST-1', $3)",
    )
    .bind(format!("SOAC-{suffix}"))
    .bind(&soa)
    .bind(format!("soa-{suffix}@example.id"))
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.accounts.doctype.process_statement_of_accounts.process_statement_of_accounts.send_auto_email",
    )
    .await;
    let soa_queue: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_email_queue \
         WHERE reference_doctype = 'Process Statement Of Accounts' AND reference_name = $1",
    )
    .bind(&soa)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(soa_queue, 1);

    // --- Email digest + auto email report ---
    let digest = format!("DIG-{suffix}");
    let auto_report = format!("AER-{suffix}");
    sqlx::query(
        "INSERT INTO doc_email_digest (name, enabled, company) VALUES ($1, TRUE, 'PT Digest')",
    )
    .bind(&digest)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_email_digest_recipient \
            (name, parent, parenttype, parentfield, idx, recipient) \
         VALUES ($1, $2, 'Email Digest', 'recipients', 1, $3)",
    )
    .bind(format!("DIGR-{suffix}"))
    .bind(&digest)
    .bind(format!("digest-{suffix}@example.id"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_auto_email_report \
            (name, report, enabled, frequency, email_to) \
         VALUES ($1, 'trial_balance', TRUE, 'Daily', $2)",
    )
    .bind(&auto_report)
    .bind(format!("report-{suffix}@example.id"))
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.setup.doctype.email_digest.email_digest.send",
    )
    .await;
    run_job(
        &pool,
        &registry,
        "frappe.email.doctype.auto_email_report.auto_email_report.send_daily",
    )
    .await;
    let digest_queue: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_email_queue \
         WHERE reference_doctype = 'Email Digest' AND reference_name = $1",
    )
    .bind(&digest)
    .fetch_one(&pool)
    .await
    .unwrap();
    let report_queue: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_email_queue \
         WHERE reference_doctype = 'Auto Email Report' AND reference_name = $1",
    )
    .bind(&auto_report)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(digest_queue, 1);
    assert_eq!(report_queue, 1);

    // --- Fiscal year auto create ---
    let year = Utc::now().year() + 1;
    sqlx::query("DELETE FROM doc_fiscal_year WHERE year = $1")
        .bind(year.to_string())
        .execute(&pool)
        .await
        .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.accounts.doctype.fiscal_year.fiscal_year.auto_create_fiscal_year",
    )
    .await;
    let fy_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM doc_fiscal_year WHERE year = $1)")
            .bind(year.to_string())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(fy_exists);

    // --- Open leads/opportunities from today's event ---
    let event_lead = format!("LEAD-EVT-{suffix}");
    let event_opp = format!("OPP-EVT-{suffix}");
    sqlx::query("INSERT INTO doc_lead (name, lead_name, status) VALUES ($1, $1, 'Replied')")
        .bind(&event_lead)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO doc_opportunity (name, status, docstatus) VALUES ($1, 'Replied', 0)")
        .bind(&event_opp)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO doc_event (name, subject, starts_on, reference_doctype, reference_docname) \
         VALUES ($1, 'Follow up', NOW(), 'Lead', $2), ($3, 'Follow up 2', NOW(), 'Opportunity', $4)",
    )
    .bind(format!("EVT-L-{suffix}"))
    .bind(&event_lead)
    .bind(format!("EVT-O-{suffix}"))
    .bind(&event_opp)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.crm.utils.open_leads_opportunities_based_on_todays_event",
    )
    .await;
    let lead_status: String = sqlx::query_scalar("SELECT status FROM doc_lead WHERE name = $1")
        .bind(&event_lead)
        .fetch_one(&pool)
        .await
        .unwrap();
    let opp_status: String =
        sqlx::query_scalar("SELECT status FROM doc_opportunity WHERE name = $1")
            .bind(&event_opp)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lead_status, "Open");
    assert_eq!(opp_status, "Open");

    // --- Clear read notifications ---
    let old_log = format!("NL-OLD-{suffix}");
    sqlx::query(
        "INSERT INTO doc_notification_log (name, type, read, creation) \
         VALUES ($1, 'Old', TRUE, NOW() - INTERVAL '40 days')",
    )
    .bind(&old_log)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "frappe.desk.notifications.clear_notifications",
    )
    .await;
    let log_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM doc_notification_log WHERE name = $1)")
            .bind(&old_log)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!log_exists);

    // --- Expired session cleanup + old backup history cleanup ---
    let account_id = uuid::Uuid::new_v4().to_string();
    let session_id = uuid::Uuid::new_v4().to_string();
    let token_id = uuid::Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO sys_auth_account \
            (auth_account_id, user_id, username, password_hash, tier) \
         VALUES ($1::uuid, $2, $2, 'hash', 3)",
    )
    .bind(&account_id)
    .bind(format!("session-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sys_device_session \
            (session_id, auth_account_id, device_id, device_name, \
             public_key_ed25519_b64, fingerprint_sha256) \
         VALUES ($1::uuid, $2::uuid, $3, 'Test Device', 'key', 'fingerprint')",
    )
    .bind(&session_id)
    .bind(&account_id)
    .bind(format!("dev-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sys_refresh_token \
            (token_id, family_id, session_id, auth_account_id, token_hash_hex, expires_at) \
         VALUES ($1::uuid, $1::uuid, $2::uuid, $3::uuid, $4, NOW() - INTERVAL '1 day')",
    )
    .bind(&token_id)
    .bind(&session_id)
    .bind(&account_id)
    .bind(format!("hash-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    run_job(&pool, &registry, "frappe.sessions.clear_expired_sessions").await;
    let token_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM sys_refresh_token WHERE token_id = $1::uuid)",
    )
    .bind(&token_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!token_exists);

    let backup_id = uuid::Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO sys_backup_history \
            (backup_id, file_path, sha256_hex, size_bytes, backend_kind, created_by, created_at) \
         VALUES ($1::uuid, '/tmp/old.dump', 'abc', 1, 'local', 'tester', NOW() - INTERVAL '45 days')",
    )
    .bind(&backup_id)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "frappe.desk.page.backups.backups.delete_downloadable_backups",
    )
    .await;
    let backup_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM sys_backup_history WHERE backup_id = $1::uuid)",
    )
    .bind(&backup_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!backup_exists);

    // --- Resume queued BOM cost update log ---
    let bom_log = format!("BUPL-{suffix}");
    sqlx::query(
        "INSERT INTO doc_bom_update_log \
            (name, update_type, status, current_bom) \
         VALUES ($1, 'Update Cost', 'Queued', $2)",
    )
    .bind(&bom_log)
    .bind(&bom)
    .execute(&pool)
    .await
    .unwrap();
    run_job(
        &pool,
        &registry,
        "erpnext.manufacturing.doctype.bom_update_log.bom_update_log.resume_bom_cost_update_jobs",
    )
    .await;
    let bom_log_status: String =
        sqlx::query_scalar("SELECT status FROM doc_bom_update_log WHERE name = $1")
            .bind(&bom_log)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(bom_log_status, "Completed");

    // Keep the date helpers exercised for deterministic fixture bounds.
    let _ = NaiveDate::from_ymd_opt(2026, 1, 1);
}
