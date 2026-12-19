//! PG16 integration: extended accounting/stock submittables closed in Phase 3.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, Utc};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::lifecycle::DocumentLifecycleEngine;
use countimo_stock::{PurchaseReceiptVoucher, StockMovementLine, StockVoucherInput};
use countimo_types::{AiAccountPolicy, AuthPrincipal, Money, UserTier};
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
        auth_account_id: format!("acc-ext-{suffix}"),
        user_id: format!("ext-{suffix}@example.id"),
        username: "extended-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-ext-{suffix}"),
        session_id: format!("sess-ext-{suffix}"),
        roles: vec![
            "System Manager".to_owned(),
            "Accounts Manager".to_owned(),
            "Stock Manager".to_owned(),
        ],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

struct Accounts {
    receivable: String,
    fx_gain_loss: String,
}

async fn seed_company(pool: &PgPool, company: &str, suffix: &str) -> Accounts {
    let inventory = format!("Persediaan {suffix}");
    let wip = format!("Barang Dalam Proses {suffix}");
    let cogs = format!("HPP {suffix}");
    let srnb = format!("SRNB {suffix}");
    let adjustment = format!("Penyesuaian {suffix}");
    let receivable = format!("Piutang {suffix}");
    let fx_gain_loss = format!("Selisih Kurs {suffix}");
    let expense = format!("Beban {suffix}");
    let cash = format!("Kas {suffix}");
    sqlx::query(
        "INSERT INTO doc_company \
            (name, company_name, default_currency, valuation_method, \
             enable_perpetual_inventory, default_inventory_account, \
             stock_adjustment_account, stock_received_but_not_billed, \
             unrealized_exchange_gain_loss_account, exchange_gain_loss_account, \
             default_expense_account) \
         VALUES ($1, $1, 'IDR', 'FIFO', TRUE, $2, $3, $4, $5, $5, $6)",
    )
    .bind(company)
    .bind(&inventory)
    .bind(&adjustment)
    .bind(&srnb)
    .bind(&fx_gain_loss)
    .bind(&expense)
    .execute(pool)
    .await
    .unwrap();
    for (name, root, kind) in [
        (&inventory, "Asset", "Stock"),
        (&wip, "Asset", "Stock"),
        (&cogs, "Expense", "Cost of Goods Sold"),
        (&srnb, "Liability", "Stock Received But Not Billed"),
        (&adjustment, "Expense", "Stock Adjustment"),
        (&receivable, "Asset", "Receivable"),
        (&fx_gain_loss, "Expense", "Expense Account"),
        (&expense, "Expense", "Expense Account"),
        (&cash, "Asset", "Cash"),
    ] {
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
    Accounts {
        receivable,
        fx_gain_loss,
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

#[tokio::test]
async fn exchange_rate_revaluation_and_stock_reservation_lifecycle() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT EXT {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let today = Utc::now().date_naive();
    let err_name = format!("ERR-{suffix}");
    sqlx::query(
        "INSERT INTO doc_exchange_rate_revaluation \
            (name, company, posting_date, docstatus) \
         VALUES ($1, $2, $3, 0)",
    )
    .bind(&err_name)
    .bind(&company)
    .bind(today)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_exchange_rate_revaluation_account \
            (name, parent, parenttype, parentfield, idx, account, party_type, party, \
             balance_in_account_currency, current_exchange_rate, new_exchange_rate, \
             balance_in_base_currency) \
         VALUES ($1, $2, 'Exchange Rate Revaluation', 'accounts', 1, $3, 'Customer', \
                 'Pelanggan', 100, 15000, 16000, 1500000)",
    )
    .bind(format!("{err_name}-1"))
    .bind(&err_name)
    .bind(&accounts.receivable)
    .execute(&pool)
    .await
    .unwrap();

    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/exchange_rate_revaluation/{err_name}/submit"),
        &p,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&err_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, Decimal::from(100000));
    assert_eq!(credit, Decimal::from(100000));
    let total_gain_loss: Decimal = sqlx::query_scalar(
        "SELECT total_gain_loss FROM doc_exchange_rate_revaluation WHERE name = $1",
    )
    .bind(&err_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(total_gain_loss, Decimal::from(100000));
    let gain_row: Decimal = sqlx::query_scalar(
        "SELECT gain_loss FROM doc_exchange_rate_revaluation_account WHERE parent = $1",
    )
    .bind(&err_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(gain_row, Decimal::from(100000));

    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/exchange_rate_revaluation/{err_name}/cancel"),
        &p,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let active_gl: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&err_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_gl, 0);

    // Stock reservation against a real bin.
    let item = format!("ITEM-RES-{suffix}");
    let warehouse = format!("WH-RES-{suffix}");
    let engine = DocumentLifecycleEngine::new(pool.clone());
    let mut line = StockMovementLine::new(&item, Decimal::from(10));
    line.target_warehouse = Some(warehouse.clone());
    line.incoming_rate = Money::new(Decimal::from(100));
    engine
        .submit_stock(
            &p,
            &company,
            &StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                voucher_no: format!("PR-RES-{suffix}"),
                posting_date: today - Duration::days(1),
                lines: vec![line],
            }),
        )
        .await
        .unwrap();
    let sre_name = format!("SRE-{suffix}");
    sqlx::query(
        "INSERT INTO doc_stock_reservation_entry \
            (name, company, item_code, warehouse, voucher_qty, status, docstatus) \
         VALUES ($1, $2, $3, $4, 4, 'Draft', 0)",
    )
    .bind(&sre_name)
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/stock_reservation_entry/{sre_name}/submit"),
        &p,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let row = sqlx::query(
        "SELECT status, available_qty, reserved_qty FROM doc_stock_reservation_entry \
         WHERE name = $1",
    )
    .bind(&sre_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        row.try_get::<Option<String>, _>("status")
            .unwrap()
            .as_deref(),
        Some("Reserved")
    );
    assert_eq!(
        row.try_get::<Decimal, _>("available_qty").unwrap(),
        Decimal::from(10)
    );
    assert_eq!(
        row.try_get::<Decimal, _>("reserved_qty").unwrap(),
        Decimal::from(4)
    );

    let (status, _) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/stock_reservation_entry/{sre_name}/cancel"),
        &p,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM doc_stock_reservation_entry WHERE name = $1")
            .bind(&sre_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status.as_deref(), Some("Cancelled"));
    let _ = accounts.fx_gain_loss;
}
