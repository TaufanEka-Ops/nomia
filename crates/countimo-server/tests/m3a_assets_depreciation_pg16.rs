//! PG16 integration: Tahap 3-A fixed assets lifecycle and automated depreciation posting.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, NaiveDate, Utc};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
use countimo_server::assets_lifecycle_routes::compute_depreciation_schedule;
use countimo_server::lifecycle::DocumentLifecycleEngine;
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
        auth_account_id: format!("acc-a-{suffix}"),
        user_id: format!("a-{suffix}@example.id"),
        username: "asset-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-a-{suffix}"),
        session_id: format!("sess-a-{suffix}"),
        roles: vec![
            "System Manager".to_owned(),
            "Accounts Manager".to_owned(),
            "Manufacturing Manager".to_owned(),
        ],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

struct Accounts {
    fixed_asset: String,
    accumulated_depreciation: String,
    depreciation_expense: String,
    expense: String,
    gain: String,
}

async fn seed_company(pool: &PgPool, company: &str, suffix: &str) -> Accounts {
    let fixed_asset = format!("Aset Tetap {suffix}");
    let accumulated = format!("Akumulasi Penyusutan {suffix}");
    let depreciation = format!("Beban Penyusutan {suffix}");
    let inventory = format!("Persediaan {suffix}");
    let expense = format!("Beban Operasional {suffix}");
    let payable = format!("Hutang Usaha {suffix}");
    let gain = format!("Laba Penyesuaian Aset {suffix}");
    let wip = format!("Barang Dalam Proses {suffix}");
    let cogs = format!("HPP {suffix}");
    let srnb = format!("SRNB {suffix}");
    let adjustment = format!("Penyesuaian Persediaan {suffix}");
    sqlx::query(
        "INSERT INTO doc_company \
            (name, company_name, default_currency, valuation_method, \
             enable_perpetual_inventory, default_inventory_account, \
             stock_adjustment_account, stock_received_but_not_billed, \
             default_expense_account, default_payable_account) \
         VALUES ($1, $1, 'IDR', 'FIFO', TRUE, $2, $3, $4, $5, $6)",
    )
    .bind(company)
    .bind(&inventory)
    .bind(&adjustment)
    .bind(&srnb)
    .bind(&expense)
    .bind(&payable)
    .execute(pool)
    .await
    .unwrap();
    let rows = [
        (&fixed_asset, "Asset", "Fixed Asset"),
        (&accumulated, "Asset", "Accumulated Depreciation"),
        (&depreciation, "Expense", "Depreciation"),
        (&inventory, "Asset", "Stock"),
        (&wip, "Asset", "Stock"),
        (&cogs, "Expense", "Cost of Goods Sold"),
        (&srnb, "Liability", "Stock Received But Not Billed"),
        (&adjustment, "Expense", "Stock Adjustment"),
        (&expense, "Expense", "Expense Account"),
        (&payable, "Liability", "Payable"),
        (&gain, "Equity", "Equity"),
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
    Accounts {
        fixed_asset,
        accumulated_depreciation: accumulated,
        depreciation_expense: depreciation,
        expense,
        gain,
    }
}

async fn seed_category(pool: &PgPool, company: &str, category: &str, accounts: &Accounts) {
    sqlx::query(
        "INSERT INTO doc_asset_category \
            (name, asset_category_name, enable_cwip_accounting, non_depreciable_category) \
         VALUES ($1, $1, FALSE, FALSE)",
    )
    .bind(category)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_asset_category_account \
            (name, parent, parenttype, parentfield, idx, company_name, fixed_asset_account, \
             accumulated_depreciation_account, depreciation_expense_account) \
         VALUES ($1, $2, 'Asset Category', 'accounts', 1, $3, $4, $5, $6)",
    )
    .bind(format!("{category}-ACC"))
    .bind(category)
    .bind(company)
    .bind(&accounts.fixed_asset)
    .bind(&accounts.accumulated_depreciation)
    .bind(&accounts.depreciation_expense)
    .execute(pool)
    .await
    .unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn insert_asset(
    pool: &PgPool,
    name: &str,
    company: &str,
    category: &str,
    purchase_date: NaiveDate,
    available_date: NaiveDate,
    cost: i64,
    method: &str,
    periods: i64,
    frequency_months: i64,
    daily_prorata: bool,
    docstatus: i16,
    initial_location: &str,
) {
    sqlx::query(
        "INSERT INTO doc_asset \
            (name, company, item_code, asset_name, location, asset_category, purchase_date, \
             available_for_use_date, net_purchase_amount, purchase_amount, total_asset_cost, \
             value_after_depreciation, calculate_depreciation, depreciation_method, \
             frequency_of_depreciation, total_number_of_depreciations, \
             opening_accumulated_depreciation, docstatus) \
         VALUES ($1, $2, 'ITEM-ASSET', $1, $11, $3, $4, $5, $6, $6, $6, $6, TRUE, $7, $8, $9, 0, $10)",
    )
    .bind(name)
    .bind(company)
    .bind(category)
    .bind(purchase_date)
    .bind(available_date)
    .bind(Decimal::from(cost))
    .bind(method)
    .bind(frequency_months)
    .bind(periods)
    .bind(docstatus)
    .bind(initial_location)
    .execute(pool)
    .await
    .unwrap();
    if daily_prorata {
        sqlx::query(
            "INSERT INTO doc_asset_finance_book \
                (name, parent, parenttype, parentfield, idx, finance_book, depreciation_method, \
                 frequency_of_depreciation, total_number_of_depreciations, \
                 expected_value_after_useful_life, daily_prorata_based) \
             VALUES ($1, $2, 'Asset', 'finance_books', 1, 'Default', $3, $4, $5, 0, TRUE)",
        )
        .bind(format!("{name}-FB"))
        .bind(name)
        .bind(method)
        .bind(frequency_months)
        .bind(periods)
        .execute(pool)
        .await
        .unwrap();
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

#[test]
fn depreciation_methods_produce_expected_decimal_schedules() {
    let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    let straight = compute_depreciation_schedule(
        Decimal::from(1000),
        Decimal::from(100),
        start,
        4,
        1,
        "Straight Line",
        false,
    )
    .unwrap();
    assert_eq!(straight.len(), 4);
    assert!(
        straight
            .iter()
            .all(|row| row.depreciation_amount == Decimal::from(225))
    );
    assert_eq!(
        straight[0].schedule_date,
        NaiveDate::from_ymd_opt(2026, 2, 1).unwrap()
    );
    assert_eq!(
        straight[3].accumulated_depreciation_amount,
        Decimal::from(900)
    );

    let ddb = compute_depreciation_schedule(
        Decimal::from(1000),
        Decimal::from(0),
        start,
        4,
        1,
        "Double Declining Balance",
        false,
    )
    .unwrap();
    assert_eq!(ddb[0].depreciation_amount, Decimal::from(500));
    assert_eq!(ddb[1].depreciation_amount, Decimal::from(250));
    assert_eq!(ddb[2].depreciation_amount, Decimal::from(125));
    assert_eq!(ddb[3].depreciation_amount, Decimal::from(125));
    assert_eq!(ddb[3].accumulated_depreciation_amount, Decimal::from(1000));
}

#[test]
fn daily_prorata_schedule_weights_first_period_by_calendar_days() {
    let start = NaiveDate::from_ymd_opt(2026, 1, 15).unwrap();
    let plain = compute_depreciation_schedule(
        Decimal::from(360),
        Decimal::from(0),
        start,
        12,
        1,
        "Straight Line",
        false,
    )
    .unwrap();
    let prorated = compute_depreciation_schedule(
        Decimal::from(360),
        Decimal::from(0),
        start,
        12,
        1,
        "Straight Line",
        true,
    )
    .unwrap();
    assert_eq!(plain[0].depreciation_amount, Decimal::from(30));
    assert_ne!(
        prorated[0].depreciation_amount,
        plain[0].depreciation_amount
    );
    let total: Decimal = prorated.iter().map(|row| row.depreciation_amount).sum();
    assert_eq!(total, Decimal::from(360));
    assert_eq!(
        prorated[11].accumulated_depreciation_amount,
        Decimal::from(360)
    );
}

#[tokio::test]
async fn asset_submit_builds_schedule_and_job_posts_due_depreciation_gl() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT A ASSET {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let category = format!("KAT-{suffix}");
    seed_category(&pool, &company, &category, &accounts).await;
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let today = Utc::now().date_naive();
    let start = today - Duration::days(70);
    let asset = format!("AST-{suffix}");
    insert_asset(
        &pool,
        &asset,
        &company,
        &category,
        start,
        start,
        1200,
        "Straight Line",
        12,
        1,
        false,
        0,
        "Lokasi A",
    )
    .await;

    assert_eq!(submit(&app, "asset", &asset, &p).await, StatusCode::OK);
    let docstatus: i16 = sqlx::query_scalar("SELECT docstatus FROM doc_asset WHERE name = $1")
        .bind(&asset)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(docstatus, 1);
    let (schedule_count, schedule_total): (i64, Decimal) = sqlx::query_as(
        "SELECT COUNT(*), COALESCE(SUM(d.depreciation_amount), 0) \
         FROM doc_depreciation_schedule d \
         JOIN doc_asset_depreciation_schedule s ON s.name = d.parent \
         WHERE s.asset = $1",
    )
    .bind(&asset)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(schedule_count, 12);
    assert_eq!(schedule_total, Decimal::from(1200));

    // Register daily depreciation job and drain it.
    let job = format!("JOB-DEPR-{suffix}");
    sqlx::query(
        "INSERT INTO doc_scheduled_job_type \
            (name, method, frequency, stopped, create_log, last_execution) \
         VALUES ($1, 'countimo.assets.post_depreciation_entries', 'All', FALSE, TRUE, NULL)",
    )
    .bind(&job)
    .execute(&pool)
    .await
    .unwrap();
    let _ = countimo_server::automation_runner::drain_due_scheduled_jobs(&pool, &registry())
        .await
        .unwrap();
    sqlx::query("UPDATE doc_scheduled_job_type SET stopped = TRUE WHERE name = $1")
        .bind(&job)
        .execute(&pool)
        .await
        .unwrap();

    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE \
           AND (account = $2 OR account = $3)",
    )
    .bind(&company)
    .bind(&accounts.depreciation_expense)
    .bind(&accounts.accumulated_depreciation)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(debit > Decimal::ZERO);
    assert_eq!(debit, credit);
    let posted_schedules: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_depreciation_schedule d \
         JOIN doc_asset_depreciation_schedule s ON s.name = d.parent \
         WHERE s.asset = $1 AND d.journal_entry IS NOT NULL",
    )
    .bind(&asset)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        posted_schedules, 2,
        "dua jadwal yang jatuh tempo harus diposting"
    );
    let log_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_scheduled_job_log \
         WHERE scheduled_job_type = $1 AND status = 'Complete'",
    )
    .bind(&job)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(log_count, 1);

    assert_eq!(cancel(&app, "asset", &asset, &p).await, StatusCode::OK);
    let status: Option<String> = sqlx::query_scalar("SELECT status FROM doc_asset WHERE name = $1")
        .bind(&asset)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status.as_deref(), Some("Cancelled"));
}

#[tokio::test]
async fn asset_value_adjustment_posts_balanced_gl_and_reverses_on_cancel() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT A ADJ {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let category = format!("KAT-ADJ-{suffix}");
    seed_category(&pool, &company, &category, &accounts).await;
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);
    let today = Utc::now().date_naive();
    let asset = format!("AST-ADJ-{suffix}");
    insert_asset(
        &pool,
        &asset,
        &company,
        &category,
        today - Duration::days(30),
        today - Duration::days(30),
        1200,
        "Straight Line",
        12,
        1,
        false,
        1,
        "Lokasi A",
    )
    .await;
    let name = format!("AVA-{suffix}");
    sqlx::query(
        "INSERT INTO doc_asset_value_adjustment \
            (name, company, asset, asset_category, date, current_asset_value, \
             new_asset_value, difference_amount, difference_account, docstatus) \
         VALUES ($1, $2, $3, $4, $5, 1200, 1500, 300, $6, 0)",
    )
    .bind(&name)
    .bind(&company)
    .bind(&asset)
    .bind(&category)
    .bind(today)
    .bind(&accounts.gain)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "asset_value_adjustment", &name, &p).await,
        StatusCode::OK
    );
    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, Decimal::from(300));
    assert_eq!(credit, Decimal::from(300));
    let value: Decimal =
        sqlx::query_scalar("SELECT value_after_depreciation FROM doc_asset WHERE name = $1")
            .bind(&asset)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(value, Decimal::from(1500));

    assert_eq!(
        cancel(&app, "asset_value_adjustment", &name, &p).await,
        StatusCode::OK
    );
    let active: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active, 0);
    let value: Decimal =
        sqlx::query_scalar("SELECT value_after_depreciation FROM doc_asset WHERE name = $1")
            .bind(&asset)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(value, Decimal::from(1200));
}

#[tokio::test]
async fn asset_movement_updates_and_restores_location() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT A MOV {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let category = format!("KAT-MOV-{suffix}");
    seed_category(&pool, &company, &category, &accounts).await;
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);
    let today = Utc::now().date_naive();
    let asset = format!("AST-MOV-{suffix}");
    insert_asset(
        &pool,
        &asset,
        &company,
        &category,
        today - Duration::days(5),
        today - Duration::days(5),
        500,
        "Straight Line",
        12,
        1,
        false,
        1,
        "Lokasi A",
    )
    .await;
    let name = format!("AM-{suffix}");
    sqlx::query(
        "INSERT INTO doc_asset_movement \
            (name, company, purpose, transaction_date, docstatus) \
         VALUES ($1, $2, 'Transfer', NOW(), 0)",
    )
    .bind(&name)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_asset_movement_item \
            (name, parent, parenttype, parentfield, idx, company, asset, source_location, \
             target_location) \
         VALUES ($1, $2, 'Asset Movement', 'assets', 1, $3, $4, 'Lokasi A', 'Lokasi B')",
    )
    .bind(format!("{name}-1"))
    .bind(&name)
    .bind(&company)
    .bind(&asset)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "asset_movement", &name, &p).await,
        StatusCode::OK
    );
    let location: Option<String> =
        sqlx::query_scalar("SELECT location FROM doc_asset WHERE name = $1")
            .bind(&asset)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(location.as_deref(), Some("Lokasi B"));
    assert_eq!(
        cancel(&app, "asset_movement", &name, &p).await,
        StatusCode::OK
    );
    let location: Option<String> =
        sqlx::query_scalar("SELECT location FROM doc_asset WHERE name = $1")
            .bind(&asset)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(location.as_deref(), Some("Lokasi A"));
}

#[tokio::test]
async fn asset_capitalization_consumes_stock_and_posts_balanced_gl() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT A CAP {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let category = format!("KAT-CAP-{suffix}");
    seed_category(&pool, &company, &category, &accounts).await;
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);
    let today = Utc::now().date_naive();
    let asset = format!("AST-CAP-{suffix}");
    insert_asset(
        &pool,
        &asset,
        &company,
        &category,
        today - Duration::days(5),
        today - Duration::days(5),
        500,
        "Straight Line",
        12,
        1,
        false,
        0,
        "Lokasi A",
    )
    .await;
    let item = format!("MAT-CAP-{suffix}");
    let warehouse = format!("WH-CAP-{suffix}");
    let engine = DocumentLifecycleEngine::new(pool.clone());
    let mut line = StockMovementLine::new(&item, Decimal::from(5));
    line.target_warehouse = Some(warehouse.clone());
    line.incoming_rate = Money::new(Decimal::from(100));
    engine
        .submit_stock(
            &p,
            &company,
            &StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                voucher_no: format!("PR-CAP-{suffix}"),
                posting_date: today - Duration::days(4),
                lines: vec![line],
            }),
        )
        .await
        .unwrap();

    let name = format!("AC-{suffix}");
    sqlx::query(
        "INSERT INTO doc_asset_capitalization \
            (name, company, target_asset, target_asset_name, posting_date, posting_time, \
             docstatus) \
         VALUES ($1, $2, $3, $3, $4, '08:00', 0)",
    )
    .bind(&name)
    .bind(&company)
    .bind(&asset)
    .bind(today)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_asset_capitalization_stock_item \
            (name, parent, parenttype, parentfield, idx, item_code, warehouse, stock_qty, \
             valuation_rate, amount) \
         VALUES ($1, $2, 'Asset Capitalization', 'stock_items', 1, $3, $4, 2, 100, 200)",
    )
    .bind(format!("{name}-ST1"))
    .bind(&name)
    .bind(&item)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_asset_capitalization_service_item \
            (name, parent, parenttype, parentfield, idx, item_code, expense_account, qty, \
             rate, amount) \
         VALUES ($1, $2, 'Asset Capitalization', 'service_items', 1, 'JASA', $3, 1, 300, 300)",
    )
    .bind(format!("{name}-SV1"))
    .bind(&name)
    .bind(&accounts.expense)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "asset_capitalization", &name, &p).await,
        StatusCode::OK
    );
    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, Decimal::from(500));
    assert_eq!(credit, Decimal::from(500));
    let bin_qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(bin_qty, Decimal::from(3));
    let total: Decimal =
        sqlx::query_scalar("SELECT total_asset_cost FROM doc_asset WHERE name = $1")
            .bind(&asset)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(total, Decimal::from(1000));

    assert_eq!(
        cancel(&app, "asset_capitalization", &name, &p).await,
        StatusCode::OK
    );
    let active_gl: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_gl, 0);
    let bin_qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(bin_qty, Decimal::from(5));
    let total: Decimal =
        sqlx::query_scalar("SELECT total_asset_cost FROM doc_asset WHERE name = $1")
            .bind(&asset)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(total, Decimal::from(500));
}

#[tokio::test]
async fn asset_repair_capitalization_posts_to_fixed_asset_and_reverses() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT A REP {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let category = format!("KAT-REP-{suffix}");
    seed_category(&pool, &company, &category, &accounts).await;
    let p = principal(&company, &suffix);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);
    let today = Utc::now().date_naive();
    let asset = format!("AST-REP-{suffix}");
    insert_asset(
        &pool,
        &asset,
        &company,
        &category,
        today - Duration::days(30),
        today - Duration::days(30),
        1000,
        "Straight Line",
        12,
        1,
        false,
        1,
        "Lokasi A",
    )
    .await;
    let name = format!("AR-{suffix}");
    sqlx::query(
        "INSERT INTO doc_asset_repair \
            (name, company, asset, asset_name, failure_date, repair_cost, total_repair_cost, \
             capitalize_repair_cost, asset_value_updated, docstatus) \
         VALUES ($1, $2, $3, $3, NOW(), 250, 250, TRUE, FALSE, 0)",
    )
    .bind(&name)
    .bind(&company)
    .bind(&asset)
    .execute(&pool)
    .await
    .unwrap();

    let (status, body) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/asset_repair/{name}/submit"),
        &p,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, Decimal::from(250));
    assert_eq!(credit, Decimal::from(250));
    let total: Decimal =
        sqlx::query_scalar("SELECT total_asset_cost FROM doc_asset WHERE name = $1")
            .bind(&asset)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(total, Decimal::from(1250));
    let updated: bool =
        sqlx::query_scalar("SELECT asset_value_updated FROM doc_asset_repair WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(updated);

    assert_eq!(
        cancel(&app, "asset_repair", &name, &p).await,
        StatusCode::OK
    );
    let active_gl: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_gl, 0);
    let total: Decimal =
        sqlx::query_scalar("SELECT total_asset_cost FROM doc_asset WHERE name = $1")
            .bind(&asset)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(total, Decimal::from(1000));
}
