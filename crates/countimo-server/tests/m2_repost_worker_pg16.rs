//! PG16 integration: company-scoped `RepostItemValuationWorker` (TC-STK-01).

use axum::Json;
use countimo_metadata::MetadataRegistry;
use countimo_server::auth_routes::ApiV1Principal;
use countimo_server::repost_worker::RepostItemValuationWorker;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use rust_decimal::Decimal;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use std::path::Path;
use std::sync::Arc;

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("connect ke PostgreSQL 16 (countimo-pg16 / pgserver 5433)");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
}

async fn insert_account(pool: &PgPool, name: &str, company: &str, root: &str, kind: &str) {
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

#[allow(clippy::too_many_arguments)]
async fn insert_sle(
    pool: &PgPool,
    name: &str,
    posting_date: &str,
    creation: &str,
    qty: i64,
    rate: i64,
    voucher_type: &str,
    voucher_no: &str,
    item: &str,
    warehouse: &str,
    company: &str,
) {
    sqlx::query(
        "INSERT INTO doc_stock_ledger_entry \
            (name, posting_date, posting_time, creation, item_code, warehouse, actual_qty, \
             incoming_rate, voucher_type, voucher_no, company, stock_uom, is_cancelled) \
         VALUES ($1, $2::date, '08:00'::time, $3::timestamptz, $4, $5, $6, $7, $8, $9, $10, \
                 'Unit', FALSE)",
    )
    .bind(name)
    .bind(posting_date)
    .bind(creation)
    .bind(item)
    .bind(warehouse)
    .bind(Decimal::from(qty))
    .bind(Decimal::from(rate))
    .bind(voucher_type)
    .bind(voucher_no)
    .bind(company)
    .execute(pool)
    .await
    .unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn insert_gl(
    pool: &PgPool,
    name: &str,
    posting_date: &str,
    company: &str,
    account: &str,
    debit: Decimal,
    credit: Decimal,
    voucher_type: &str,
    voucher_no: &str,
) {
    sqlx::query(
        "INSERT INTO doc_gl_entry \
            (name, posting_date, company, account, account_currency, voucher_type, voucher_no, \
             against_voucher_type, against_voucher, transaction_currency, \
             transaction_exchange_rate, reporting_currency_exchange_rate, debit, credit, \
             debit_in_account_currency, credit_in_account_currency, \
             debit_in_transaction_currency, credit_in_transaction_currency, \
             debit_in_reporting_currency, credit_in_reporting_currency, \
             is_opening, is_advance, is_cancelled) \
         VALUES ($1, $2::date, $3, $4, 'IDR', $5, $6, $5, $6, 'IDR', 1, 1, $7, $8, $7, $8, \
                 $7, $8, $7, $8, 'No', 'No', FALSE)",
    )
    .bind(name)
    .bind(posting_date)
    .bind(company)
    .bind(account)
    .bind(voucher_type)
    .bind(voucher_no)
    .bind(debit)
    .bind(credit)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn repost_worker_replays_backdated_receipt_and_appends_balanced_delta_gl() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Repost {suffix}");
    let item = format!("ITEM-{suffix}");
    let warehouse = format!("WH-{suffix}");
    let inventory = format!("Persediaan {suffix}");
    let wip = format!("Barang Dalam Proses {suffix}");
    let cogs = format!("HPP {suffix}");
    let srnb = format!("SRNB {suffix}");
    let adjustment = format!("Penyesuaian {suffix}");
    let queue = format!("RIV-{suffix}");

    sqlx::query(
        "INSERT INTO doc_company \
            (name, company_name, default_currency, valuation_method, \
             enable_perpetual_inventory, default_inventory_account, \
             stock_adjustment_account, stock_received_but_not_billed) \
         VALUES ($1, $1, 'IDR', 'FIFO', TRUE, $2, $3, $4)",
    )
    .bind(&company)
    .bind(&inventory)
    .bind(&adjustment)
    .bind(&srnb)
    .execute(&pool)
    .await
    .unwrap();

    insert_account(&pool, &inventory, &company, "Asset", "Stock").await;
    insert_account(&pool, &wip, &company, "Asset", "Stock").await;
    insert_account(&pool, &cogs, &company, "Expense", "Cost of Goods Sold").await;
    insert_account(
        &pool,
        &srnb,
        &company,
        "Liability",
        "Stock Received But Not Billed",
    )
    .await;
    insert_account(&pool, &adjustment, &company, "Expense", "Stock Adjustment").await;

    // Originally posted order: receipt @100, issue @100 (500), then backdated receipt @200.
    insert_sle(
        &pool,
        &format!("SLE-A-{suffix}"),
        "2026-01-10",
        "2026-01-10 08:00+07",
        10,
        100,
        "Purchase Receipt",
        &format!("PR-A-{suffix}"),
        &item,
        &warehouse,
        &company,
    )
    .await;
    insert_sle(
        &pool,
        &format!("SLE-ISS-{suffix}"),
        "2026-01-15",
        "2026-01-15 08:00+07",
        -5,
        0,
        "Delivery Note",
        &format!("DN-{suffix}"),
        &item,
        &warehouse,
        &company,
    )
    .await;
    insert_sle(
        &pool,
        &format!("SLE-B-{suffix}"),
        "2026-01-05",
        "2026-01-20 08:00+07",
        10,
        200,
        "Purchase Receipt",
        &format!("PR-B-{suffix}"),
        &item,
        &warehouse,
        &company,
    )
    .await;

    let pr_a = format!("PR-A-{suffix}");
    let pr_b = format!("PR-B-{suffix}");
    let dn = format!("DN-{suffix}");
    insert_gl(
        &pool,
        &format!("GL-A-DR-{suffix}"),
        "2026-01-10",
        &company,
        &inventory,
        Decimal::from(1000),
        Decimal::ZERO,
        "Purchase Receipt",
        &pr_a,
    )
    .await;
    insert_gl(
        &pool,
        &format!("GL-A-CR-{suffix}"),
        "2026-01-10",
        &company,
        &srnb,
        Decimal::ZERO,
        Decimal::from(1000),
        "Purchase Receipt",
        &pr_a,
    )
    .await;
    insert_gl(
        &pool,
        &format!("GL-B-DR-{suffix}"),
        "2026-01-05",
        &company,
        &inventory,
        Decimal::from(2000),
        Decimal::ZERO,
        "Purchase Receipt",
        &pr_b,
    )
    .await;
    insert_gl(
        &pool,
        &format!("GL-B-CR-{suffix}"),
        "2026-01-05",
        &company,
        &srnb,
        Decimal::ZERO,
        Decimal::from(2000),
        "Purchase Receipt",
        &pr_b,
    )
    .await;
    insert_gl(
        &pool,
        &format!("GL-ISS-DR-{suffix}"),
        "2026-01-15",
        &company,
        &cogs,
        Decimal::from(500),
        Decimal::ZERO,
        "Delivery Note",
        &dn,
    )
    .await;
    insert_gl(
        &pool,
        &format!("GL-ISS-CR-{suffix}"),
        "2026-01-15",
        &company,
        &inventory,
        Decimal::ZERO,
        Decimal::from(500),
        "Delivery Note",
        &dn,
    )
    .await;

    sqlx::query(
        "INSERT INTO doc_repost_item_valuation \
            (name, company, item_code, warehouse, posting_date, posting_time, status, based_on, \
             voucher_type, voucher_no, creation) \
         VALUES ($1, $2, $3, $4, '2026-01-20'::date, '08:00'::time, 'Queued', \
                 'Item and Warehouse', 'Stock Reconciliation', $5, NOW())",
    )
    .bind(&queue)
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .bind(format!("SR-{suffix}"))
    .execute(&pool)
    .await
    .unwrap();

    let worker = RepostItemValuationWorker::new(pool.clone());
    let pending_before = worker.pending_count().await.unwrap();
    assert!(pending_before >= 1);

    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).expect("load specs"));
    let state = countimo_server::AppState::new(pool.clone(), registry);
    let principal = AuthPrincipal {
        auth_account_id: format!("acc-{suffix}"),
        user_id: format!("user-{suffix}@example.id"),
        username: "repost-tester".to_owned(),
        tier: UserTier::Tier1AdminOps,
        device_id: format!("dev-{suffix}"),
        session_id: format!("sess-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.clone()],
        ai_policy: AiAccountPolicy::default(),
    };
    let Json(listed) = countimo_server::repost_worker::list_queue(
        axum::extract::State(state),
        ApiV1Principal(principal.clone()),
    )
    .await
    .unwrap();
    let items = listed["items"].as_array().unwrap();
    assert!(items.iter().any(|item| item["name"] == queue.as_str()));
    assert!(
        items
            .iter()
            .all(|item| item["company"].as_str() == Some(company.as_str()))
    );

    let processed = worker.drain_once(10).await.unwrap();
    assert!(processed >= 1);

    let status: String =
        sqlx::query_scalar("SELECT status FROM doc_repost_item_valuation WHERE name = $1")
            .bind(&queue)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, "Completed");

    let rows = sqlx::query(
        "SELECT account, debit, credit FROM doc_gl_entry \
         WHERE voucher_type = 'Repost Item Valuation' AND voucher_no = $1 ORDER BY account",
    )
    .bind(&queue)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2, "delta harus Dr HPP + Cr Persediaan");

    let mut debit = Decimal::ZERO;
    let mut credit = Decimal::ZERO;
    for row in &rows {
        debit += row.get::<Decimal, _>("debit");
        credit += row.get::<Decimal, _>("credit");
    }
    assert_eq!(debit, credit);
    assert_eq!(debit, Decimal::from(500));

    let cogs_row = rows
        .iter()
        .find(|row| row.get::<String, _>("account") == cogs)
        .expect("baris HPP");
    assert_eq!(cogs_row.get::<Decimal, _>("debit"), Decimal::from(500));
    let inventory_row = rows
        .iter()
        .find(|row| row.get::<String, _>("account") == inventory)
        .expect("baris Persediaan");
    assert_eq!(
        inventory_row.get::<Decimal, _>("credit"),
        Decimal::from(500)
    );

    let history: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_type <> 'Repost Item Valuation'",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(history, 6, "GL historis tidak boleh dihapus/diubah");

    assert!(worker.pending_count().await.unwrap() < pending_before);
}

#[tokio::test]
async fn spawned_repost_worker_continues_past_failed_row_and_drains_automatically() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let bad_company = format!("PT Repost Gagal {suffix}");
    let ok_company = format!("PT Repost Sukses {suffix}");
    let bad_queue = format!("RIV-BAD-{suffix}");
    let ok_queue = format!("RIV-OK-{suffix}");

    // Bad company intentionally lacks GL stock accounts so process_queue_row fails when events exist
    sqlx::query(
        "INSERT INTO doc_company (name, company_name, default_currency, valuation_method, enable_perpetual_inventory) \
         VALUES ($1, $1, 'IDR', 'FIFO', TRUE), ($2, $2, 'IDR', 'FIFO', FALSE)",
    )
    .bind(&bad_company)
    .bind(&ok_company)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO doc_stock_ledger_entry \
            (name, posting_date, posting_time, company, item_code, warehouse, actual_qty, \
             incoming_rate, valuation_rate, qty_after_transaction, stock_value, \
             stock_value_difference, voucher_type, voucher_no, is_cancelled) \
         VALUES ($1, '2026-02-01'::date, '09:00'::time, $2, 'ITM-BAD', 'WH-BAD', 2, \
                 100, 100, 2, 200, 200, 'Purchase Receipt', 'PR-BAD', FALSE)",
    )
    .bind(format!("SLE-BAD-{suffix}"))
    .bind(&bad_company)
    .execute(&pool)
    .await
    .unwrap();

    // OK queue has 0 SLE events -> completes cleanly with 0 delta GL
    sqlx::query(
        "INSERT INTO doc_repost_item_valuation \
            (name, company, item_code, warehouse, posting_date, status, based_on, creation) \
         VALUES \
            ($1, $2, 'ITM-BAD', 'WH-BAD', '2026-02-02'::date, 'Queued', 'Item and Warehouse', NOW() - INTERVAL '1 second'), \
            ($3, $4, 'ITM-OK', 'WH-OK', '2026-02-02'::date, 'Queued', 'Item and Warehouse', NOW())",
    )
    .bind(&bad_queue)
    .bind(&bad_company)
    .bind(&ok_queue)
    .bind(&ok_company)
    .execute(&pool)
    .await
    .unwrap();

    let handle = RepostItemValuationWorker::new(pool.clone())
        .spawn_with_interval(std::time::Duration::from_millis(40));

    let mut finished = false;
    for _ in 0..40 {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        let ok_status: String =
            sqlx::query_scalar("SELECT status FROM doc_repost_item_valuation WHERE name = $1")
                .bind(&ok_queue)
                .fetch_one(&pool)
                .await
                .unwrap();
        if ok_status == "Completed" {
            finished = true;
            break;
        }
    }
    handle.abort();
    assert!(
        finished,
        "worker latar belakang wajib memproses antrean sehat meski ada baris Failed"
    );

    let bad_status: String =
        sqlx::query_scalar("SELECT status FROM doc_repost_item_valuation WHERE name = $1")
            .bind(&bad_queue)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(bad_status, "Failed");
}
