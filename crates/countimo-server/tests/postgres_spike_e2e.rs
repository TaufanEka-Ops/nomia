use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use countimo_metadata::MetadataRegistry;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> (PgPool, axum::Router) {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("connect to PostgreSQL 16 (pastikan countimo-pg16 menyala)");

    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate!");

    let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir).expect("load specs/"));
    let app = countimo_server::build_app(pool.clone(), registry);
    (pool, app)
}

fn test_tier0_principal() -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "spike-test-t0".to_owned(),
        user_id: "Administrator".to_owned(),
        username: "Administrator".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "spike-dev".to_owned(),
        session_id: "spike-sess".to_owned(),
        roles: vec!["Administrator".to_owned(), "System Manager".to_owned()],
        module_profile: None,
        allowed_companies: Vec::new(),
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    send_json_with_principal(app, method, uri, body, Some(test_tier0_principal())).await
}

async fn send_json_with_principal(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
    principal: Option<AuthPrincipal>,
) -> (StatusCode, Value) {
    let req_builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    let mut req = match body {
        Some(v) => req_builder.body(Body::from(v.to_string())).unwrap(),
        None => req_builder.body(Body::empty()).unwrap(),
    };
    if let Some(p) = principal {
        req.extensions_mut().insert(p);
    }
    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let json_val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json_val)
}

#[tokio::test]
async fn migrations_create_760_physical_tables_and_system_tables() {
    let (pool, app) = setup_app().await;

    let doc_tables: i64 = sqlx::query(
        "SELECT COUNT(*) FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_name LIKE 'doc\\_%' ESCAPE '\\'",
    )
    .fetch_one(&pool)
    .await
    .unwrap()
    .get(0);
    assert_eq!(doc_tables, 760, "harus ada tepat 760 tabel fisik doc_*");

    for sys_tbl in [
        "sys_singles",
        "sys_series",
        "meta_custom_field",
        "meta_property_setter",
        "meta_doctype_manifest",
        "sys_auth_account",
        "security_audit_log",
    ] {
        let exists: bool = sqlx::query(
            "SELECT EXISTS (SELECT 1 FROM information_schema.tables WHERE table_schema = 'public' AND table_name = $1)",
        )
        .bind(sys_tbl)
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
        assert!(exists, "tabel sistem {sys_tbl} harus ada");
    }

    let manifest_rows: i64 = sqlx::query("SELECT COUNT(*) FROM \"meta_doctype_manifest\"")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(manifest_rows, 826);

    let (st, health) =
        send_json_with_principal(&app, Method::GET, "/api/v0/health", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(health["doctypes"], 826);
    assert_eq!(health["physical_tables"], 760);

    // Unauthenticated /api/v0/docs/* backdoor must be gone (404), and /api/v1/docs/* unauth must be 401
    let (st_v0, _) =
        send_json_with_principal(&app, Method::GET, "/api/v0/docs/sales_invoice", None, None).await;
    assert_eq!(st_v0, StatusCode::NOT_FOUND);
    let (st_v1_unauth, _) =
        send_json_with_principal(&app, Method::GET, "/api/v1/docs/sales_invoice", None, None).await;
    assert_eq!(st_v1_unauth, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn roundtrip_crud_submittable_tree_single_coretax_and_reserved_keywords() {
    let (pool, app) = setup_app().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];

    // 1. Submittable + Child Tables + CoreTax Custom Fields + Exact Decimal (`sales_invoice`)
    let (st, created_si) = send_json(
        &app,
        Method::POST,
        "/api/v1/docs/sales_invoice",
        Some(json!({
            "company": format!("PT Uji {tag}"),
            "naming_series": format!("UT-{tag}-.#####"),
            "customer": format!("Pelanggan {tag}"),
            "posting_date": "2026-12-02",
            "currency": "IDR",
            "conversion_rate": "1",
            "selling_price_list": "Standar Jual",
            "plc_conversion_rate": "1",
            "debit_to": "1103 - Piutang Usaha",
            "grand_total": "1250000.50",
            "transaction_code": "04",
            "total_other_tax_base": "1145833.79",
            "items": [
                {
                    "item_code": "MEJA-JATI-01",
                    "item_name": "Meja Kayu Jati",
                    "qty": "2.000",
                    "rate": "625000.25",
                    "amount": "1250000.50"
                }
            ],
            "taxes": [
                {
                    "charge_type": "On Net Total",
                    "account_head": "2104 - PPN Keluaran",
                    "description": "PPN 11%",
                    "rate": "11"
                }
            ]
        })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "create sales_invoice: {created_si}"
    );
    let si_name = created_si["name"].as_str().unwrap().to_owned();
    assert!(si_name.starts_with(&format!("UT-{tag}-")));

    let (st, got_si) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/docs/sales_invoice/{si_name}"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let gt =
        Decimal::from_str(got_si["grand_total"].as_str().expect("grand_total string")).unwrap();
    assert_eq!(gt, Decimal::from_str("1250000.50").unwrap());
    assert_eq!(got_si["items"].as_array().unwrap().len(), 1);
    assert_eq!(got_si["taxes"].as_array().unwrap().len(), 1);
    assert_eq!(got_si["transaction_code"], "04");
    assert_eq!(
        Decimal::from_str(got_si["total_other_tax_base"].as_str().unwrap()).unwrap(),
        Decimal::from_str("1145833.79").unwrap()
    );

    // Direct PUT docstatus transition is rejected; use dedicated POST .../submit on supported Submittables
    let (st, rejected_put) = send_json(
        &app,
        Method::PUT,
        &format!("/api/v1/docs/sales_invoice/{si_name}"),
        Some(json!({ "docstatus": 1 })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::UNPROCESSABLE_ENTITY,
        "PUT docstatus transition must be blocked: {rejected_put}"
    );

    let (st, created_so) = send_json(
        &app,
        Method::POST,
        "/api/v1/docs/sales_order",
        Some(json!({
            "company": format!("PT Uji-{tag}"),
            "customer": format!("Pelanggan-{tag}"),
            "transaction_date": "2026-12-01",
            "delivery_date": "2026-12-05",
            "currency": "IDR",
            "conversion_rate": "1",
            "selling_price_list": "Standar Jual",
            "plc_conversion_rate": "1",
            "grand_total": "1250000.50"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create sales_order: {created_so}");
    let so_name = created_so["name"].as_str().unwrap().to_owned();

    let (st, submitted_so) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/docs/sales_order/{so_name}/submit"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "submit so: {submitted_so}");

    let (st, got_so) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/docs/sales_order/{so_name}"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(got_so["docstatus"], 1);

    let (st, rejected_edit) = send_json(
        &app,
        Method::PUT,
        &format!("/api/v1/docs/sales_order/{so_name}"),
        Some(json!({ "grand_total": "999999.00" })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::UNPROCESSABLE_ENTITY,
        "immutable edit: {rejected_edit}"
    );

    // 2. Tree (`account` with parent_account, and `employee` with reports_to)
    let acc_name = format!("1101-Kas-{tag}");
    let (st, created_acc) = send_json(
        &app,
        Method::POST,
        "/api/v1/docs/account",
        Some(json!({
            "name": acc_name,
            "account_name": format!("Kas Utama {tag}"),
            "company": format!("PT Uji {tag}"),
            "parent_account": format!("1000-Aset-{tag}"),
            "root_type": "Asset",
            "is_group": false,
            "lft": 10,
            "rgt": 11
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create account: {created_acc}");

    let (st, created_emp) = send_json(
        &app,
        Method::POST,
        "/api/v1/docs/employee",
        Some(json!({
            "first_name": "Budi",
            "company": format!("PT Uji {tag}"),
            "gender": "Male",
            "date_of_birth": "1995-04-12",
            "date_of_joining": "2024-01-10",
            "reports_to": ""
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create employee: {created_emp}");
    let emp_name = created_emp["name"].as_str().unwrap().to_owned();

    // 3. Single (`flow_settings` + Password redaction via `sys_singles`)
    let (st, saved_single) = send_json(
        &app,
        Method::PUT,
        "/api/v1/docs/flow_settings/Flow%20Settings",
        Some(json!({
            "search_provider": "Brave",
            "guest_messages_per_hour": 42,
            "search_api_key": "secret-token-tidak-boleh-bocor"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "put flow_settings: {saved_single}");
    let (st, got_single) = send_json(
        &app,
        Method::GET,
        "/api/v1/docs/flow_settings/Flow%20Settings",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(got_single["search_provider"], "Brave");
    assert_eq!(got_single["guest_messages_per_hour"], 42);
    assert_eq!(got_single["search_api_key"], Value::Null);

    // 4. CoreTax Submittable (`coretax_xml_exporter`)
    let (st, created_ct) = send_json(
        &app,
        Method::POST,
        "/api/v1/docs/coretax_xml_exporter",
        Some(json!({
            "start_invoice_date": "2026-12-01",
            "end_invoice_date": "2026-12-31",
            "company": format!("PT Uji {tag}")
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create coretax: {created_ct}");
    let ct_name = created_ct["name"].as_str().unwrap().to_owned();

    // 5. Reserved SQL keyword `"user"` + Dynamic Link (`user_permission`)
    let (st, created_up) = send_json(
        &app,
        Method::POST,
        "/api/v1/docs/user_permission",
        Some(json!({
            "user": format!("staf-{tag}@umkm.id"),
            "allow": "Company",
            "for_value": format!("PT Uji {tag}")
        })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "create user_permission: {created_up}"
    );
    let up_name = created_up["name"].as_str().unwrap().to_owned();

    // 6. Required validation negative check
    let (st, _) = send_json(&app, Method::POST, "/api/v1/docs/branch", Some(json!({}))).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // Cleanup test records so test stays idempotent
    sqlx::query("DELETE FROM \"doc_sales_invoice_item\" WHERE \"parent\" = $1")
        .bind(&si_name)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_sales_taxes_and_charges\" WHERE \"parent\" = $1")
        .bind(&si_name)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_sales_invoice\" WHERE \"name\" = $1")
        .bind(&si_name)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_account\" WHERE \"name\" = $1")
        .bind(&acc_name)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_employee\" WHERE \"name\" = $1")
        .bind(&emp_name)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_coretax_xml_exporter\" WHERE \"name\" = $1")
        .bind(&ct_name)
        .execute(&pool)
        .await
        .unwrap();
    let (st_del_up, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/v1/docs/user_permission/{up_name}"),
        None,
    )
    .await;
    assert_eq!(st_del_up, StatusCode::OK);
}
