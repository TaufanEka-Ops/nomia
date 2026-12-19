//! PG16 integration: grouped Phase 3 report engine across all operational modules.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::report_engine::{all_specs, run_grouped_report, spec_for};
use countimo_server::reports_routes::RunReportRequest;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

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

fn principal(company: &str, suffix: &str) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-rep-{suffix}"),
        user_id: format!("rep-{suffix}@example.id"),
        username: "report-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-rep-{suffix}"),
        session_id: format!("sess-rep-{suffix}"),
        roles: vec!["System Manager".to_owned(), "Accounts Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn run(state: &AppState, principal: &AuthPrincipal, id: &str, company: &str) -> Value {
    let spec = spec_for(id).unwrap_or_else(|| panic!("spec {id} tidak ada"));
    run_grouped_report(
        state,
        principal,
        &RunReportRequest {
            company: company.to_owned(),
            from_date: None,
            to_date: None,
        },
        spec,
    )
    .await
    .unwrap_or_else(|err| panic!("laporan {id} gagal: {err}"))
}

#[tokio::test]
async fn grouped_reports_run_real_sql_across_modules() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT Laporan {suffix}");
    let principal = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());

    // Accounts + GL
    sqlx::query(
        "INSERT INTO doc_account \
            (name, company, account_name, root_type, account_type, account_currency, \
             is_group, disabled, lft, rgt) \
         VALUES ($1, $2, $1, 'Asset', 'Cash', 'IDR', FALSE, FALSE, 0, 0)",
    )
    .bind(format!("Kas-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_gl_entry \
            (name, company, posting_date, account, voucher_type, voucher_no, \
             party_type, party, debit, credit, is_cancelled) \
         VALUES ($1, $2, '2026-12-01'::date, $3, 'Sales Invoice', $4, 'Customer', 'CUST-1', 500000, 0, FALSE), \
                ($5, $2, '2026-12-01'::date, $3, 'Sales Invoice', $4, 'Customer', 'CUST-1', 0, 500000, FALSE)",
    )
    .bind(format!("GLE-A-{suffix}"))
    .bind(&company)
    .bind(format!("Kas-{suffix}"))
    .bind(format!("SI-GL-{suffix}"))
    .bind(format!("GLE-B-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();

    // Sales invoice + item
    sqlx::query(
        "INSERT INTO doc_sales_invoice \
            (name, company, posting_date, customer, customer_name, status, net_total, grand_total, docstatus) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 'Paid', 500000, 500000, 1)",
    )
    .bind(format!("SI-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_invoice_item \
            (name, parent, parenttype, parentfield, idx, item_code, item_name, qty, rate, amount) \
         VALUES ($1, $2, 'Sales Invoice', 'items', 1, $3, $3, 5, 100000, 500000)",
    )
    .bind(format!("SII-R-{suffix}"))
    .bind(format!("SI-R-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_item (name, item_code, item_name, valuation_rate, standard_rate, safety_stock, is_sales_item) \
         VALUES ($1, $1, $1, 60000, 100000, 10, TRUE)",
    )
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_customer (name, customer_name, customer_group, territory, disabled) \
         VALUES ($1, $1, 'Umum', 'Jawa', FALSE)",
    )
    .bind(format!("CUST-NEW-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();

    // Sales order + item, quotation, purchase order/invoice/receipt, supplier quotation, delivery note
    sqlx::query(
        "INSERT INTO doc_sales_order \
            (name, company, transaction_date, customer, customer_name, grand_total, total_qty, docstatus) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 500000, 5, 1)",
    )
    .bind(format!("SO-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_order_item \
            (name, parent, parenttype, parentfield, idx, item_code, item_name, qty, rate, amount) \
         VALUES ($1, $2, 'Sales Order', 'items', 1, $3, $3, 5, 100000, 500000)",
    )
    .bind(format!("SOI-R-{suffix}"))
    .bind(format!("SO-R-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_quotation \
            (name, company, transaction_date, party_name, customer_name, status, grand_total) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 'Open', 500000)",
    )
    .bind(format!("QUO-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_order \
            (name, company, transaction_date, supplier, supplier_name, status, grand_total, total_qty, docstatus) \
         VALUES ($1, $2, '2026-12-01'::date, 'SUP-1', 'PT Pemasok', 'To Receive', 300000, 3, 1)",
    )
    .bind(format!("PO-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_order_item \
            (name, parent, parenttype, parentfield, idx, item_code, item_name, qty, rate, amount) \
         VALUES ($1, $2, 'Purchase Order', 'items', 1, $3, $3, 3, 100000, 300000)",
    )
    .bind(format!("POI-R-{suffix}"))
    .bind(format!("PO-R-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_invoice \
            (name, company, posting_date, supplier, supplier_name, status, net_total, grand_total, docstatus) \
         VALUES ($1, $2, '2026-12-01'::date, 'SUP-1', 'PT Pemasok', 'Paid', 300000, 300000, 1)",
    )
    .bind(format!("PI-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_receipt \
            (name, company, posting_date, supplier, supplier_name, grand_total, docstatus) \
         VALUES ($1, $2, '2026-12-01'::date, 'SUP-1', 'PT Pemasok', 300000, 1)",
    )
    .bind(format!("PR-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_supplier_quotation \
            (name, company, transaction_date, supplier, supplier_name, status, grand_total) \
         VALUES ($1, $2, '2026-12-01'::date, 'SUP-1', 'PT Pemasok', 'Submitted', 300000)",
    )
    .bind(format!("SQ-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_delivery_note \
            (name, company, posting_date, customer, customer_name, grand_total, docstatus) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 500000, 1)",
    )
    .bind(format!("DN-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();

    // Stock
    sqlx::query(
        "INSERT INTO doc_bin \
            (name, item_code, warehouse, company, actual_qty, projected_qty, reserved_qty, valuation_rate, stock_value, stock_uom) \
         VALUES ($1, $2, $3, $4, 2, 2, 1, 60000, 120000, 'Unit')",
    )
    .bind(format!("BIN-R-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .bind(format!("WH-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_stock_ledger_entry \
            (name, company, item_code, warehouse, posting_date, voucher_type, voucher_no, \
             actual_qty, qty_after_transaction, valuation_rate, stock_value, stock_value_difference, is_cancelled) \
         VALUES ($1, $2, $3, $4, '2026-12-01'::date, 'Purchase Receipt', $5, 2, 2, 60000, 120000, 120000, FALSE)",
    )
    .bind(format!("SLE-R-{suffix}"))
    .bind(&company)
    .bind(format!("ITEM-R-{suffix}"))
    .bind(format!("WH-R-{suffix}"))
    .bind(format!("PR-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_batch (name, batch_id, item, item_name, batch_qty, expiry_date) \
         VALUES ($1, $1, $2, $2, 2, CURRENT_DATE + 10)",
    )
    .bind(format!("BATCH-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_serial_no (name, serial_no, item_code, company, status) \
         VALUES ($1, $1, $2, $3, 'Active')",
    )
    .bind(format!("SN-R-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();

    // Manufacturing + quality
    sqlx::query(
        "INSERT INTO doc_bom (name, company, item, quantity, operating_cost, raw_material_cost, total_cost, is_active) \
         VALUES ($1, $2, $3, 1, 1000, 5000, 6000, TRUE)",
    )
    .bind(format!("BOM-R-{suffix}"))
    .bind(&company)
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bom_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, amount) \
         VALUES ($1, $2, 'BOM', 'items', 1, $3, 2, 2500, 5000)",
    )
    .bind(format!("BOMI-R-{suffix}"))
    .bind(format!("BOM-R-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_job_card \
            (name, company, work_order, operation, status, for_quantity, total_completed_qty, \
             process_loss_qty, total_time_in_mins, posting_date) \
         VALUES ($1, $2, $3, 'Potong', 'Completed', 10, 9, 1, 60, '2026-12-01'::date)",
    )
    .bind(format!("JC-R-{suffix}"))
    .bind(&company)
    .bind(format!("WO-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_production_plan \
            (name, company, item_code, status, posting_date, total_planned_qty, total_produced_qty) \
         VALUES ($1, $2, $3, 'Not Started', '2026-12-01'::date, 10, 0)",
    )
    .bind(format!("PP-R-{suffix}"))
    .bind(&company)
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_quality_inspection \
            (name, company, report_date, item_code, item_name, status) \
         VALUES ($1, $2, '2026-12-01'::date, $3, $3, 'Rejected')",
    )
    .bind(format!("QI-R-{suffix}"))
    .bind(&company)
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();

    // Assets
    sqlx::query(
        "INSERT INTO doc_asset \
            (name, company, purchase_date, item_code, asset_name, total_asset_cost, \
             opening_accumulated_depreciation, value_after_depreciation, status) \
         VALUES ($1, $2, '2026-12-01'::date, $3, 'Mesin', 5000000, 0, 4500000, 'Submitted')",
    )
    .bind(format!("AST-R-{suffix}"))
    .bind(&company)
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_depreciation_schedule \
            (name, parent, parenttype, parentfield, idx, schedule_date, depreciation_amount, accumulated_depreciation_amount) \
         VALUES ($1, $2, 'Asset', 'schedules', 1, '2026-12-31'::date, 500000, 500000)",
    )
    .bind(format!("DS-R-{suffix}"))
    .bind(format!("AST-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_asset_activity (name, asset, date, \"user\", subject) \
         VALUES ($1, $2, NOW(), 'tester', 'Pembelian aset')",
    )
    .bind(format!("AA-R-{suffix}"))
    .bind(format!("AST-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();

    // CRM / Projects / Support
    sqlx::query(
        "INSERT INTO doc_lead \
            (name, company, lead_name, lead_owner, status, email_id, utm_campaign, creation) \
         VALUES ($1, $2, 'Budi', 'sales@example.id', 'Converted', 'budi@example.id', 'IG', NOW())",
    )
    .bind(format!("LEAD-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_opportunity \
            (name, company, party_name, customer_name, status, sales_stage, opportunity_amount, \
             probability, transaction_date, first_response_time) \
         VALUES ($1, $2, 'CUST-1', 'PT Pelanggan', 'Lost', 'Prospecting', 200000, 40, '2026-12-01'::date, 30)",
    )
    .bind(format!("OPP-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_project \
            (name, company, project_name, status, percent_complete, expected_start_date, \
             total_sales_amount, total_billed_amount, total_costing_amount, gross_margin) \
         VALUES ($1, $2, $3, 'Open', 50, '2026-12-01'::date, 500000, 300000, 100000, 200000)",
    )
    .bind(format!("PROJ-R-{suffix}"))
    .bind(&company)
    .bind(format!("Proyek R {suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_timesheet \
            (name, company, start_date, end_date, parent_project, employee_name, \
             total_hours, total_costing_amount, docstatus) \
         VALUES ($1, $2, '2026-12-01'::date, '2026-12-01'::date, $3, 'Budi', 2, 200000, 1)",
    )
    .bind(format!("TS-R-{suffix}"))
    .bind(&company)
    .bind(format!("PROJ-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_timesheet_detail \
            (name, parent, parenttype, parentfield, idx, description, project, hours, costing_rate, costing_amount, billing_amount) \
         VALUES ($1, $2, 'Timesheet', 'time_logs', 1, 'Instalasi', $3, 2, 100000, 200000, 250000)",
    )
    .bind(format!("TSD-R-{suffix}"))
    .bind(format!("TS-R-{suffix}"))
    .bind(format!("PROJ-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_issue \
            (name, company, subject, status, priority, issue_type, opening_date, first_response_time) \
         VALUES ($1, $2, 'Keluhan', 'Open', 'High', 'Hardware', '2026-12-01'::date, 15)",
    )
    .bind(format!("ISS-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_maintenance_schedule \
            (name, company, customer, customer_name, transaction_date, status) \
         VALUES ($1, $2, 'CUST-1', 'PT Pelanggan', '2026-12-01'::date, 'Draft')",
    )
    .bind(format!("MS-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();

    // Subcontracting
    sqlx::query(
        "INSERT INTO doc_subcontracting_order \
            (name, company, transaction_date, supplier, supplier_name, status, total_qty, total) \
         VALUES ($1, $2, '2026-12-01'::date, 'SUP-1', 'PT Pemasok', 'Open', 10, 1000000)",
    )
    .bind(format!("SCO-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_subcontracting_order_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, received_qty, rate, amount) \
         VALUES ($1, $2, 'Subcontracting Order', 'items', 1, $3, 10, 4, 100000, 1000000)",
    )
    .bind(format!("SCOI-R-{suffix}"))
    .bind(format!("SCO-R-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_subcontracting_order_supplied_item \
            (name, parent, parenttype, parentfield, idx, rm_item_code, required_qty, supplied_qty, consumed_qty) \
         VALUES ($1, $2, 'Subcontracting Order', 'supplied_items', 1, $3, 5, 2, 1)",
    )
    .bind(format!("SCOS-R-{suffix}"))
    .bind(format!("SCO-R-{suffix}"))
    .bind(format!("ITEM-R-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_subcontracting_inward_order \
            (name, company, customer, customer_name, status, transaction_date) \
         VALUES ($1, $2, 'CUST-1', 'PT Pelanggan', 'Open', '2026-12-01'::date)",
    )
    .bind(format!("SCIO-R-{suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();

    // All grouped reports must execute real SQL without errors.
    for spec in all_specs() {
        let result = run(&state, &principal, spec.id, &company).await;
        assert_eq!(result["report"], spec.id);
        assert!(
            result["items"].is_array(),
            "laporan {} harus mengembalikan items",
            spec.id
        );
    }

    let account_balance = run(&state, &principal, "account_balance", &company).await;
    assert_eq!(account_balance["total"], 1);
    let sales_register = run(&state, &principal, "sales_register", &company).await;
    assert_eq!(sales_register["total"], 1);
    let gross_profit = run(&state, &principal, "gross_profit", &company).await;
    let profit = gross_profit["items"][0]["gross_profit"]
        .as_str()
        .unwrap_or("0")
        .parse::<rust_decimal::Decimal>()
        .unwrap();
    assert!(profit > rust_decimal::Decimal::ZERO);
    let stock_balance = run(&state, &principal, "stock_balance", &company).await;
    assert_eq!(stock_balance["total"], 1);
    let bom = run(&state, &principal, "bom_explorer", &company).await;
    assert_eq!(bom["total"], 1);
    let project = run(&state, &principal, "project_summary", &company).await;
    assert_eq!(project["total"], 1);
    let subcontract = run(&state, &principal, "subcontract_order_summary", &company).await;
    assert_eq!(subcontract["total"], 1);
    let issues = run(&state, &principal, "issue_summary", &company).await;
    assert_eq!(issues["total"], 1);

    // HTTP route dispatches grouped reports and lists them in the catalog.
    let app = countimo_server::build_app_with_state(state.clone());
    let mut req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/reports/sales_register/run")
        .header("content-type", "application/json")
        .body(Body::from(json!({ "company": company }).to_string()))
        .unwrap();
    req.extensions_mut().insert(principal.clone());
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["report"], "sales_register");

    let mut catalog_req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/reports")
        .body(Body::empty())
        .unwrap();
    catalog_req.extensions_mut().insert(principal);
    let catalog_resp = app.oneshot(catalog_req).await.unwrap();
    assert_eq!(catalog_resp.status(), StatusCode::OK);
    let bytes = catalog_resp.into_body().collect().await.unwrap().to_bytes();
    let catalog: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(
        catalog["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == "asset_depreciation_ledger")
    );
}
