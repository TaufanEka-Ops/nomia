//! PG16 integration: Company Setup Blueprint, custom document numbering, rollback, and boot sync.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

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

fn principal(company: &str, tier: UserTier, roles: &[&str]) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-m4c-{tier:?}"),
        user_id: "owner@example.id".to_owned(),
        username: "owner".to_owned(),
        tier,
        device_id: "dev-m4c".to_owned(),
        session_id: "sess-m4c".to_owned(),
        roles: roles.iter().map(|role| (*role).to_owned()).collect(),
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
async fn company_blueprint_presets_put_numbering_rollback_and_boot_sync() {
    let pool = setup_pool().await;
    let suffix = Uuid::new_v4().simple().to_string();
    let company = format!("PT Blueprint {suffix}");
    let tier1 = principal(
        &company,
        UserTier::Tier1AdminOps,
        &[
            "System Manager",
            "Workspace Manager",
            "Pajak Admin",
            "Purchase Manager",
            "Purchase User",
            "Stock Manager",
            "Stock User",
            "Sales User",
            "Accounts User",
        ],
    );
    let tier3 = principal(&company, UserTier::Tier3Staff, &["Sales User"]);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    // 1. Five quick presets with the Percetakan & Kemasan blueprint details.
    let (st, presets) = send_req(
        &app,
        Method::GET,
        "/api/v1/setup/blueprint/presets",
        None,
        &tier1,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "presets: {presets}");
    let items = presets["items"].as_array().expect("preset items");
    assert_eq!(items.len(), 5);
    for expected in [
        "percetakan_kemasan",
        "dagang_distribusi",
        "manufaktur",
        "jasa",
        "kustom",
    ] {
        assert!(
            items
                .iter()
                .any(|item| item["preset_id"] == json!(expected)),
            "missing preset {expected}"
        );
    }
    let percetakan = items
        .iter()
        .find(|item| item["preset_id"] == json!("percetakan_kemasan"))
        .unwrap();
    assert_eq!(
        percetakan["numbering_rules_json"]["purchase_order"]["pattern"],
        json!("PO/{YYYY}/{MM}/{####}")
    );
    assert_eq!(
        percetakan["form_config_json"]["delivery_note"]["hide_prices"],
        json!(true)
    );
    assert_eq!(
        percetakan["form_config_json"]["purchase_receipt"]["require_supplier_delivery_note"],
        json!(true)
    );
    assert_eq!(
        percetakan["workflow_rules_json"]["production_stages"]
            .as_array()
            .unwrap()
            .len(),
        4
    );

    // 2. Preview numbering endpoint supports friendly and legacy patterns.
    let (st, preview) = send_req(
        &app,
        Method::POST,
        "/api/v1/setup/blueprint/preview-numbering",
        Some(json!({"pattern": "PO/CV/{YYYY}/{ROMAN_MM}/{####}", "sample_counter": 1})),
        &tier1,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "preview: {preview}");
    let preview_text = preview["preview"].as_str().unwrap();
    assert!(
        preview_text.starts_with("PO/CV/"),
        "preview: {preview_text}"
    );
    assert!(preview_text.ends_with("/0001"), "preview: {preview_text}");

    // 3. Tier 3 cannot save blueprint (403).
    let payload = json!({
        "company": company,
        "preset_id": "percetakan_kemasan",
        "company_profile_json": {"company_name": company, "npwp": "0123456789012345", "ppn_enabled": true},
        "enabled_areas_json": ["penjualan", "pembelian", "persediaan", "setelan"],
        "enabled_dashboard_tabs_json": ["penjualan", "pembelian", "persediaan"],
        "numbering_rules_json": {
            "purchase_order": {"pattern": "PO/{YYYY}/{ROMAN_MM}/{####}", "allow_manual": false},
            "delivery_note": {"pattern": "SJ/{YYYY}/{####}", "allow_manual": true}
        },
        "form_config_json": {
            "delivery_note": {"hide_prices": true, "required_fields": ["company", "customer", "posting_date", "items"]},
            "purchase_receipt": {"require_supplier_delivery_note": true, "required_fields": ["company", "supplier", "posting_date", "items"]}
        },
        "workflow_rules_json": {
            "sales_flow": ["Pesanan Penjualan", "Surat Jalan", "Faktur Penjualan"],
            "purchase_flow": ["Pesanan Pembelian", "Penerimaan Barang", "Faktur Pembelian"],
            "default_payment_terms_days": 30,
            "approval_threshold_amount": "50000000",
            "require_delivery_note_before_invoice": true,
            "production_stages": [
                {"name": format!("Pracetak-{suffix}"), "sub_processes": ["Desain", "Plat"]},
                {"name": format!("Cetak-{suffix}"), "sub_processes": ["SM 74"]},
                {"name": format!("Packing-{suffix}"), "sub_processes": []}
            ]
        },
        "setup_completed": true,
        "apply_production_stages": true
    });
    let (st, forbidden) = send_req(
        &app,
        Method::PUT,
        "/api/v1/setup/blueprint",
        Some(payload.clone()),
        &tier3,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN, "tier3 put: {forbidden}");

    // Cross-company Tier 1 access is also rejected (403).
    let other_tier1 = principal(
        "PT Lain Tanpa Izin",
        UserTier::Tier1AdminOps,
        &["System Manager"],
    );
    let (st, cross_forbidden) = send_req(
        &app,
        Method::PUT,
        "/api/v1/setup/blueprint",
        Some(payload.clone()),
        &other_tier1,
    )
    .await;
    assert_eq!(
        st,
        StatusCode::FORBIDDEN,
        "cross-company tier1 put: {cross_forbidden}"
    );

    // 4. Tier 1 save succeeds, auto-keeps beranda/setelan + ringkasan, updates version.
    let (st, saved) = send_req(
        &app,
        Method::PUT,
        "/api/v1/setup/blueprint",
        Some(payload.clone()),
        &tier1,
    )
    .await;
    assert!(st.is_success(), "tier1 put: {saved}");
    let item = &saved["item"];
    assert_eq!(item["company"], json!(company));
    assert_eq!(item["version"], json!(1));
    let areas = item["enabled_areas_json"].as_array().unwrap();
    assert!(areas.contains(&json!("beranda")));
    assert!(areas.contains(&json!("setelan")));
    let tabs = item["enabled_dashboard_tabs_json"].as_array().unwrap();
    assert!(tabs.contains(&json!("ringkasan")));

    // Production stages synced into sys_production_stage.
    let stage_names = vec![
        format!("Pracetak-{suffix}"),
        format!("Cetak-{suffix}"),
        format!("Packing-{suffix}"),
    ];
    let synced: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM sys_production_stage WHERE name = ANY($1)")
            .bind(&stage_names)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(synced, 3);

    // 5. Invalid pattern is rejected.
    let mut bad_payload = payload.clone();
    bad_payload["numbering_rules_json"]["purchase_order"]["pattern"] = json!("PO/{BOGUS}/{####}");
    let (st, bad) = send_req(
        &app,
        Method::PUT,
        "/api/v1/setup/blueprint",
        Some(bad_payload),
        &tier1,
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "bad pattern: {bad}");

    // 6. Remove core required field is rejected.
    let mut bad_core = payload.clone();
    bad_core["form_config_json"]["delivery_note"]["required_fields"] = json!(["customer"]);
    let (st, bad) = send_req(
        &app,
        Method::PUT,
        "/api/v1/setup/blueprint",
        Some(bad_core),
        &tier1,
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "bad core: {bad}");

    // 7. Actual numbering: purchase_order auto pattern and delivery_note manual override.
    let (st, created_po) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/purchase_order",
        Some(json!({
            "company": company,
            "supplier": "Pemasok Umum",
            "transaction_date": "2026-12-25",
            "currency": "IDR",
            "conversion_rate": 1,
            "items": [{"item_code": "ITEM-1", "qty": 2, "rate": 1000, "uom": "Pcs", "warehouse": "Gudang Utama"}]
        })),
        &tier1,
    )
    .await;
    assert!(st.is_success(), "create PO: {created_po}");
    let po_name = created_po["name"].as_str().unwrap();
    assert!(
        po_name.starts_with("PO/") && po_name.ends_with("/0001"),
        "PO number must match blueprint pattern: {po_name}"
    );
    assert!(
        po_name.contains(&format!("/{}/", chrono::Utc::now().format("%Y"))),
        "PO number must include year: {po_name}"
    );

    let (st, created_dn) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/delivery_note",
        Some(json!({
            "company": company,
            "customer": "Pelanggan Umum",
            "posting_date": "2026-12-25",
            "currency": "IDR",
            "conversion_rate": 1,
            "selling_price_list": "Harga Jual Standar",
            "plc_conversion_rate": 1,
            "name": "SJ-KHUSUS-001",
            "items": [{"item_code": "ITEM-1", "qty": 2, "rate": 1000, "uom": "Pcs", "warehouse": "Gudang Utama"}]
        })),
        &tier1,
    )
    .await;
    assert!(st.is_success(), "create manual DN: {created_dn}");
    assert_eq!(created_dn["name"], json!("SJ-KHUSUS-001"));

    // Duplicate manual number returns friendly 409 Conflict instead of raw DB error.
    let (st, dup_dn) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/delivery_note",
        Some(json!({
            "company": company,
            "customer": "Pelanggan Umum",
            "posting_date": "2026-12-25",
            "currency": "IDR",
            "conversion_rate": 1,
            "selling_price_list": "Harga Jual Standar",
            "plc_conversion_rate": 1,
            "name": "SJ-KHUSUS-001",
            "items": [{"item_code": "ITEM-1", "qty": 2, "rate": 1000, "uom": "Pcs", "warehouse": "Gudang Utama"}]
        })),
        &tier1,
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT, "duplicate manual DN: {dup_dn}");

    // 8. Second save creates snapshot; rollback restores previous version.
    let mut second_payload = payload.clone();
    second_payload["numbering_rules_json"]["delivery_note"]["pattern"] =
        json!("SJ2/{YYYY}/{MM}/{####}");
    let (st, second_saved) = send_req(
        &app,
        Method::PUT,
        "/api/v1/setup/blueprint",
        Some(second_payload),
        &tier1,
    )
    .await;
    assert!(st.is_success(), "second put: {second_saved}");
    assert_eq!(second_saved["item"]["version"], json!(2));

    let (st, snapshots) = send_req(
        &app,
        Method::GET,
        &format!(
            "/api/v1/setup/blueprint/snapshots?company={}",
            urlencoding(&company)
        ),
        None,
        &tier1,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "snapshots: {snapshots}");
    let snapshot_items = snapshots["items"].as_array().unwrap();
    assert!(!snapshot_items.is_empty());
    let snapshot_id = snapshot_items[0]["id"].as_str().unwrap().to_owned();

    let (st, rolled) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/setup/blueprint/rollback/{snapshot_id}"),
        None,
        &tier1,
    )
    .await;
    assert!(st.is_success(), "rollback: {rolled}");
    assert_eq!(
        rolled["item"]["numbering_rules_json"]["delivery_note"]["pattern"],
        json!("SJ/{YYYY}/{####}")
    );
    assert_eq!(rolled["item"]["version"], json!(3));

    // 9. Boot payload includes active company_blueprint.
    let (st, boot) = send_req(&app, Method::GET, "/api/v1/boot", None, &tier1).await;
    assert_eq!(st, StatusCode::OK, "boot: {boot}");
    assert_eq!(boot["company_blueprint"]["company"], json!(company));
    assert_eq!(
        boot["company_blueprint"]["numbering_rules_json"]["delivery_note"]["pattern"],
        json!("SJ/{YYYY}/{####}")
    );

    // Cleanup created documents, test blueprint/snapshots/stages unique to this run.
    for (table, parent) in [
        ("doc_purchase_order_item", po_name),
        ("doc_pricing_rule_detail", po_name),
        ("doc_purchase_taxes_and_charges", po_name),
        ("doc_item_wise_tax_detail", po_name),
        ("doc_payment_schedule", po_name),
        ("doc_purchase_order_item_supplied", po_name),
        ("doc_delivery_note_item", "SJ-KHUSUS-001"),
        ("doc_sales_taxes_and_charges", "SJ-KHUSUS-001"),
        ("doc_packed_item", "SJ-KHUSUS-001"),
        ("doc_sales_team", "SJ-KHUSUS-001"),
    ] {
        let sql = format!("DELETE FROM \"{table}\" WHERE \"parent\" = $1");
        let _ = sqlx::query(&sql).bind(parent).execute(&pool).await;
    }
    let _ = sqlx::query("DELETE FROM doc_purchase_order WHERE name = $1")
        .bind(po_name)
        .execute(&pool)
        .await;
    let _ = sqlx::query("DELETE FROM doc_delivery_note WHERE name = $1")
        .bind("SJ-KHUSUS-001")
        .execute(&pool)
        .await;
    sqlx::query("DELETE FROM sys_company_blueprint_snapshot WHERE company = $1")
        .bind(&company)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM sys_company_blueprint WHERE company = $1")
        .bind(&company)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM sys_production_stage WHERE name = ANY($1)")
        .bind(&stage_names)
        .execute(&pool)
        .await
        .ok();
}

fn urlencoding(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
