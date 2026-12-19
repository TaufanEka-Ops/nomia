//! PG16 integration: Tahap 3-B subcontracting order/transfer/receipt lifecycle and mappers.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, Utc};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::lifecycle::DocumentLifecycleEngine;
use countimo_server::mappers_routes::{MapperRequest, map_document};
use countimo_stock::{PurchaseReceiptVoucher, StockMovementLine, StockVoucherInput};
use countimo_types::{AiAccountPolicy, AuthPrincipal, Money, UserTier};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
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
        auth_account_id: format!("acc-sub-{suffix}"),
        user_id: format!("sub-{suffix}@example.id"),
        username: "sub-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-sub-{suffix}"),
        session_id: format!("sess-sub-{suffix}"),
        roles: vec![
            "System Manager".to_owned(),
            "Purchase Manager".to_owned(),
            "Stock Manager".to_owned(),
        ],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

struct Accounts {
    wip: String,
}

async fn seed_company(pool: &PgPool, company: &str, suffix: &str) -> Accounts {
    let inventory = format!("Persediaan {suffix}");
    let wip = format!("Barang Dalam Proses {suffix}");
    let cogs = format!("HPP {suffix}");
    let srnb = format!("SRNB {suffix}");
    let adjustment = format!("Penyesuaian {suffix}");
    let expense = format!("Beban Jasa Maklon {suffix}");
    let wip2 = format!("WIP Maklon {suffix}");
    sqlx::query(
        "INSERT INTO doc_company \
            (name, company_name, default_currency, valuation_method, \
             enable_perpetual_inventory, default_inventory_account, \
             stock_adjustment_account, stock_received_but_not_billed, default_expense_account) \
         VALUES ($1, $1, 'IDR', 'FIFO', TRUE, $2, $3, $4, $5)",
    )
    .bind(company)
    .bind(&inventory)
    .bind(&adjustment)
    .bind(&srnb)
    .bind(&expense)
    .execute(pool)
    .await
    .unwrap();
    let rows = [
        (&inventory, "Asset", "Stock"),
        (&wip, "Asset", "Stock"),
        (&wip2, "Asset", "Stock"),
        (&cogs, "Expense", "Cost of Goods Sold"),
        (&srnb, "Liability", "Stock Received But Not Billed"),
        (&adjustment, "Expense", "Stock Adjustment"),
        (&expense, "Expense", "Expense Account"),
    ];
    for (name, root, kind) in rows {
        sqlx::query(
            "INSERT INTO doc_account \
                (name, company, account_name, root_type, account_type, account_currency, \
                 is_group, disabled, lft, rgt) \
             VALUES ($1, $2, $1, $3, $4, 'IDR', FALSE, FALSE, 0, 0)",
        )
        .bind(name)
        .bind(company)
        .bind(root)
        .bind(kind)
        .execute(pool)
        .await
        .unwrap();
    }
    Accounts { wip }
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
async fn subcontracting_order_transfers_material_and_receipt_values_finished_goods() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT SUB {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state.clone());

    let today = Utc::now().date_naive();
    let raw_item = format!("RAW-SUB-{suffix}");
    let fg_item = format!("FG-SUB-{suffix}");
    let raw_wh = format!("WH-RAW-SUB-{suffix}");
    let vendor_wh = format!("WH-VENDOR-SUB-{suffix}");
    let fg_wh = format!("WH-FG-SUB-{suffix}");
    let bom_no = format!("BOM-SUB-{suffix}");
    let supplier = format!("SUP-MAKLON-{suffix}");

    // Seed raw material stock 20 @ 100.
    let engine = DocumentLifecycleEngine::new(pool.clone());
    let mut line = StockMovementLine::new(&raw_item, Decimal::from(20));
    line.target_warehouse = Some(raw_wh.clone());
    line.incoming_rate = Money::new(Decimal::from(100));
    engine
        .submit_stock(
            &p,
            &company,
            &StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                voucher_no: format!("PR-SUB-{suffix}"),
                posting_date: today - Duration::days(5),
                lines: vec![line],
            }),
        )
        .await
        .unwrap();

    // BOM: 2 RAW per 1 FG.
    sqlx::query(
        "INSERT INTO doc_bom (name, company, item, quantity, is_active, docstatus) \
         VALUES ($1, $2, $3, 1, TRUE, 1)",
    )
    .bind(&bom_no)
    .bind(&company)
    .bind(&fg_item)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bom_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, \
             source_warehouse, include_item_in_manufacturing) \
         VALUES ($1, $2, 'BOM', 'items', 1, $3, 2, 100, $4, TRUE)",
    )
    .bind(format!("{bom_no}-ITEM-1"))
    .bind(&bom_no)
    .bind(&raw_item)
    .bind(&raw_wh)
    .execute(&pool)
    .await
    .unwrap();

    // Submitted Purchase Order for maklon (FG 3 @ service fee 50).
    let po_name = format!("PO-SUB-{suffix}");
    sqlx::query(
        "INSERT INTO doc_purchase_order \
            (name, company, supplier, supplier_name, transaction_date, schedule_date, \
             supplier_warehouse, set_warehouse, docstatus) \
         VALUES ($1, $2, $3, $3, $4, $4, $5, $6, 1)",
    )
    .bind(&po_name)
    .bind(&company)
    .bind(&supplier)
    .bind(today - Duration::days(3))
    .bind(&vendor_wh)
    .bind(&fg_wh)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_order_item \
            (name, parent, parenttype, parentfield, idx, item_code, item_name, bom, qty, \
             rate, amount, warehouse, stock_uom, conversion_factor, schedule_date) \
         VALUES ($1, $2, 'Purchase Order', 'items', 1, $3, $3, $4, 3, 50, 150, $5, 'Unit', 1, $6)",
    )
    .bind(format!("{po_name}-1"))
    .bind(&po_name)
    .bind(&fg_item)
    .bind(&bom_no)
    .bind(&fg_wh)
    .bind(today - Duration::days(1))
    .execute(&pool)
    .await
    .unwrap();

    // Mapper PO -> Subcontracting Order.
    let mapped_order = map_document(
        &state,
        &p,
        "make_subcontracting_order_from_purchase_order",
        &MapperRequest {
            company: company.clone(),
            source_name: po_name.clone(),
        },
    )
    .await
    .unwrap();
    let so_name = mapped_order["target_name"].as_str().unwrap().to_owned();
    let (item_count, supplied_count): (i64, i64) = sqlx::query_as(
        "SELECT \
            (SELECT COUNT(*) FROM doc_subcontracting_order_item WHERE parent = $1), \
            (SELECT COUNT(*) FROM doc_subcontracting_order_supplied_item WHERE parent = $1)",
    )
    .bind(&so_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(item_count, 1);
    assert_eq!(supplied_count, 1);
    let service_per_unit: Decimal = sqlx::query_scalar(
        "SELECT service_cost_per_qty FROM doc_subcontracting_order_item WHERE parent = $1",
    )
    .bind(&so_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(service_per_unit, Decimal::from(50));

    // Submit Subcontracting Order: raw materials move to vendor warehouse.
    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/subcontracting_order/{so_name}/submit"),
        &p,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let (raw_source_qty, vendor_qty): (Decimal, Decimal) = sqlx::query_as(
        "SELECT \
            (SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3), \
            (SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $4)",
    )
    .bind(&company)
    .bind(&raw_item)
    .bind(&raw_wh)
    .bind(&vendor_wh)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(raw_source_qty, Decimal::from(14));
    assert_eq!(vendor_qty, Decimal::from(6));

    // Mapper Subcontracting Order -> Subcontracting Receipt.
    let mapped_receipt = map_document(
        &state,
        &p,
        "make_subcontracting_receipt_from_subcontracting_order",
        &MapperRequest {
            company: company.clone(),
            source_name: so_name.clone(),
        },
    )
    .await
    .unwrap();
    let scr_name = mapped_receipt["target_name"].as_str().unwrap().to_owned();
    let (receipt_qty, supplied_consumed): (Decimal, Decimal) = sqlx::query_as(
        "SELECT \
            (SELECT received_qty FROM doc_subcontracting_receipt_item WHERE parent = $1 LIMIT 1), \
            (SELECT consumed_qty FROM doc_subcontracting_receipt_supplied_item WHERE parent = $1 LIMIT 1)",
    )
    .bind(&scr_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(receipt_qty, Decimal::from(3));
    assert_eq!(supplied_consumed, Decimal::from(6));

    // Submit receipt: raw consumed at vendor wh, FG received at 600+150=750 (unit 250).
    assert_eq!(
        submit(&app, "subcontracting_receipt", &scr_name, &p).await,
        StatusCode::OK
    );
    let vendor_qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&raw_item)
    .bind(&vendor_wh)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(vendor_qty, Decimal::ZERO);
    let (fg_qty, fg_value, fg_rate): (Decimal, Decimal, Decimal) = sqlx::query_as(
        "SELECT actual_qty, stock_value, valuation_rate FROM doc_bin \
         WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&fg_item)
    .bind(&fg_wh)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fg_qty, Decimal::from(3));
    assert_eq!(fg_value, Decimal::from(750));
    assert_eq!(fg_rate, Decimal::from(250));

    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(debit >= Decimal::from(1500));
    assert_eq!(debit, credit, "GL maklon harus seimbang");
    let wip_net: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit), 0) - COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND account = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&accounts.wip)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        wip_net,
        Decimal::ZERO,
        "WIP harus bersih setelah barang jadi diterima"
    );

    // Cancel receipt restores raw at vendor wh and removes FG / GL.
    assert_eq!(
        cancel(&app, "subcontracting_receipt", &scr_name, &p).await,
        StatusCode::OK
    );
    let vendor_qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&raw_item)
    .bind(&vendor_wh)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(vendor_qty, Decimal::from(6));
    let fg_qty: Decimal = sqlx::query_scalar(
        "SELECT COALESCE((SELECT actual_qty FROM doc_bin \
                          WHERE company = $1 AND item_code = $2 AND warehouse = $3), 0)",
    )
    .bind(&company)
    .bind(&fg_item)
    .bind(&fg_wh)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fg_qty, Decimal::ZERO);
    let active_gl: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE AND voucher_no = ANY($2)",
    )
    .bind(&company)
    .bind(vec![
        scr_name.clone(),
        format!("STK-{scr_name}-CONSUME"),
        format!("STK-{scr_name}-MFG"),
    ])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_gl, 0);

    // Cancel order brings raw material back to source warehouse.
    assert_eq!(
        cancel(&app, "subcontracting_order", &so_name, &p).await,
        StatusCode::OK
    );
    let raw_source_qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&raw_item)
    .bind(&raw_wh)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(raw_source_qty, Decimal::from(20));
    let vendor_qty: Decimal = sqlx::query_scalar(
        "SELECT COALESCE((SELECT actual_qty FROM doc_bin \
                          WHERE company = $1 AND item_code = $2 AND warehouse = $3), 0)",
    )
    .bind(&company)
    .bind(&raw_item)
    .bind(&vendor_wh)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(vendor_qty, Decimal::ZERO);
}
