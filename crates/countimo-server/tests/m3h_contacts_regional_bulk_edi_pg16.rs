//! PG16 integration: Tahap 3-H Contacts, Regional, Bulk Transaction, and EDI flows.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, Utc};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::domain_provider::server_domain_provider;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use serde_json::{Value, json};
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

fn registry() -> Arc<MetadataRegistry> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap())
}

fn principal(company: &str) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "acc-ops-extra".to_owned(),
        user_id: "ops@example.id".to_owned(),
        username: "ops-admin".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "dev-ops".to_owned(),
        session_id: "sess-ops".to_owned(),
        roles: vec!["System Manager".to_owned(), "Sales Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn send_req(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
    principal: &AuthPrincipal,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    let mut req = match body {
        Some(value) => builder.body(Body::from(value.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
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

#[tokio::test]
async fn contacts_regional_bulk_edi_core_flows_and_provider() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT-OPS-{suffix}");
    let p = principal(&company);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    // 1. Contacts upsert + search.
    let (st, contact) = send_req(
        &app,
        Method::POST,
        "/api/v1/contacts/upsert",
        Some(json!({
            "first_name": "Budi",
            "last_name": format!("Santoso-{suffix}"),
            "email_id": format!("budi-{suffix}@example.id"),
            "phone": "08123456789",
            "company_name": "PT Pelanggan",
            "designation": "Manajer",
            "email_ids": [
                {"email_id": format!("budi-{suffix}@example.id"), "is_primary": true},
                {"email_id": format!("budi2-{suffix}@example.id"), "is_primary": false}
            ],
            "phone_nos": [{"phone": "08123456789", "is_primary_phone": true}],
            "links": [{"link_doctype": "Customer", "link_name": "CUST-1", "link_title": "PT Pelanggan"}]
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "upsert contact: {contact}");
    let contact_name = contact["name"].as_str().unwrap().to_owned();
    assert!(contact["full_name"].as_str().unwrap().contains("Budi"));
    assert_eq!(contact["email_ids"], json!(2));
    assert_eq!(contact["phone_nos"], json!(1));
    assert_eq!(contact["links"], json!(1));
    let (st, search) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/contacts/search?q=budi-{suffix}"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "search: {search}");
    assert!(
        search["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["name"] == json!(contact_name))
    );
    // Update existing by name.
    let (st, updated) = send_req(
        &app,
        Method::POST,
        "/api/v1/contacts/upsert",
        Some(json!({"name": contact_name, "designation": "Direktur"})),
        &p,
    )
    .await;
    assert!(st.is_success(), "update contact: {updated}");
    let designation: Option<String> =
        sqlx::query_scalar("SELECT designation FROM doc_contact WHERE name = $1")
            .bind(&contact_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(designation.as_deref(), Some("Direktur"));

    // 2. Regional: LDC validation + import supplier invoice config + settings.
    let today = Utc::now().date_naive();
    let cert_no = format!("LDC-{suffix}");
    let (st, cert) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/lower_deduction_certificate",
        Some(json!({
            "tax_withholding_category": "PPh 23",
            "fiscal_year": "2026",
            "company": company,
            "certificate_no": cert_no,
            "supplier": "SUP-1",
            "pan_no": "123456789",
            "valid_from": (today - Duration::days(5)).to_string(),
            "valid_upto": (today + Duration::days(5)).to_string(),
            "rate": 2,
            "certificate_limit": 1000000
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "create LDC: {cert}");
    let cert_name = cert["name"].as_str().unwrap().to_owned();
    let (st, valid) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/regional/lower-deduction-certificates/{cert_name}/validate"),
        Some(json!({"amount": 500000, "date": today.to_string()})),
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "validate LDC: {valid}");
    assert_eq!(valid["valid"], json!(true));
    assert_eq!(valid["withholding_amount"], json!("10000.00"));
    let (st, invalid) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/regional/lower-deduction-certificates/{cert_name}/validate"),
        Some(json!({"amount": 2000000, "date": today.to_string()})),
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(invalid["valid"], json!(false));
    let (st, import) = send_req(
        &app,
        Method::POST,
        "/api/v1/regional/import-supplier-invoices",
        Some(json!({
            "company": company,
            "invoice_series": "ACC-PINV-.YYYY.-",
            "item_code": "ITEM-1",
            "supplier_group": "Lokal",
            "tax_account": "PPN Masukan",
            "default_buying_price_list": "Standard Buying"
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "import supplier invoice: {import}");
    assert_eq!(import["status"], json!("Queued"));
    let (st, settings) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/regional/settings/{company}"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "settings: {settings}");
    assert_eq!(
        settings["lower_deduction_certificates"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        settings["import_supplier_invoices"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // 3. Bulk update + logs.
    let goal_value = format!("Goal-Bulk-{suffix}");
    let (st, goal) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/quality_goal",
        Some(json!({"goal": goal_value, "procedure": "PROC-OLD"})),
        &p,
    )
    .await;
    assert!(st.is_success(), "goal: {goal}");
    let goal_name = goal["name"].as_str().unwrap().to_owned();
    let (st, bulk) = send_req(
        &app,
        Method::POST,
        "/api/v1/bulk-transaction/update",
        Some(json!({
            "document_type": "Quality Goal",
            "field": "procedure",
            "update_value": "PROC-NEW",
            "names": [goal_name]
        })),
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "bulk update: {bulk}");
    assert_eq!(bulk["updated"], json!(1));
    let procedure: Option<String> =
        sqlx::query_scalar("SELECT procedure FROM doc_quality_goal WHERE name = $1")
            .bind(&goal_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(procedure.as_deref(), Some("PROC-NEW"));
    let (st, rejected) = send_req(
        &app,
        Method::POST,
        "/api/v1/bulk-transaction/update",
        Some(json!({
            "document_type": "Quality Goal",
            "field": "docstatus",
            "update_value": 1,
            "names": [goal_name]
        })),
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "body: {rejected}");
    let (st, logs) = send_req(&app, Method::GET, "/api/v1/bulk-transaction/logs", None, &p).await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        logs["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["transaction_name"] == json!(goal_name)
                && row["transaction_status"] == json!("Success"))
    );

    // 4. EDI code list import + lookup + provider.
    let code_list = format!("CL-{suffix}");
    let (st, imported) = send_req(
        &app,
        Method::POST,
        "/api/v1/edi/code-lists/import",
        Some(json!({
            "name": code_list,
            "title": "Daftar Satuan EDI",
            "version": "1.0",
            "codes": [{
                "title": "Pieces",
                "common_code": "PCE",
                "description": "Satuan buah",
                "applies_to": [{"link_doctype": "UOM", "link_name": "Unit", "link_title": "Unit"}]
            }]
        })),
        &p,
    )
    .await;
    assert!(st.is_success(), "import EDI: {imported}");
    assert_eq!(imported["imported"], json!(1));
    let (st, codes) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/edi/code-lists/{code_list}/codes?q=PCE"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "codes: {codes}");
    assert_eq!(codes["total"], json!(1));
    let (st, looked_up) = send_req(
        &app,
        Method::GET,
        &format!("/api/v1/edi/common-codes/lookup?list={code_list}&code=PCE"),
        None,
        &p,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "lookup: {looked_up}");
    assert_eq!(looked_up["title"], json!("Pieces"));
    assert_eq!(looked_up["applies_to"][0]["link_name"], json!("Unit"));
    let provider = server_domain_provider(registry(), pool.clone());
    let described = provider
        .describe_domain_action(&p, "sync_edi_code_list", None)
        .await
        .unwrap();
    assert_eq!(described["method"], json!("sync_edi_code_list"));
    let provider_lookup = provider
        .call_domain_action(
            &p,
            "lookup_common_code",
            json!({"list": code_list, "code": "PCE"}),
        )
        .await
        .unwrap();
    assert_eq!(provider_lookup["common_code"], json!("PCE"));
    let row = sqlx::query("SELECT count(*) AS total FROM doc_dynamic_link WHERE parent = $1")
        .bind(looked_up["name"].as_str().unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(row.try_get::<i64, _>("total").unwrap(), 1);
}
