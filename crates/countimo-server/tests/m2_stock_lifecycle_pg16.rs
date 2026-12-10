//! PG16 integration: interactive stock lifecycle + concurrent anti-oversell (TC-STK-02).

use chrono::NaiveDate;
use countimo_server::lifecycle::DocumentLifecycleEngine;
use countimo_stock::{
    DeliveryNoteVoucher, PurchaseReceiptVoucher, StockMovementLine, StockVoucherInput,
};
use countimo_types::{AiAccountPolicy, AuthPrincipal, Money, UserTier};
use rust_decimal::Decimal;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("connect ke PostgreSQL 16");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
}

async fn seed_company_and_accounts(pool: &PgPool, company: &str, suffix: &str) {
    let inventory = format!("Persediaan {suffix}");
    let wip = format!("Barang Dalam Proses {suffix}");
    let cogs = format!("HPP {suffix}");
    let srnb = format!("SRNB {suffix}");
    let adjustment = format!("Penyesuaian {suffix}");
    sqlx::query(
        "INSERT INTO doc_company \
            (name, company_name, default_currency, valuation_method, \
             enable_perpetual_inventory, default_inventory_account, \
             stock_adjustment_account, stock_received_but_not_billed) \
         VALUES ($1, $1, 'IDR', 'FIFO', TRUE, $2, $3, $4)",
    )
    .bind(company)
    .bind(&inventory)
    .bind(&adjustment)
    .bind(&srnb)
    .execute(pool)
    .await
    .unwrap();
    for (name, root, kind) in [
        (&inventory, "Asset", "Stock"),
        (&wip, "Asset", "Stock"),
        (&cogs, "Expense", "Cost of Goods Sold"),
        (&srnb, "Liability", "Stock Received But Not Billed"),
        (&adjustment, "Expense", "Stock Adjustment"),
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
}

fn receipt(voucher_no: &str, item: &str, warehouse: &str, qty: i64) -> StockVoucherInput {
    let mut line = StockMovementLine::new(item, Decimal::from(qty));
    line.target_warehouse = Some(warehouse.to_owned());
    line.incoming_rate = Money::new(Decimal::from(100));
    StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
        voucher_no: voucher_no.to_owned(),
        posting_date: NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(),
        lines: vec![line],
    })
}

fn delivery(voucher_no: &str, item: &str, warehouse: &str, qty: i64) -> StockVoucherInput {
    let mut line = StockMovementLine::new(item, Decimal::from(qty));
    line.source_warehouse = Some(warehouse.to_owned());
    StockVoucherInput::DeliveryNote(DeliveryNoteVoucher {
        voucher_no: voucher_no.to_owned(),
        posting_date: NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(),
        lines: vec![line],
    })
}

#[tokio::test]
async fn concurrent_deliveries_never_oversell() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Oversell {suffix}");
    let item = format!("ITEM-{suffix}");
    let warehouse = format!("WH-{suffix}");
    let suffix_str = suffix.to_string();
    seed_company_and_accounts(&pool, &company, &suffix_str).await;

    let principal = AuthPrincipal {
        auth_account_id: format!("acc-{suffix}"),
        user_id: format!("user-{suffix}@example.id"),
        username: "stock-tester".to_owned(),
        tier: UserTier::Tier1AdminOps,
        device_id: format!("dev-{suffix}"),
        session_id: format!("sess-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.clone()],
        ai_policy: AiAccountPolicy::default(),
    };
    let engine = DocumentLifecycleEngine::new(pool.clone());

    let seeded = engine
        .submit_stock(
            &principal,
            &company,
            &receipt(&format!("PR-SEED-{suffix}"), &item, &warehouse, 6),
        )
        .await
        .unwrap();
    assert_eq!(seeded.stock_ledger_entries, 1);
    assert_eq!(seeded.gl_entries, 2);
    assert_eq!(seeded.repost_queued, 0);

    let dn_a = delivery(&format!("DN-A-{suffix}"), &item, &warehouse, 5);
    let dn_b = delivery(&format!("DN-B-{suffix}"), &item, &warehouse, 5);
    let (result_a, result_b) = tokio::join!(
        engine.submit_stock(&principal, &company, &dn_a),
        engine.submit_stock(&principal, &company, &dn_b)
    );
    let successes = usize::from(result_a.is_ok()) + usize::from(result_b.is_ok());
    assert_eq!(
        successes, 1,
        "hanya satu delivery 5 unit yang boleh lolos dari stok 6"
    );
    let failure = result_a.err().or_else(|| result_b.err()).unwrap();
    assert!(
        failure.to_string().contains("tidak mencukupi"),
        "unexpected error: {failure}"
    );

    let qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(qty, Decimal::from(1), "sisa stok harus 1 unit");

    let sle_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_stock_ledger_entry WHERE company = $1 AND item_code = $2",
    )
    .bind(&company)
    .bind(&item)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(sle_count, 2, "seed + tepat satu delivery");

    let gl_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry WHERE company = $1 AND voucher_type = 'Journal Entry' AND against_voucher LIKE 'DN-%'",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        gl_count, 2,
        "Dr HPP / Cr Persediaan untuk delivery yang lolos"
    );

    let balanced: (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND voucher_type = 'Journal Entry' AND against_voucher LIKE 'DN-%'",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(balanced.0, balanced.1);
    assert_eq!(balanced.0, Decimal::from(500));
}
