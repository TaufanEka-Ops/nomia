//! PG16 integration: stock sub-flows (Task P1).
//!
//! Covers Material Request → Pick List and Pick List → Delivery Note draft
//! mappers, serial/batch tracking on Stock Entry, Stock Reconciliation and
//! Landed Cost Voucher submission through the real lifecycle path, and the
//! parallel anti-oversell invariant.

use std::path::Path;
use std::sync::Arc;

use chrono::NaiveDate;
use countimo_metadata::MetadataRegistry;
use countimo_server::ServerError;
use countimo_server::lifecycle::{DocumentLifecycleEngine, submit_stored_document};
use countimo_server::mappers_routes::{MapperRequest, map_document};
use countimo_stock::{StockMovementLine, StockVoucherInput};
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

fn state(pool: &PgPool) -> countimo_server::AppState {
    countimo_server::AppState::new(pool.clone(), registry())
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

fn principal(company: &str, suffix: u128) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-subflow-{suffix}"),
        user_id: format!("subflow-{suffix}@example.id"),
        username: "subflow-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-subflow-{suffix}"),
        session_id: format!("sess-subflow-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn seed_receipt(
    pool: &PgPool,
    company: &str,
    principal: &AuthPrincipal,
    voucher_no: &str,
    item: &str,
    warehouse: &str,
    qty: i64,
) {
    let mut line = StockMovementLine::new(item, Decimal::from(qty));
    line.target_warehouse = Some(warehouse.to_owned());
    line.incoming_rate = Money::new(Decimal::from(100));
    let voucher = StockVoucherInput::PurchaseReceipt(countimo_stock::PurchaseReceiptVoucher {
        voucher_no: voucher_no.to_owned(),
        posting_date: NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(),
        lines: vec![line],
    });
    DocumentLifecycleEngine::new(pool.clone())
        .submit_stock(principal, company, &voucher)
        .await
        .unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn insert_stock_entry(
    pool: &PgPool,
    company: &str,
    name: &str,
    purpose: &str,
    item: &str,
    qty: i64,
    s_warehouse: Option<&str>,
    t_warehouse: Option<&str>,
    serial_no: Option<&str>,
    batch_no: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO doc_stock_entry (name, company, purpose, posting_date, docstatus) \
         VALUES ($1, $2, $3, '2026-04-02'::date, 0)",
    )
    .bind(name)
    .bind(company)
    .bind(purpose)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_stock_entry_detail \
            (name, parent, parenttype, parentfield, idx, item_code, qty, basic_rate, \
             s_warehouse, t_warehouse, serial_no, batch_no, use_serial_batch_fields) \
         VALUES ($1, $2, 'Stock Entry', 'items', 1, $3, $4, 100, $5, $6, $7, $8, TRUE)",
    )
    .bind(format!("{name}-ITM-1"))
    .bind(name)
    .bind(item)
    .bind(qty)
    .bind(s_warehouse)
    .bind(t_warehouse)
    .bind(serial_no)
    .bind(batch_no)
    .execute(pool)
    .await
    .unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn insert_delivery_note(
    pool: &PgPool,
    company: &str,
    name: &str,
    item: &str,
    qty: i64,
    warehouse: &str,
    batch_no: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO doc_delivery_note (name, company, posting_date, docstatus, set_warehouse) \
         VALUES ($1, $2, '2026-04-02'::date, 0, $3)",
    )
    .bind(name)
    .bind(company)
    .bind(warehouse)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_delivery_note_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, warehouse, batch_no) \
         VALUES ($1, $2, 'Delivery Note', 'items', 1, $3, $4, 100, $5, $6)",
    )
    .bind(format!("{name}-ITM-1"))
    .bind(name)
    .bind(item)
    .bind(qty)
    .bind(warehouse)
    .bind(batch_no)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_material_request(
    pool: &PgPool,
    company: &str,
    name: &str,
    item: &str,
    qty: i64,
    warehouse: &str,
) {
    sqlx::query(
        "INSERT INTO doc_material_request \
            (name, company, customer, transaction_date, set_warehouse, docstatus, status) \
         VALUES ($1, $2, 'Pelanggan Uji', '2026-04-01'::date, $3, 1, 'Pending')",
    )
    .bind(name)
    .bind(company)
    .bind(warehouse)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_material_request_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, warehouse, \
             stock_uom, uom, stock_qty) \
         VALUES ($1, $2, 'Material Request', 'items', 1, $3, $4, 100, $5, 'Unit', 'Unit', $4)",
    )
    .bind(format!("{name}-ITM-1"))
    .bind(name)
    .bind(item)
    .bind(qty)
    .bind(warehouse)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn material_request_maps_to_pick_list_then_delivery_note_draft() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Alur {suffix}");
    let item = format!("ALUR-ITEM-{suffix}");
    let warehouse = format!("ALUR-WH-{suffix}");
    let request = format!("MR-{suffix}");
    let principal = principal(&company, suffix);
    let state = state(&pool);

    insert_material_request(&pool, &company, &request, &item, 4, &warehouse).await;

    let pick = map_document(
        &state,
        &principal,
        "make_pick_list_from_material_request",
        &MapperRequest {
            company: company.clone(),
            source_name: request.clone(),
        },
    )
    .await
    .expect("mapper MR -> Pick List harus tersedia");
    let pick_name = pick["target_name"].as_str().unwrap().to_owned();
    assert_eq!(pick["items"], 1);
    let (material_request, customer, parent_warehouse, docstatus): (
        Option<String>,
        Option<String>,
        Option<String>,
        i16,
    ) = sqlx::query_as(
        "SELECT material_request, customer, parent_warehouse, docstatus \
         FROM doc_pick_list WHERE name = $1",
    )
    .bind(&pick_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(material_request.as_deref(), Some(request.as_str()));
    assert_eq!(customer.as_deref(), Some("Pelanggan Uji"));
    assert_eq!(parent_warehouse.as_deref(), Some(warehouse.as_str()));
    assert_eq!(docstatus, 0, "Pick List hasil mapper masih draft");

    let pick_item: (String, Decimal, Option<String>) = sqlx::query_as(
        "SELECT item_code, qty, warehouse FROM doc_pick_list_item WHERE parent = $1",
    )
    .bind(&pick_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(pick_item.0, item);
    assert_eq!(pick_item.1, Decimal::from(4));
    assert_eq!(pick_item.2.as_deref(), Some(warehouse.as_str()));
    let linked_item: Option<String> = sqlx::query_scalar(
        "SELECT material_request_item FROM doc_pick_list_item WHERE parent = $1",
    )
    .bind(&pick_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        linked_item.as_deref(),
        Some(format!("{request}-ITM-1").as_str()),
        "baris Pick List harus menautkan baris Material Request"
    );

    let delivery = map_document(
        &state,
        &principal,
        "make_delivery_note_from_pick_list",
        &MapperRequest {
            company: company.clone(),
            source_name: pick_name.clone(),
        },
    )
    .await
    .expect("mapper Pick List -> Delivery Note harus tersedia");
    let delivery_name = delivery["target_name"].as_str().unwrap().to_owned();
    let (dn_customer, dn_warehouse, dn_status): (Option<String>, Option<String>, i16) =
        sqlx::query_as(
            "SELECT customer, set_warehouse, docstatus FROM doc_delivery_note WHERE name = $1",
        )
        .bind(&delivery_name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(dn_customer.as_deref(), Some("Pelanggan Uji"));
    assert_eq!(dn_warehouse.as_deref(), Some(warehouse.as_str()));
    assert_eq!(dn_status, 0);
    let dn_item: (String, Decimal, Option<String>) = sqlx::query_as(
        "SELECT item_code, qty, warehouse FROM doc_delivery_note_item WHERE parent = $1",
    )
    .bind(&delivery_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(dn_item.0, item);
    assert_eq!(dn_item.1, Decimal::from(4));
    assert_eq!(dn_item.2.as_deref(), Some(warehouse.as_str()));
}

#[tokio::test]
async fn serial_stock_entry_creates_sle_per_serial_and_rejects_duplicates() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Serial {suffix}");
    let item = format!("SERIAL-ITEM-{suffix}");
    let warehouse = format!("SERIAL-WH-{suffix}");
    let suffix_str = suffix.to_string();
    seed_company_and_accounts(&pool, &company, &suffix_str).await;
    let principal = principal(&company, suffix);
    let state = state(&pool);

    let entry = format!("SE-SERIAL-{suffix}");
    insert_stock_entry(
        &pool,
        &company,
        &entry,
        "Material Receipt",
        &item,
        2,
        None,
        Some(&warehouse),
        Some("SN-A\nSN-B"),
        None,
    )
    .await;

    let outcome = submit_stored_document(&state, &principal, "stock_entry", &entry)
        .await
        .unwrap();
    assert_eq!(
        outcome.stock_ledger_entries, 2,
        "dua serial harus menjadi dua SLE"
    );
    let serials: Vec<String> = sqlx::query_scalar(
        "SELECT serial_no FROM doc_stock_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 ORDER BY serial_no",
    )
    .bind(&company)
    .bind(&entry)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(serials, vec!["SN-A".to_owned(), "SN-B".to_owned()]);
    let qty: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item)
    .bind(&warehouse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(qty, Decimal::from(2));

    // A serial that already has an active ledger row cannot be received again.
    let duplicate = format!("SE-SERIAL-DUP-{suffix}");
    insert_stock_entry(
        &pool,
        &company,
        &duplicate,
        "Material Receipt",
        &item,
        1,
        None,
        Some(&warehouse),
        Some("SN-A"),
        None,
    )
    .await;
    let err = submit_stored_document(&state, &principal, "stock_entry", &duplicate)
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("serial"),
        "unexpected error: {err}"
    );

    // Duplicate serials inside one voucher are rejected before any posting.
    let in_voucher = format!("SE-SERIAL-DUP2-{suffix}");
    insert_stock_entry(
        &pool,
        &company,
        &in_voucher,
        "Material Receipt",
        &item,
        2,
        None,
        Some(&warehouse),
        Some("SN-C,SN-C"),
        None,
    )
    .await;
    let err = submit_stored_document(&state, &principal, "stock_entry", &in_voucher)
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("duplikat"),
        "unexpected error: {err}"
    );
}

#[tokio::test]
async fn batch_delivery_cannot_exceed_batch_ledger_quantity() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Batch {suffix}");
    let item = format!("BATCH-ITEM-{suffix}");
    let warehouse = format!("BATCH-WH-{suffix}");
    let suffix_str = suffix.to_string();
    seed_company_and_accounts(&pool, &company, &suffix_str).await;
    let principal = principal(&company, suffix);
    let state = state(&pool);

    let batch_receipt = format!("SE-BATCH-{suffix}");
    insert_stock_entry(
        &pool,
        &company,
        &batch_receipt,
        "Material Receipt",
        &item,
        5,
        None,
        Some(&warehouse),
        None,
        Some("BATCH-01"),
    )
    .await;
    submit_stored_document(&state, &principal, "stock_entry", &batch_receipt)
        .await
        .unwrap();
    seed_receipt(
        &pool,
        &company,
        &principal,
        &format!("PR-EXTRA-{suffix}"),
        &item,
        &warehouse,
        10,
    )
    .await;

    let first = format!("DN-BATCH-1-{suffix}");
    insert_delivery_note(
        &pool,
        &company,
        &first,
        &item,
        3,
        &warehouse,
        Some("BATCH-01"),
    )
    .await;
    submit_stored_document(&state, &principal, "delivery_note", &first)
        .await
        .unwrap();

    let second = format!("DN-BATCH-2-{suffix}");
    insert_delivery_note(
        &pool,
        &company,
        &second,
        &item,
        3,
        &warehouse,
        Some("BATCH-01"),
    )
    .await;
    let err = submit_stored_document(&state, &principal, "delivery_note", &second)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("batch"), "unexpected error: {err}");
}

#[tokio::test]
async fn stock_reconciliation_submits_through_lifecycle() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Opname {suffix}");
    let item = format!("OPNAME-ITEM-{suffix}");
    let warehouse = format!("OPNAME-WH-{suffix}");
    let suffix_str = suffix.to_string();
    seed_company_and_accounts(&pool, &company, &suffix_str).await;
    let principal = principal(&company, suffix);
    let state = state(&pool);
    seed_receipt(
        &pool,
        &company,
        &principal,
        &format!("PR-OPNAME-{suffix}"),
        &item,
        &warehouse,
        10,
    )
    .await;

    let name = format!("RECO-{suffix}");
    sqlx::query(
        "INSERT INTO doc_stock_reconciliation \
            (name, company, posting_date, docstatus, purpose) \
         VALUES ($1, $2, '2026-04-03'::date, 0, 'Stock Reconciliation')",
    )
    .bind(&name)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_stock_reconciliation_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, valuation_rate, warehouse) \
         VALUES ($1, $2, 'Stock Reconciliation', 'items', 1, $3, 8, 100, $4)",
    )
    .bind(format!("{name}-ITM-1"))
    .bind(&name)
    .bind(&item)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();

    let outcome = submit_stored_document(&state, &principal, "stock_reconciliation", &name)
        .await
        .unwrap();
    assert_eq!(outcome.stock_ledger_entries, 1);
    assert_eq!(outcome.gl_entries, 2);
    let status: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_stock_reconciliation WHERE name = $1")
            .bind(&name)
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
    assert_eq!(qty, Decimal::from(8));
    let (actual, diff): (Decimal, Decimal) = sqlx::query_as(
        "SELECT actual_qty, stock_value_difference FROM doc_stock_ledger_entry \
         WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(actual, Decimal::from(-2));
    assert_eq!(diff, Decimal::from(-200));
    let balanced: (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND against_voucher = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(balanced.0, balanced.1);
    assert_eq!(balanced.0, Decimal::from(200));
}

#[tokio::test]
async fn landed_cost_submits_through_lifecycle_and_capitalizes_inventory() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Landed {suffix}");
    let item = format!("LANDED-ITEM-{suffix}");
    let warehouse = format!("LANDED-WH-{suffix}");
    let suffix_str = suffix.to_string();
    seed_company_and_accounts(&pool, &company, &suffix_str).await;
    let principal = principal(&company, suffix);
    let state = state(&pool);
    let receipt = format!("PR-LANDED-{suffix}");
    seed_receipt(&pool, &company, &principal, &receipt, &item, &warehouse, 10).await;

    // Resolve the allocation warehouse through the referenced receipt row.
    sqlx::query(
        "INSERT INTO doc_purchase_receipt (name, company, posting_date, docstatus, set_warehouse) \
         VALUES ($1, $2, '2026-04-01'::date, 1, $3)",
    )
    .bind(&receipt)
    .bind(&company)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    let receipt_item = format!("{receipt}-ITM-1");
    sqlx::query(
        "INSERT INTO doc_purchase_receipt_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, warehouse) \
         VALUES ($1, $2, 'Purchase Receipt', 'items', 1, $3, 10, 100, $4)",
    )
    .bind(&receipt_item)
    .bind(&receipt)
    .bind(&item)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();

    let name = format!("LCV-{suffix}");
    sqlx::query(
        "INSERT INTO doc_landed_cost_voucher \
            (name, company, posting_date, docstatus, distribute_charges_based_on) \
         VALUES ($1, $2, '2026-04-03'::date, 0, 'Qty')",
    )
    .bind(&name)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_landed_cost_item \
            (name, parent, parenttype, parentfield, idx, item_code, amount, purchase_receipt_item) \
         VALUES ($1, $2, 'Landed Cost Voucher', 'items', 1, $3, 500, $4)",
    )
    .bind(format!("{name}-ITM-1"))
    .bind(&name)
    .bind(&item)
    .bind(&receipt_item)
    .execute(&pool)
    .await
    .unwrap();

    let outcome = submit_stored_document(&state, &principal, "landed_cost_voucher", &name)
        .await
        .unwrap();
    assert_eq!(outcome.stock_ledger_entries, 1);
    assert_eq!(outcome.gl_entries, 2);
    let status: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_landed_cost_voucher WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, 1);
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
    assert_eq!(
        qty,
        Decimal::from(10),
        "landed cost tidak mengubah quantity"
    );
    assert_eq!(value, Decimal::from(1500), "biaya 500 dikapitalisasi");
    let actual: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_stock_ledger_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(actual, Decimal::ZERO);
    let balanced: (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND against_voucher = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(balanced.0, balanced.1);
    assert_eq!(balanced.0, Decimal::from(500));
}

#[tokio::test]
async fn concurrent_delivery_notes_from_pick_lists_never_oversell() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Pick {suffix}");
    let item = format!("PICK-ITEM-{suffix}");
    let warehouse = format!("PICK-WH-{suffix}");
    let suffix_str = suffix.to_string();
    seed_company_and_accounts(&pool, &company, &suffix_str).await;
    let principal = principal(&company, suffix);
    let state = state(&pool);
    seed_receipt(
        &pool,
        &company,
        &principal,
        &format!("PR-PICK-{suffix}"),
        &item,
        &warehouse,
        6,
    )
    .await;

    let mut deliveries = Vec::new();
    for label in ["A", "B"] {
        let request = format!("MR-PICK-{label}-{suffix}");
        insert_material_request(&pool, &company, &request, &item, 5, &warehouse).await;
        let pick = map_document(
            &state,
            &principal,
            "make_pick_list_from_material_request",
            &MapperRequest {
                company: company.clone(),
                source_name: request,
            },
        )
        .await
        .unwrap();
        let pick_name = pick["target_name"].as_str().unwrap().to_owned();
        // Pick List submission only reserves/records picking; stock leaves on Delivery Note.
        sqlx::query("UPDATE doc_pick_list SET docstatus = 1 WHERE name = $1")
            .bind(&pick_name)
            .execute(&pool)
            .await
            .unwrap();
        let delivery = map_document(
            &state,
            &principal,
            "make_delivery_note_from_pick_list",
            &MapperRequest {
                company: company.clone(),
                source_name: pick_name,
            },
        )
        .await
        .unwrap();
        deliveries.push(delivery["target_name"].as_str().unwrap().to_owned());
    }

    let (first, second) = tokio::join!(
        submit_stored_document(&state, &principal, "delivery_note", &deliveries[0]),
        submit_stored_document(&state, &principal, "delivery_note", &deliveries[1])
    );
    let successes = usize::from(first.is_ok()) + usize::from(second.is_ok());
    assert_eq!(
        successes, 1,
        "hanya satu Surat Jalan 5 unit yang boleh lolos"
    );
    let failure = first
        .as_ref()
        .err()
        .or_else(|| second.as_ref().err())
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
}

#[tokio::test]
async fn unknown_stock_subflow_slug_is_rejected() {
    let pool = setup_pool().await;
    let company = format!("PT Unknown {}", std::process::id());
    let principal = principal(&company, 1);
    let state = state(&pool);
    let err = submit_stored_document(&state, &principal, "pick_list", "PL-1")
        .await
        .unwrap_err();
    assert!(matches!(err, ServerError::Validation(_)));
}
