//! PG16 integration: interactive stock lifecycle + concurrent anti-oversell (TC-STK-02).

use chrono::NaiveDate;
use countimo_agent_core::DomainProvider;
use countimo_metadata::MetadataRegistry;
use countimo_server::lifecycle::{
    DocumentLifecycleEngine, amend_stored_document, cancel_stored_document, map_stock_payload,
    submit_stored_document,
};
use countimo_server::mappers_routes::{MapperRequest, map_document};
use countimo_stock::{
    DeliveryNoteVoucher, PurchaseReceiptVoucher, StockMovementLine, StockVoucherInput,
};
use countimo_types::{AiAccountPolicy, AuthPrincipal, Money, UserTier};
use rust_decimal::Decimal;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::path::Path;
use std::sync::Arc;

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
    let failure = result_a
        .as_ref()
        .err()
        .or_else(|| result_b.as_ref().err())
        .unwrap();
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

    // 5C: cancel the successful delivery -> Dual-Mark + symmetric GL + bin replay.
    let successful_no = if result_a.is_ok() {
        format!("DN-A-{suffix}")
    } else {
        format!("DN-B-{suffix}")
    };
    let cancelled = engine
        .cancel_stock(&principal, &company, "delivery_note", &successful_no)
        .await
        .unwrap();
    assert_eq!(cancelled.cancelled_sle, 1);
    assert_eq!(cancelled.reversed_gl, 2);

    let qty_after_cancel: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(qty_after_cancel, Decimal::from(6), "cancel memulihkan stok");

    let marked: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_stock_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = TRUE",
    )
    .bind(&company)
    .bind(&successful_no)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(marked, 1);

    let net_gl: (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit),0), COALESCE(SUM(credit),0) FROM doc_gl_entry \
         WHERE company = $1 AND against_voucher = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&successful_no)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(net_gl.0, net_gl.1, "jurnal pembalik harus seimbang");
}

#[tokio::test]
async fn stored_document_submit_and_cancel_transition_docstatus() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Doc {suffix}");
    let item = format!("DOC-ITEM-{suffix}");
    let warehouse = format!("DOC-WH-{suffix}");
    let suffix_str = suffix.to_string();
    seed_company_and_accounts(&pool, &company, &suffix_str).await;

    let principal = AuthPrincipal {
        auth_account_id: format!("acc-doc-{suffix}"),
        user_id: format!("doc-{suffix}@example.id"),
        username: "doc-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-doc-{suffix}"),
        session_id: format!("sess-doc-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.clone()],
        ai_policy: AiAccountPolicy::default(),
    };
    let engine = DocumentLifecycleEngine::new(pool.clone());
    engine
        .submit_stock(
            &principal,
            &company,
            &receipt(&format!("PR-DOC-{suffix}"), &item, &warehouse, 6),
        )
        .await
        .unwrap();

    let doc_name = format!("DN-DOC-{suffix}");
    sqlx::query(
        "INSERT INTO doc_delivery_note (name, company, posting_date, docstatus, set_warehouse) \
         VALUES ($1, $2, '2026-02-02'::date, 0, $3)",
    )
    .bind(&doc_name)
    .bind(&company)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_delivery_note_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, warehouse) \
         VALUES ($1, $2, 'Delivery Note', 'items', 1, $3, 2, 100, $4)",
    )
    .bind(format!("DNI-{suffix}"))
    .bind(&doc_name)
    .bind(&item)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();

    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let state = countimo_server::AppState::new(pool.clone(), registry);

    let outcome = submit_stored_document(&state, &principal, "delivery_note", &doc_name)
        .await
        .unwrap();
    assert_eq!(outcome.stock_ledger_entries, 1);
    let status: i16 = sqlx::query_scalar("SELECT docstatus FROM doc_delivery_note WHERE name = $1")
        .bind(&doc_name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, 1);
    let qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(qty, Decimal::from(4));

    let duplicate = submit_stored_document(&state, &principal, "delivery_note", &doc_name).await;
    assert!(matches!(
        duplicate.unwrap_err(),
        countimo_server::ServerError::Conflict(_)
    ));

    let cancelled = cancel_stored_document(&state, &principal, "delivery_note", &doc_name)
        .await
        .unwrap();
    assert_eq!(cancelled.cancelled_sle, 1);
    let status: i16 = sqlx::query_scalar("SELECT docstatus FROM doc_delivery_note WHERE name = $1")
        .bind(&doc_name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, 2);
    let qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(qty, Decimal::from(6));

    let amended = amend_stored_document(&state, &principal, "delivery_note", &doc_name)
        .await
        .unwrap();
    let new_name = amended["new_name"].as_str().unwrap().to_owned();
    let new_status: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_delivery_note WHERE name = $1")
            .bind(&new_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(new_status, 0);
    let new_items: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_delivery_note_item WHERE parent = $1")
            .bind(&new_name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(new_items, 1);
}

#[test]
fn payload_mapper_supports_erpnext_style_documents() {
    let payload: countimo_server::lifecycle::StockDocPayload =
        serde_json::from_value(serde_json::json!({
            "company": "PT Mapper",
            "posting_date": "2026-03-01",
            "items": [
                { "item_code": "ITEM-1", "qty": 3, "rate": 1500, "warehouse": "GUDANG" }
            ]
        }))
        .unwrap();
    let purchase = map_stock_payload("purchase_receipt", "PR-1", &payload).unwrap();
    let delivery = map_stock_payload("delivery_note", "DN-1", &payload).unwrap();
    match purchase {
        countimo_stock::StockVoucherInput::PurchaseReceipt(voucher) => {
            assert_eq!(voucher.lines[0].target_warehouse.as_deref(), Some("GUDANG"));
            assert_eq!(
                voucher.lines[0].incoming_rate.as_decimal(),
                Decimal::from(1500)
            );
        }
        other => panic!("unexpected {other:?}"),
    }
    match delivery {
        countimo_stock::StockVoucherInput::DeliveryNote(voucher) => {
            assert_eq!(voucher.lines[0].source_warehouse.as_deref(), Some("GUDANG"));
        }
        other => panic!("unexpected {other:?}"),
    }

    let stock_entry: countimo_server::lifecycle::StockDocPayload =
        serde_json::from_value(serde_json::json!({
            "company": "PT Mapper",
            "purpose": "Material Transfer",
            "items": [{ "item_code": "ITEM-1", "qty": 1, "s_warehouse": "A", "t_warehouse": "B" }]
        }))
        .unwrap();
    let mapped = map_stock_payload("stock_entry", "SE-1", &stock_entry).unwrap();
    assert_eq!(mapped.voucher_type(), "Stock Entry");
}

#[tokio::test]
async fn mapper_copies_sales_order_into_draft_delivery_note() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Mapper {suffix}");
    let source = format!("SO-{suffix}");
    sqlx::query(
        "INSERT INTO doc_sales_order             (name, company, customer, delivery_date, set_warehouse, docstatus, status)          VALUES ($1, $2, 'Pelanggan', '2026-06-01'::date, 'GUDANG', 1, 'To Deliver and Bill')",
    )
    .bind(&source)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_order_item             (name, parent, parenttype, parentfield, idx, item_code, qty, rate, warehouse, \
             stock_uom, uom, stock_qty)          VALUES ($1, $2, 'Sales Order', 'items', 1, 'ITEM-MAP', 3, 2000, 'GUDANG', 'Unit', \
                 'Unit', 3)",
    )
    .bind(format!("SOI-{suffix}"))
    .bind(&source)
    .execute(&pool)
    .await
    .unwrap();
    let principal = AuthPrincipal {
        auth_account_id: format!("acc-map-{suffix}"),
        user_id: format!("map-{suffix}@example.id"),
        username: "mapper".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-map-{suffix}"),
        session_id: format!("sess-map-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.clone()],
        ai_policy: AiAccountPolicy::default(),
    };
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let state = countimo_server::AppState::new(pool.clone(), registry);
    let result = map_document(
        &state,
        &principal,
        "make_delivery_note_from_sales_order",
        &MapperRequest {
            company: company.clone(),
            source_name: source.clone(),
        },
    )
    .await
    .unwrap();
    let target = result["target_name"].as_str().unwrap().to_owned();
    assert_eq!(result["items"], 1);
    let target_status: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_delivery_note WHERE name = $1")
            .bind(&target)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(target_status, 0);
    let target_items: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_delivery_note_item WHERE parent = $1")
            .bind(&target)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(target_items, 1);

    let provider = countimo_server::domain_provider::ServerDomainProvider::new(
        registry_for(&pool),
        pool.clone(),
    );
    let acted = provider
        .call_domain_action(
            &principal,
            "make_delivery_note_from_sales_order",
            serde_json::json!({ "company": company, "source_name": source }),
        )
        .await
        .unwrap();
    assert!(acted["target_name"].is_string());
}

fn registry_for(_pool: &PgPool) -> Arc<MetadataRegistry> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap())
}
