//! PG16 integration: Tahap 3-C CRM/Projects/Support operational flows.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, Utc};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::domain_provider::server_domain_provider;
use countimo_server::mappers_routes::{MapperRequest, map_document};
use countimo_server::reports_routes::{RunReportRequest, project_cost_summary};
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tower::ServiceExt;

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("connect PostgreSQL 16");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
}

fn unique_suffix() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
        .to_string();
    nanos[nanos.len().saturating_sub(10)..].to_owned()
}

fn registry() -> Arc<MetadataRegistry> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap())
}

fn principal(company: &str, suffix: &str) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-op-{suffix}"),
        user_id: format!("op-{suffix}@example.id"),
        username: "operational-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-op-{suffix}"),
        session_id: format!("sess-op-{suffix}"),
        roles: vec![
            "System Manager".to_owned(),
            "Sales Manager".to_owned(),
            "Projects Manager".to_owned(),
            "Support Team".to_owned(),
            "Maintenance Manager".to_owned(),
            "Accounts Manager".to_owned(),
        ],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn send_req(
    app: &axum::Router,
    method: Method,
    uri: &str,
    principal: &AuthPrincipal,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::empty())
        .unwrap();
    req.extensions_mut().insert(principal.clone());
    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, body)
}

async fn submit(app: &axum::Router, slug: &str, name: &str, p: &AuthPrincipal) -> StatusCode {
    send_req(
        app,
        Method::POST,
        &format!("/api/v1/docs/{slug}/{name}/submit"),
        p,
    )
    .await
    .0
}

async fn cancel(app: &axum::Router, slug: &str, name: &str, p: &AuthPrincipal) -> StatusCode {
    send_req(
        app,
        Method::POST,
        &format!("/api/v1/docs/{slug}/{name}/cancel"),
        p,
    )
    .await
    .0
}

#[tokio::test]
async fn crm_and_support_mappers_and_lifecycles_work() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT OP CRM {suffix}");
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state.clone());

    // Catalog exposes new mapper actions.
    let provider = server_domain_provider(registry(), pool.clone());
    for action in [
        "make_opportunity_from_lead",
        "make_quotation_from_opportunity",
        "make_supplier_quotation_from_opportunity",
        "make_maintenance_visit_from_issue",
    ] {
        let described = provider
            .describe_domain_action(&p, action, None)
            .await
            .unwrap();
        assert_eq!(described["method"], action);
    }

    // Lead -> Opportunity.
    let lead_name = format!("LEAD-{suffix}");
    sqlx::query(
        "INSERT INTO doc_lead \
            (name, naming_series, lead_name, company_name, status, email_id, mobile_no, \
             industry, territory, company, docstatus) \
         VALUES ($1, 'CRM-LEAD-.YYYY.-', $2, 'PT Pelanggan', 'Open', 'lead@example.id', \
                 '08123', 'Retail', 'Jawa', $3, 0)",
    )
    .bind(&lead_name)
    .bind(format!("Budi {suffix}"))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    let mapped_opp = map_document(
        &state,
        &p,
        "make_opportunity_from_lead",
        &MapperRequest {
            company: company.clone(),
            source_name: lead_name.clone(),
        },
    )
    .await
    .unwrap();
    let opp_name = mapped_opp["target_name"].as_str().unwrap().to_owned();
    let opp = sqlx::query(
        "SELECT party_name, opportunity_from, status, transaction_date, customer_name, \
                contact_email, company FROM doc_opportunity WHERE name = $1",
    )
    .bind(&opp_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        opp.try_get::<Option<String>, _>("party_name")
            .unwrap()
            .as_deref(),
        Some(format!("Budi {suffix}").as_str())
    );
    assert_eq!(
        opp.try_get::<Option<String>, _>("opportunity_from")
            .unwrap()
            .as_deref(),
        Some("Lead")
    );
    assert_eq!(
        opp.try_get::<Option<String>, _>("status")
            .unwrap()
            .as_deref(),
        Some("Open")
    );
    assert!(
        opp.try_get::<Option<chrono::NaiveDate>, _>("transaction_date")
            .unwrap()
            .is_some()
    );
    assert_eq!(
        opp.try_get::<Option<String>, _>("customer_name")
            .unwrap()
            .as_deref(),
        Some("PT Pelanggan")
    );

    // Add an opportunity item, then map Opportunity -> Quotation.
    sqlx::query(
        "INSERT INTO doc_opportunity_item \
            (name, parent, parenttype, parentfield, idx, item_code, item_name, qty, rate, \
             amount, uom) \
         VALUES ($1, $2, 'Opportunity', 'items', 1, 'ITEM-OPP', 'Barang Peluang', 2, 50, 100, 'Unit')",
    )
    .bind(format!("{opp_name}-IT1"))
    .bind(&opp_name)
    .execute(&pool)
    .await
    .unwrap();
    let mapped_qtn = map_document(
        &state,
        &p,
        "make_quotation_from_opportunity",
        &MapperRequest {
            company: company.clone(),
            source_name: opp_name.clone(),
        },
    )
    .await
    .unwrap();
    let qtn_name = mapped_qtn["target_name"].as_str().unwrap().to_owned();
    let qtn = sqlx::query(
        "SELECT party_name, quotation_to, opportunity, currency, conversion_rate, status, \
                grand_total FROM doc_quotation WHERE name = $1",
    )
    .bind(&qtn_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        qtn.try_get::<Option<String>, _>("party_name")
            .unwrap()
            .as_deref(),
        Some(format!("Budi {suffix}").as_str())
    );
    assert_eq!(
        qtn.try_get::<Option<String>, _>("quotation_to")
            .unwrap()
            .as_deref(),
        Some("Customer")
    );
    assert_eq!(
        qtn.try_get::<Option<String>, _>("opportunity")
            .unwrap()
            .as_deref(),
        Some(opp_name.as_str())
    );
    assert_eq!(
        qtn.try_get::<Option<Decimal>, _>("grand_total").unwrap(),
        Some(Decimal::from(100))
    );
    let qtn_items: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_quotation_item WHERE parent = $1")
            .bind(&qtn_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(qtn_items, 1);
    assert_eq!(
        submit(&app, "quotation", &qtn_name, &p).await,
        StatusCode::OK
    );
    assert_eq!(
        cancel(&app, "quotation", &qtn_name, &p).await,
        StatusCode::OK
    );

    // Map Opportunity -> Supplier Quotation.
    let mapped_sq = map_document(
        &state,
        &p,
        "make_supplier_quotation_from_opportunity",
        &MapperRequest {
            company: company.clone(),
            source_name: opp_name.clone(),
        },
    )
    .await
    .unwrap();
    let sq_name = mapped_sq["target_name"].as_str().unwrap().to_owned();
    let sq = sqlx::query(
        "SELECT supplier, supplier_name, opportunity, status, currency, grand_total \
         FROM doc_supplier_quotation WHERE name = $1",
    )
    .bind(&sq_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        sq.try_get::<Option<String>, _>("supplier")
            .unwrap()
            .as_deref(),
        Some(format!("Budi {suffix}").as_str())
    );
    assert_eq!(
        sq.try_get::<Option<String>, _>("opportunity")
            .unwrap()
            .as_deref(),
        Some(opp_name.as_str())
    );
    assert_eq!(
        sq.try_get::<Option<String>, _>("status")
            .unwrap()
            .as_deref(),
        Some("Draft")
    );

    // Issue -> Maintenance Visit and lifecycle.
    let issue_name = format!("ISS-{suffix}");
    let today = Utc::now().date_naive();
    sqlx::query(
        "INSERT INTO doc_issue \
            (name, subject, customer, customer_name, status, opening_date, contact, raised_by, \
             company, docstatus) \
         VALUES ($1, 'Mesin bocor', 'CUST-1', 'PT Pelanggan', 'Open', $2, 'Andi', \
                 'andi@example.id', $3, 0)",
    )
    .bind(&issue_name)
    .bind(today - Duration::days(1))
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    let mapped_mv = map_document(
        &state,
        &p,
        "make_maintenance_visit_from_issue",
        &MapperRequest {
            company: company.clone(),
            source_name: issue_name.clone(),
        },
    )
    .await
    .unwrap();
    let mv_name = mapped_mv["target_name"].as_str().unwrap().to_owned();
    let mv = sqlx::query(
        "SELECT customer, customer_name, completion_status, maintenance_type, status, \
                mntc_date, contact_person, customer_feedback \
         FROM doc_maintenance_visit WHERE name = $1",
    )
    .bind(&mv_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        mv.try_get::<Option<String>, _>("customer")
            .unwrap()
            .as_deref(),
        Some("CUST-1")
    );
    assert_eq!(
        mv.try_get::<Option<String>, _>("completion_status")
            .unwrap()
            .as_deref(),
        Some("Partially Completed")
    );
    assert_eq!(
        mv.try_get::<Option<chrono::NaiveDate>, _>("mntc_date")
            .unwrap(),
        Some(today - Duration::days(1))
    );
    assert_eq!(
        submit(&app, "maintenance_visit", &mv_name, &p).await,
        StatusCode::OK
    );
    let (docstatus, status): (i16, Option<String>) =
        sqlx::query_as("SELECT docstatus, status FROM doc_maintenance_visit WHERE name = $1")
            .bind(&mv_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 1);
    assert_eq!(status.as_deref(), Some("Submitted"));
    assert_eq!(
        cancel(&app, "maintenance_visit", &mv_name, &p).await,
        StatusCode::OK
    );
    let (docstatus, status): (i16, Option<String>) =
        sqlx::query_as("SELECT docstatus, status FROM doc_maintenance_visit WHERE name = $1")
            .bind(&mv_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 2);
    assert_eq!(status.as_deref(), Some("Cancelled"));

    // Maintenance Schedule lifecycle.
    let ms_name = format!("MS-{suffix}");
    sqlx::query(
        "INSERT INTO doc_maintenance_schedule \
            (name, naming_series, company, transaction_date, status, docstatus) \
         VALUES ($1, 'MAT-MSH-.YYYY.-', $2, $3, 'Draft', 0)",
    )
    .bind(&ms_name)
    .bind(&company)
    .bind(today)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(
        submit(&app, "maintenance_schedule", &ms_name, &p).await,
        StatusCode::OK
    );
    let (docstatus, status): (i16, Option<String>) =
        sqlx::query_as("SELECT docstatus, status FROM doc_maintenance_schedule WHERE name = $1")
            .bind(&ms_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 1);
    assert_eq!(status.as_deref(), Some("Submitted"));
    assert_eq!(
        cancel(&app, "maintenance_schedule", &ms_name, &p).await,
        StatusCode::OK
    );
    let (docstatus, status): (i16, Option<String>) =
        sqlx::query_as("SELECT docstatus, status FROM doc_maintenance_schedule WHERE name = $1")
            .bind(&ms_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 2);
    assert_eq!(status.as_deref(), Some("Cancelled"));
}

#[tokio::test]
async fn timesheet_computes_labor_cost_and_rolls_up_project_task_summary() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT OP TS {suffix}");
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state.clone());

    let today = Utc::now().date_naive();
    let project = format!("PROJ-{suffix}");
    let task1 = format!("TASK1-{suffix}");
    let task2 = format!("TASK2-{suffix}");
    sqlx::query(
        "INSERT INTO doc_project \
            (name, naming_series, project_name, company, status, docstatus) \
         VALUES ($1, 'PROJ-.####', $1, $2, 'Open', 0)",
    )
    .bind(&project)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    for (task, subject) in [(&task1, "Desain"), (&task2, "Rapat")] {
        sqlx::query(
            "INSERT INTO doc_task (name, subject, project, company, status, docstatus) \
             VALUES ($1, $2, $3, $4, 'Open', 0)",
        )
        .bind(task)
        .bind(subject)
        .bind(&project)
        .bind(&company)
        .execute(&pool)
        .await
        .unwrap();
    }

    let ts_name = format!("TS-{suffix}");
    sqlx::query(
        "INSERT INTO doc_timesheet \
            (name, naming_series, company, parent_project, exchange_rate, start_date, \
             end_date, status, docstatus) \
         VALUES ($1, 'TS-.YYYY.-', $2, $3, 2, $4, $4, 'Draft', 0)",
    )
    .bind(&ts_name)
    .bind(&company)
    .bind(&project)
    .bind(today)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_timesheet_detail \
            (name, parent, parenttype, parentfield, idx, hours, is_billable, costing_rate, \
             billing_rate, project, task) \
         VALUES ($1, $2, 'Timesheet', 'time_logs', 1, 3, TRUE, 100, 200, $3, $4)",
    )
    .bind(format!("{ts_name}-1"))
    .bind(&ts_name)
    .bind(&project)
    .bind(&task1)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_timesheet_detail \
            (name, parent, parenttype, parentfield, idx, hours, is_billable, costing_rate, \
             billing_rate, project, task) \
         VALUES ($1, $2, 'Timesheet', 'time_logs', 2, 2, FALSE, 100, 150, $3, $4)",
    )
    .bind(format!("{ts_name}-2"))
    .bind(&ts_name)
    .bind(&project)
    .bind(&task2)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "timesheet", &ts_name, &p).await,
        StatusCode::OK
    );
    let (
        docstatus,
        status,
        total_hours,
        billable_hours,
        costing,
        billing,
        base_costing,
        base_billing,
    ): (
        i16,
        Option<String>,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
        Decimal,
    ) = sqlx::query_as(
        "SELECT docstatus, status, total_hours, total_billable_hours, \
                    total_costing_amount, total_billable_amount, base_total_costing_amount, \
                    base_total_billable_amount \
             FROM doc_timesheet WHERE name = $1",
    )
    .bind(&ts_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(docstatus, 1);
    assert_eq!(status.as_deref(), Some("Submitted"));
    assert_eq!(total_hours, Decimal::from(5));
    assert_eq!(billable_hours, Decimal::from(3));
    assert_eq!(costing, Decimal::from(500));
    assert_eq!(billing, Decimal::from(600));
    assert_eq!(base_costing, Decimal::from(1000));
    assert_eq!(base_billing, Decimal::from(1200));

    let (proj_time, proj_costing, proj_billing): (Decimal, Decimal, Decimal) = sqlx::query_as(
        "SELECT actual_time, total_costing_amount, total_billable_amount \
         FROM doc_project WHERE name = $1",
    )
    .bind(&project)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(proj_time, Decimal::from(5));
    assert_eq!(proj_costing, Decimal::from(500));
    assert_eq!(proj_billing, Decimal::from(600));
    let (task_time, task_costing, task_billing): (Decimal, Decimal, Decimal) = sqlx::query_as(
        "SELECT actual_time, total_costing_amount, total_billing_amount \
         FROM doc_task WHERE name = $1",
    )
    .bind(&task1)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(task_time, Decimal::from(3));
    assert_eq!(task_costing, Decimal::from(300));
    assert_eq!(task_billing, Decimal::from(600));

    let report = project_cost_summary(
        &state,
        &p,
        &RunReportRequest {
            company: company.clone(),
            from_date: Some(today),
            to_date: Some(today),
        },
    )
    .await
    .unwrap();
    let report_decimal =
        |value: &Value| -> Decimal { value.as_str().unwrap().parse::<Decimal>().unwrap() };
    assert_eq!(report_decimal(&report["total_hours"]), Decimal::from(5));
    assert_eq!(
        report_decimal(&report["total_costing_amount"]),
        Decimal::from(500)
    );
    assert_eq!(
        report_decimal(&report["total_billing_amount"]),
        Decimal::from(600)
    );
    let items = report["items"].as_array().unwrap();
    let t1_row = items
        .iter()
        .find(|row| row["task"] == serde_json::json!(task1))
        .expect("baris task 1 harus ada pada ringkasan");
    assert_eq!(report_decimal(&t1_row["hours"]), Decimal::from(3));
    assert_eq!(
        report_decimal(&t1_row["costing_amount"]),
        Decimal::from(300)
    );
    assert_eq!(
        report_decimal(&t1_row["billing_amount"]),
        Decimal::from(600)
    );

    assert_eq!(
        cancel(&app, "timesheet", &ts_name, &p).await,
        StatusCode::OK
    );
    let (docstatus, status): (i16, Option<String>) =
        sqlx::query_as("SELECT docstatus, status FROM doc_timesheet WHERE name = $1")
            .bind(&ts_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 2);
    assert_eq!(status.as_deref(), Some("Cancelled"));
    let (proj_time, proj_costing, proj_billing): (Decimal, Decimal, Decimal) = sqlx::query_as(
        "SELECT actual_time, total_costing_amount, total_billable_amount \
         FROM doc_project WHERE name = $1",
    )
    .bind(&project)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(proj_time, Decimal::ZERO);
    assert_eq!(proj_costing, Decimal::ZERO);
    assert_eq!(proj_billing, Decimal::ZERO);
    let task_time: Decimal = sqlx::query_scalar("SELECT actual_time FROM doc_task WHERE name = $1")
        .bind(&task1)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(task_time, Decimal::ZERO);
}
