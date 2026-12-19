//! PG16 integration: Tahap 3-0 generic lifecycle submit/cancel for ledger and
//! manufacturing posting vouchers.
//!
//! Covers balanced GL (`SUM(debit) == SUM(credit)`), dual-mark cancellation
//! (`is_cancelled` / `delinked` + symmetric reversal rows), stock coordination for
//! invoices with `update_stock = true`, and cross-company RLS `404` / `403`.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, NaiveDate, Utc};
use countimo_metadata::MetadataRegistry;
use countimo_server::AppState;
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

fn principal(company: &str, suffix: &str, tier: UserTier) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-p3-{suffix}"),
        user_id: format!("p3-{suffix}@example.id"),
        username: "phase3-tester".to_owned(),
        tier,
        device_id: format!("dev-p3-{suffix}"),
        session_id: format!("sess-p3-{suffix}"),
        roles: vec![
            "System Manager".to_owned(),
            "Accounts Manager".to_owned(),
            "Manufacturing User".to_owned(),
        ],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

struct Accounts {
    inventory: String,
    wip: String,
    cogs: String,
    srnb: String,
    adjustment: String,
    receivable: String,
    payable: String,
    income: String,
    expense: String,
    tax_out: String,
    tax_in: String,
    equity: String,
    cash: String,
    bank: String,
}

async fn seed_company(pool: &PgPool, company: &str, suffix: &str) -> Accounts {
    let accounts = Accounts {
        inventory: format!("Persediaan {suffix}"),
        wip: format!("Barang Dalam Proses {suffix}"),
        cogs: format!("HPP {suffix}"),
        srnb: format!("SRNB {suffix}"),
        adjustment: format!("Penyesuaian {suffix}"),
        receivable: format!("Piutang {suffix}"),
        payable: format!("Hutang {suffix}"),
        income: format!("Pendapatan {suffix}"),
        expense: format!("Beban {suffix}"),
        tax_out: format!("PPN Keluaran {suffix}"),
        tax_in: format!("PPN Masukan {suffix}"),
        equity: format!("Laba Ditahan {suffix}"),
        cash: format!("Kas {suffix}"),
        bank: format!("Bank {suffix}"),
    };
    sqlx::query(
        "INSERT INTO doc_company \
            (name, company_name, default_currency, valuation_method, \
             enable_perpetual_inventory, default_inventory_account, \
             stock_adjustment_account, stock_received_but_not_billed, \
             default_receivable_account, default_payable_account, \
             default_income_account, default_expense_account, \
             default_operating_cost_account) \
         VALUES ($1, $1, 'IDR', 'FIFO', TRUE, $2, $3, $4, $5, $6, $7, $8, $8)",
    )
    .bind(company)
    .bind(&accounts.inventory)
    .bind(&accounts.adjustment)
    .bind(&accounts.srnb)
    .bind(&accounts.receivable)
    .bind(&accounts.payable)
    .bind(&accounts.income)
    .bind(&accounts.expense)
    .execute(pool)
    .await
    .unwrap();
    let rows = [
        (&accounts.inventory, "Asset", "Stock"),
        (&accounts.wip, "Asset", "Stock"),
        (&accounts.cogs, "Expense", "Cost of Goods Sold"),
        (&accounts.srnb, "Liability", "Stock Received But Not Billed"),
        (&accounts.adjustment, "Expense", "Stock Adjustment"),
        (&accounts.receivable, "Asset", "Receivable"),
        (&accounts.payable, "Liability", "Payable"),
        (&accounts.income, "Income", "Income Account"),
        (&accounts.expense, "Expense", "Expense Account"),
        (&accounts.tax_out, "Liability", "Tax"),
        (&accounts.tax_in, "Asset", "Tax"),
        (&accounts.equity, "Equity", "Equity"),
        (&accounts.cash, "Asset", "Cash"),
        (&accounts.bank, "Asset", "Bank"),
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
    accounts
}

#[allow(clippy::too_many_arguments)]
async fn seed_stock(
    pool: &PgPool,
    principal: &AuthPrincipal,
    company: &str,
    item: &str,
    warehouse: &str,
    qty: i64,
    rate: i64,
    posting_date: NaiveDate,
) {
    let engine = DocumentLifecycleEngine::new(pool.clone());
    let mut line = StockMovementLine::new(item, Decimal::from(qty));
    line.target_warehouse = Some(warehouse.to_owned());
    line.incoming_rate = Money::new(Decimal::from(rate));
    engine
        .submit_stock(
            principal,
            company,
            &StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                voucher_no: format!("PR-SEED-{item}-{warehouse}"),
                posting_date,
                lines: vec![line],
            }),
        )
        .await
        .unwrap();
}

async fn send_req(
    app: &axum::Router,
    method: Method,
    uri: &str,
    principal: &AuthPrincipal,
) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::empty())
        .unwrap();
    let mut req = req;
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

async fn balanced(pool: &PgPool, company: &str, voucher_nos: &[String]) -> (Decimal, Decimal) {
    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = ANY($2) AND is_cancelled = FALSE",
    )
    .bind(company)
    .bind(voucher_nos)
    .fetch_one(pool)
    .await
    .unwrap();
    (debit, credit)
}

async fn insert_account_line(
    pool: &PgPool,
    je: &str,
    idx: i32,
    account: &str,
    debit: i64,
    credit: i64,
) {
    sqlx::query(
        "INSERT INTO doc_journal_entry_account \
            (name, parent, parenttype, parentfield, idx, account, \
             debit_in_account_currency, credit_in_account_currency, exchange_rate) \
         VALUES ($1, $2, 'Journal Entry', 'accounts', $3, $4, $5, $6, 1)",
    )
    .bind(format!("{je}-L{idx}"))
    .bind(je)
    .bind(idx)
    .bind(account)
    .bind(Decimal::from(debit))
    .bind(Decimal::from(credit))
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn journal_entry_submit_cancel_balances_and_dual_marks_with_cross_company_rls() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT P3 JE {suffix}");
    let other = format!("PT P3 LAIN {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let p = principal(&company, &suffix, UserTier::Tier0AdminServer);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let today = Utc::now().date_naive();
    let name = format!("JE-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_journal_entry \
            (name, company, posting_date, is_opening, voucher_type, user_remark, docstatus) \
         VALUES ($1, $2, $3, 'No', 'Journal Entry', 'Uji jurnal', 0)",
    )
    .bind(&name)
    .bind(&company)
    .bind(today)
    .execute(&pool)
    .await
    .unwrap();
    insert_account_line(&pool, &name, 1, &accounts.expense, 100, 0).await;
    insert_account_line(&pool, &name, 2, &accounts.cash, 0, 100).await;

    assert_eq!(
        submit(&app, "journal_entry", &name, &p).await,
        StatusCode::OK
    );
    let docstatus: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_journal_entry WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 1);
    let (debit, credit) = balanced(&pool, &company, std::slice::from_ref(&name)).await;
    assert_eq!(debit, Decimal::from(100));
    assert_eq!(credit, Decimal::from(100));

    assert_eq!(
        cancel(&app, "journal_entry", &name, &p).await,
        StatusCode::OK
    );
    let docstatus: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_journal_entry WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 2);
    let (active, total, reversed_sum): (i64, i64, Decimal) = sqlx::query_as(
        "SELECT \
            (SELECT COUNT(*) FROM doc_gl_entry WHERE voucher_no = $1 AND is_cancelled = FALSE), \
            (SELECT COUNT(*) FROM doc_gl_entry WHERE voucher_no = $1), \
            (SELECT COALESCE(SUM(debit), 0) FROM doc_gl_entry \
             WHERE voucher_no = $1 AND remarks LIKE 'Pembatalan%')",
    )
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active, 0, "semua GL asli harus dual-mark is_cancelled");
    assert_eq!(total, 4, "2 GL asli + 2 GL pembalik");
    assert_eq!(reversed_sum, Decimal::from(100));
    let (rev_dr, rev_cr): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE voucher_no = $1 AND remarks LIKE 'Pembatalan%'",
    )
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(rev_dr, rev_cr);

    // Cross-company: Tier 0 admin bypasses RLS but must still be rejected by company scope (403).
    let p_forbidden = principal(&other, &suffix, UserTier::Tier0AdminServer);
    let (status, _) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/journal_entry/{name}/cancel"),
        &p_forbidden,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Tier 1 with RLS active cannot see the row at all (404).
    let p_hidden = principal(&other, &suffix, UserTier::Tier1AdminOps);
    let (status, _) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/journal_entry/{name}/cancel"),
        &p_hidden,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn sales_invoice_update_stock_posts_balanced_and_cancels_stock_ple() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT P3 SI {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let p = principal(&company, &suffix, UserTier::Tier0AdminServer);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let today = Utc::now().date_naive();
    let posting_date = today - Duration::days(1);
    let seed_date = today - Duration::days(5);
    let item = format!("ITEM-SI-{suffix}");
    let warehouse = format!("WH-SI-{suffix}");
    seed_stock(&pool, &p, &company, &item, &warehouse, 10, 100, seed_date).await;

    let name = format!("SI-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_sales_invoice \
            (name, company, posting_date, customer, debit_to, currency, conversion_rate, \
             update_stock, set_warehouse, docstatus) \
         VALUES ($1, $2, $3, 'Pelanggan', $4, 'IDR', 1, TRUE, $5, 0)",
    )
    .bind(&name)
    .bind(&company)
    .bind(posting_date)
    .bind(&accounts.receivable)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_invoice_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, amount, \
             income_account, warehouse, stock_qty, conversion_factor) \
         VALUES ($1, $2, 'Sales Invoice', 'items', 1, $3, 2, 150, 300, $4, $5, 2, 1)",
    )
    .bind(format!("{name}-1"))
    .bind(&name)
    .bind(&item)
    .bind(&accounts.income)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "sales_invoice", &name, &p).await,
        StatusCode::OK
    );
    let docstatus: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_sales_invoice WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 1);

    let stock_gl = format!("STK-{name}");
    let (ledger_dr, ledger_cr) = balanced(&pool, &company, std::slice::from_ref(&name)).await;
    assert_eq!(ledger_dr, Decimal::from(300));
    assert_eq!(ledger_cr, Decimal::from(300));
    let (stock_dr, stock_cr) = balanced(&pool, &company, std::slice::from_ref(&stock_gl)).await;
    assert_eq!(stock_dr, Decimal::from(200));
    assert_eq!(stock_cr, Decimal::from(200));
    let (ple_active,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_payment_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 AND delinked = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ple_active, 1);
    let qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(qty, Decimal::from(8));

    assert_eq!(
        cancel(&app, "sales_invoice", &name, &p).await,
        StatusCode::OK
    );
    let docstatus: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_sales_invoice WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 2);
    let (active_sle,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_stock_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_sle, 0);
    let qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        qty,
        Decimal::from(10),
        "bin harus dipulihkan setelah cancel"
    );
    let (active_gl,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = ANY($2) AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(vec![name.clone(), stock_gl.clone()])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_gl, 0, "GL ledger & stok harus dual-mark");
    let (ple_live,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_payment_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 AND delinked = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ple_live, 0, "PLE harus dual-mark delinked");
    let (rev_dr, rev_cr): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND remarks LIKE 'Pembatalan%'",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(rev_dr, rev_cr);
}

#[tokio::test]
async fn purchase_invoice_update_stock_clears_srnb_and_cancels_cleanly() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT P3 PI {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let p = principal(&company, &suffix, UserTier::Tier0AdminServer);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let today = Utc::now().date_naive();
    let posting_date = today - Duration::days(1);
    let item = format!("ITEM-PI-{suffix}");
    let warehouse = format!("WH-PI-{suffix}");
    let name = format!("PI-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_purchase_invoice \
            (name, company, posting_date, supplier, credit_to, currency, conversion_rate, \
             update_stock, set_warehouse, docstatus) \
         VALUES ($1, $2, $3, 'Pemasok', $4, 'IDR', 1, TRUE, $5, 0)",
    )
    .bind(&name)
    .bind(&company)
    .bind(posting_date)
    .bind(&accounts.payable)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_invoice_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, amount, \
             expense_account, warehouse, stock_qty, conversion_factor) \
         VALUES ($1, $2, 'Purchase Invoice', 'items', 1, $3, 3, 100, 300, $4, $5, 3, 1)",
    )
    .bind(format!("{name}-1"))
    .bind(&name)
    .bind(&item)
    .bind(&accounts.expense)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_taxes_and_charges \
            (name, parent, parenttype, parentfield, idx, charge_type, account_head, rate, \
             tax_amount, add_deduct_tax, included_in_print_rate) \
         VALUES ($1, $2, 'Purchase Invoice', 'taxes', 1, 'On Net Total', $3, 11, 0, 'Add', FALSE)",
    )
    .bind(format!("{name}-TAX1"))
    .bind(&name)
    .bind(&accounts.tax_in)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "purchase_invoice", &name, &p).await,
        StatusCode::OK
    );
    let stock_gl = format!("STK-{name}");
    let (ledger_dr, ledger_cr) = balanced(&pool, &company, std::slice::from_ref(&name)).await;
    assert_eq!(ledger_dr, Decimal::from(333));
    assert_eq!(ledger_cr, Decimal::from(333));
    let (stock_dr, stock_cr) = balanced(&pool, &company, std::slice::from_ref(&stock_gl)).await;
    assert_eq!(stock_dr, Decimal::from(300));
    assert_eq!(stock_cr, Decimal::from(300));
    let (srnb_net,): (Decimal,) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0) - COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND account = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&accounts.srnb)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        srnb_net,
        Decimal::ZERO,
        "SRNB harus saling hapus dengan stock GL"
    );
    let (qty, value): (Decimal, Decimal) = sqlx::query_as(
        "SELECT actual_qty, stock_value FROM doc_bin \
         WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(qty, Decimal::from(3));
    assert_eq!(value, Decimal::from(300));

    assert_eq!(
        cancel(&app, "purchase_invoice", &name, &p).await,
        StatusCode::OK
    );
    let (active_gl,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = ANY($2) AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(vec![name.clone(), stock_gl.clone()])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_gl, 0);
    let qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(qty, Decimal::ZERO);
}

#[tokio::test]
async fn payment_entry_posts_balanced_gl_and_dual_marks_payment_ledger() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT P3 PE {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let p = principal(&company, &suffix, UserTier::Tier0AdminServer);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);
    let today = Utc::now().date_naive();
    let name = format!("PE-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_payment_entry \
            (name, company, posting_date, payment_type, paid_from, paid_to, paid_amount, \
             received_amount, source_exchange_rate, target_exchange_rate, party_type, party, \
             docstatus) \
         VALUES ($1, $2, $3, 'Receive', $4, $5, 100, 100, 1, 1, 'Customer', 'Pelanggan', 0)",
    )
    .bind(&name)
    .bind(&company)
    .bind(today)
    .bind(&accounts.receivable)
    .bind(&accounts.bank)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "payment_entry", &name, &p).await,
        StatusCode::OK
    );
    let (debit, credit) = balanced(&pool, &company, std::slice::from_ref(&name)).await;
    assert_eq!(debit, Decimal::from(100));
    assert_eq!(credit, Decimal::from(100));
    let (ple_count,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_payment_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 AND delinked = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ple_count, 1);

    assert_eq!(
        cancel(&app, "payment_entry", &name, &p).await,
        StatusCode::OK
    );
    let (active_gl,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_gl_entry WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_gl, 0);
    let (ple_live,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_payment_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 AND delinked = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ple_live, 0);
}

#[tokio::test]
async fn period_closing_voucher_derives_pl_balances_and_dual_marks() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT P3 PCV {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let p = principal(&company, &suffix, UserTier::Tier0AdminServer);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);
    let today = Utc::now().date_naive();
    let posting_date = today - Duration::days(2);
    let close_date = today - Duration::days(1);

    let je_income = format!("JE-INC-{suffix}");
    sqlx::query(
        "INSERT INTO doc_journal_entry (name, company, posting_date, docstatus) \
         VALUES ($1, $2, $3, 0)",
    )
    .bind(&je_income)
    .bind(&company)
    .bind(posting_date)
    .execute(&pool)
    .await
    .unwrap();
    insert_account_line(&pool, &je_income, 1, &accounts.cash, 100, 0).await;
    insert_account_line(&pool, &je_income, 2, &accounts.income, 0, 100).await;
    assert_eq!(
        submit(&app, "journal_entry", &je_income, &p).await,
        StatusCode::OK
    );

    let je_expense = format!("JE-EXP-{suffix}");
    sqlx::query(
        "INSERT INTO doc_journal_entry (name, company, posting_date, docstatus) \
         VALUES ($1, $2, $3, 0)",
    )
    .bind(&je_expense)
    .bind(&company)
    .bind(posting_date)
    .execute(&pool)
    .await
    .unwrap();
    insert_account_line(&pool, &je_expense, 1, &accounts.expense, 40, 0).await;
    insert_account_line(&pool, &je_expense, 2, &accounts.cash, 0, 40).await;
    assert_eq!(
        submit(&app, "journal_entry", &je_expense, &p).await,
        StatusCode::OK
    );

    let name = format!("PCV-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_period_closing_voucher \
            (name, company, transaction_date, fiscal_year, period_start_date, \
             period_end_date, closing_account_head, docstatus) \
         VALUES ($1, $2, $3, '2026', $4, $3, $5, 0)",
    )
    .bind(&name)
    .bind(&company)
    .bind(close_date)
    .bind(today - Duration::days(10))
    .bind(&accounts.equity)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "period_closing_voucher", &name, &p).await,
        StatusCode::OK
    );
    let (debit, credit) = balanced(&pool, &company, std::slice::from_ref(&name)).await;
    assert_eq!(debit, Decimal::from(100));
    assert_eq!(credit, Decimal::from(100));
    let equity_credit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND account = $3 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .bind(&accounts.equity)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(equity_credit, Decimal::from(60));

    assert_eq!(
        cancel(&app, "period_closing_voucher", &name, &p).await,
        StatusCode::OK
    );
    let (active,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active, 0);
}

#[tokio::test]
async fn work_order_and_job_card_lifecycle_posts_and_cancels() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT P3 MFG {suffix}");
    let other = format!("PT P3 MFG LAIN {suffix}");
    let accounts = seed_company(&pool, &company, &suffix).await;
    let p = principal(&company, &suffix, UserTier::Tier0AdminServer);
    let state = AppState::new(pool.clone(), registry());
    let app = countimo_server::build_app_with_state(state);

    let today = Utc::now().date_naive();
    let seed_date = today - Duration::days(5);
    let raw_item = format!("RAW-{suffix}");
    let fg_item = format!("FG-{suffix}");
    let wh_raw = format!("WH-RAW-{suffix}");
    let wh_wip = format!("WH-WIP-{suffix}");
    let wh_fg = format!("WH-FG-{suffix}");
    let workstation = format!("WS-{suffix}");
    let bom_no = format!("BOM-{suffix}");
    let wo_name = format!("WO-{suffix}");
    seed_stock(&pool, &p, &company, &raw_item, &wh_raw, 10, 100, seed_date).await;

    sqlx::query("INSERT INTO doc_workstation (name, hour_rate, docstatus) VALUES ($1, 100, 0)")
        .bind(&workstation)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO doc_workstation_cost \
            (name, parent, parenttype, parentfield, idx, operating_cost) \
         VALUES ($1, $2, 'Workstation', 'operating_cost', 1, 20)",
    )
    .bind(format!("{workstation}-COST-1"))
    .bind(&workstation)
    .execute(&pool)
    .await
    .unwrap();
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
             include_item_in_manufacturing) \
         VALUES ($1, $2, 'BOM', 'items', 1, $3, 2, 100, TRUE)",
    )
    .bind(format!("{bom_no}-ITEM-1"))
    .bind(&bom_no)
    .bind(&raw_item)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bom_operation \
            (name, parent, parenttype, parentfield, idx, operation, workstation, \
             time_in_mins, hour_rate) \
         VALUES ($1, $2, 'BOM', 'operations', 1, 'Assembly', $3, 60, NULL)",
    )
    .bind(format!("{bom_no}-OP-1"))
    .bind(&bom_no)
    .bind(&workstation)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_work_order \
            (name, company, production_item, bom_no, qty, produced_qty, source_warehouse, \
             wip_warehouse, fg_warehouse, docstatus) \
         VALUES ($1, $2, $3, $4, 1, 0, $5, $6, $7, 0)",
    )
    .bind(&wo_name)
    .bind(&company)
    .bind(&fg_item)
    .bind(&bom_no)
    .bind(&wh_raw)
    .bind(&wh_wip)
    .bind(&wh_fg)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        submit(&app, "work_order", &wo_name, &p).await,
        StatusCode::OK
    );
    let docstatus: i16 = sqlx::query_scalar("SELECT docstatus FROM doc_work_order WHERE name = $1")
        .bind(&wo_name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(docstatus, 1);
    let gl_vouchers = vec![
        format!("WO-{wo_name}-TRANSFER"),
        format!("WO-{wo_name}-MANUFACTURE"),
        format!("WO-{wo_name}-ABSORPTION"),
        format!("STK-WO-{wo_name}-TRANSFER"),
        format!("STK-WO-{wo_name}-MANUFACTURE"),
    ];
    let (debit, credit) = balanced(&pool, &company, &gl_vouchers).await;
    assert!(debit > Decimal::ZERO);
    assert_eq!(debit, credit, "GL manufaktur harus seimbang");
    let absorption_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(format!("WO-{wo_name}-ABSORPTION"))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        absorption_rows, 2,
        "Dr WIP / Cr Beban operasi harus diposting"
    );
    let fg_value: Decimal = sqlx::query_scalar(
        "SELECT stock_value FROM doc_bin \
         WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&fg_item)
    .bind(&wh_fg)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fg_value, Decimal::from(320));

    assert_eq!(
        cancel(&app, "work_order", &wo_name, &p).await,
        StatusCode::OK
    );
    let (active_gl,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = ANY($2) AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&gl_vouchers)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_gl, 0);
    let raw_qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin \
         WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&raw_item)
    .bind(&wh_raw)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(raw_qty, Decimal::from(10));
    let fg_qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin \
         WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&fg_item)
    .bind(&wh_fg)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fg_qty, Decimal::ZERO);

    // Job Card validation + lifecycle.
    let jc_name = format!("JC-{suffix}");
    sqlx::query(
        "INSERT INTO doc_job_card \
            (name, company, work_order, operation, workstation, for_quantity, \
             total_completed_qty, process_loss_qty, total_time_in_mins, hour_rate, docstatus) \
         VALUES ($1, $2, $3, 'Assembly', $4, 1, 1, 0, 30, 120, 0)",
    )
    .bind(&jc_name)
    .bind(&company)
    .bind(&wo_name)
    .bind(&workstation)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(submit(&app, "job_card", &jc_name, &p).await, StatusCode::OK);
    let docstatus: i16 = sqlx::query_scalar("SELECT docstatus FROM doc_job_card WHERE name = $1")
        .bind(&jc_name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(docstatus, 1);
    assert_eq!(cancel(&app, "job_card", &jc_name, &p).await, StatusCode::OK);
    let docstatus: i16 = sqlx::query_scalar("SELECT docstatus FROM doc_job_card WHERE name = $1")
        .bind(&jc_name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(docstatus, 2);

    // Invalid Job Card exceeding Work Order quantity is rejected.
    let bad_jc = format!("JC-BAD-{suffix}");
    sqlx::query(
        "INSERT INTO doc_job_card \
            (name, company, work_order, operation, workstation, for_quantity, \
             total_completed_qty, process_loss_qty, total_time_in_mins, hour_rate, docstatus) \
         VALUES ($1, $2, $3, 'Assembly', $4, 1, 5, 0, 30, 120, 0)",
    )
    .bind(&bad_jc)
    .bind(&company)
    .bind(&wo_name)
    .bind(&workstation)
    .execute(&pool)
    .await
    .unwrap();
    let (status, _) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/job_card/{bad_jc}/submit"),
        &p,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Cross-company Work Order submit is forbidden.
    let other_company = format!("PT P3 MFG LAIN 2 {suffix}");
    let p_forbidden = principal(&other_company, &suffix, UserTier::Tier0AdminServer);
    let (status, _) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/work_order/{wo_name}/cancel"),
        &p_forbidden,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let _ = other;
    let _ = accounts.cogs;
}
