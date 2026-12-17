//! PG16 integration: POS Invoice end-to-end (payments -> GL balanced + SLE out + COGS) and
//! 58/80 mm receipt rendering from the print pipeline.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::NaiveDate;
use countimo_metadata::MetadataRegistry;
use countimo_server::lifecycle::DocumentLifecycleEngine;
use countimo_server::pos_routes::submit_pos_invoice;
use countimo_server::print_routes::{RenderedPrint, render_document_with_paper};
use countimo_stock::{PurchaseReceiptVoucher, StockMovementLine, StockVoucherInput};
use countimo_types::{AiAccountPolicy, AuthPrincipal, Money, UserTier};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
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
        .expect("connect ke PostgreSQL 16");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
}

/// Company + the chart of accounts used by stock and POS postings.
async fn seed_company_and_accounts(pool: &PgPool, company: &str, suffix: &str) {
    let inventory = format!("Persediaan {suffix}");
    let wip = format!("Barang Dalam Proses {suffix}");
    let cogs = format!("HPP {suffix}");
    let srnb = format!("SRNB {suffix}");
    let adjustment = format!("Penyesuaian {suffix}");
    let receivable = format!("Piutang {suffix}");
    let income = format!("Pendapatan {suffix}");
    let tax = format!("PPN Keluaran {suffix}");
    let cash = format!("Kas {suffix}");
    let card = format!("Bank {suffix}");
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
        (&receivable, "Asset", "Receivable"),
        (&income, "Income", "Income Account"),
        (&tax, "Liability", "Tax"),
        (&cash, "Asset", "Cash"),
        (&card, "Asset", "Bank"),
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

fn test_principal(company: &str, suffix: &str) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-pos-{suffix}"),
        user_id: format!("pos-{suffix}@example.id"),
        username: "pos-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-pos-{suffix}"),
        session_id: format!("sess-pos-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn seed_stock(
    pool: &PgPool,
    principal: &AuthPrincipal,
    company: &str,
    item: &str,
    warehouse: &str,
    qty: i64,
) {
    let engine = DocumentLifecycleEngine::new(pool.clone());
    let mut line = StockMovementLine::new(item, Decimal::from(qty));
    line.target_warehouse = Some(warehouse.to_owned());
    line.incoming_rate = Money::new(Decimal::from(100));
    engine
        .submit_stock(
            principal,
            company,
            &StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                voucher_no: format!("PR-POS-SEED-{item}"),
                posting_date: NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
                lines: vec![line],
            }),
        )
        .await
        .unwrap();
}

struct PosTaxFixture<'a> {
    name: &'a str,
    account_head: Option<&'a str>,
    charge_type: &'a str,
    rate: Decimal,
    tax_amount: Decimal,
    row_id: Option<&'a str>,
}

struct PosFixture<'a> {
    name: &'a str,
    company: &'a str,
    item: &'a str,
    warehouse: &'a str,
    income_account: &'a str,
    receivable: &'a str,
    cash: &'a str,
    /// Explicit `account_for_change_amount`; `None` exercises the fallback rules.
    change_account: Option<&'a str>,
    grand_total: Decimal,
    update_stock: bool,
    items: Vec<(i64, Decimal)>,
    payments: Vec<(&'a str, &'a str, Decimal)>,
    taxes: Vec<PosTaxFixture<'a>>,
}

/// Inserts a draft POS Invoice with items, taxes, and split payments.
async fn insert_pos_invoice(pool: &PgPool, fixture: PosFixture<'_>) {
    sqlx::query(
        "INSERT INTO doc_pos_invoice \
            (name, company, posting_date, customer, customer_name, currency, conversion_rate, \
             is_pos, update_stock, set_warehouse, grand_total, base_grand_total, debit_to, \
             cash_bank_account, account_for_change_amount, docstatus) \
         VALUES ($1, $2, '2026-05-02'::date, 'Pelanggan Umum', 'Pelanggan Umum', 'IDR', 1, \
             TRUE, $7, $3, $4, $4, $5, $6, $8, 0)",
    )
    .bind(fixture.name)
    .bind(fixture.company)
    .bind(fixture.warehouse)
    .bind(fixture.grand_total)
    .bind(fixture.receivable)
    .bind(fixture.cash)
    .bind(fixture.update_stock)
    .bind(fixture.change_account)
    .execute(pool)
    .await
    .unwrap();
    for (index, tax) in fixture.taxes.iter().enumerate() {
        sqlx::query(
            "INSERT INTO doc_sales_taxes_and_charges \
                (name, parent, parenttype, parentfield, idx, charge_type, account_head, rate, \
                 tax_amount, row_id, included_in_print_rate) \
             VALUES ($1, $2, 'POS Invoice', 'taxes', $3, $4, $5, $6, $7, $8, FALSE)",
        )
        .bind(tax.name)
        .bind(fixture.name)
        .bind(index as i32 + 1)
        .bind(tax.charge_type)
        .bind(tax.account_head)
        .bind(tax.rate)
        .bind(tax.tax_amount)
        .bind(tax.row_id)
        .execute(pool)
        .await
        .unwrap();
    }
    for (index, (qty, rate)) in fixture.items.iter().enumerate() {
        sqlx::query(
            "INSERT INTO doc_pos_invoice_item \
                (name, parent, parenttype, parentfield, idx, item_code, qty, rate, amount, \
                 income_account, warehouse, stock_qty, conversion_factor) \
             VALUES ($1, $2, 'POS Invoice', 'items', $3, $4, $5, $6, $7, $8, $9, $5, 1)",
        )
        .bind(format!("{}-ITEM-{index}", fixture.name))
        .bind(fixture.name)
        .bind(index as i32 + 1)
        .bind(fixture.item)
        .bind(Decimal::from(*qty))
        .bind(*rate)
        .bind(Decimal::from(*qty) * *rate)
        .bind(fixture.income_account)
        .bind(fixture.warehouse)
        .execute(pool)
        .await
        .unwrap();
    }
    for (index, (mode, account, amount)) in fixture.payments.iter().enumerate() {
        sqlx::query(
            "INSERT INTO doc_sales_invoice_payment \
                (name, parent, parenttype, parentfield, idx, mode_of_payment, account, amount, \
                 base_amount) \
             VALUES ($1, $2, 'POS Invoice', 'payments', $3, $4, $5, $6, $6)",
        )
        .bind(format!("{}-PAY-{index}", fixture.name))
        .bind(fixture.name)
        .bind(index as i32 + 1)
        .bind(mode)
        .bind(account)
        .bind(amount)
        .execute(pool)
        .await
        .unwrap();
    }
}

fn unique_suffix() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
        .to_string();
    nanos[nanos.len().saturating_sub(10)..].to_owned()
}

fn app_state(pool: &PgPool) -> countimo_server::AppState {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    countimo_server::AppState::new(pool.clone(), registry)
}

#[tokio::test]
async fn pos_invoice_submit_posts_balanced_gl_stock_and_prints_receipts() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS {suffix}");
    let item = format!("POS-ITEM-{suffix}");
    let warehouse = format!("POS-WH-{suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    seed_stock(&pool, &principal, &company, &item, &warehouse, 10).await;

    let name = format!("ACC-PSINV-{suffix}");
    let income = format!("Pendapatan {suffix}");
    let receivable = format!("Piutang {suffix}");
    let cash = format!("Kas {suffix}");
    let card = format!("Bank {suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &item,
            warehouse: &warehouse,
            income_account: &income,
            receivable: &receivable,
            cash: &cash,
            change_account: Some(&cash),
            grand_total: Decimal::from(300),
            update_stock: true,
            items: vec![(2, Decimal::from(150))],
            // Tunai 200 + kartu 150 = 350 tender, kembalian 50.
            payments: vec![
                ("Tunai", &cash, Decimal::from(200)),
                ("Kartu", &card, Decimal::from(150)),
            ],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    let outcome = submit_pos_invoice(&state, &principal, &name).await.unwrap();
    assert_eq!(outcome.grand_total, Decimal::from(300));
    assert_eq!(outcome.paid_amount, Decimal::from(350));
    assert_eq!(outcome.change_amount, Decimal::from(50));
    assert_eq!(outcome.stock_ledger_entries, 1);
    assert!(outcome.gl_entries > 0);

    let (docstatus, paid, change): (i16, Decimal, Decimal) = {
        let row = sqlx::query(
            "SELECT docstatus, paid_amount, change_amount FROM doc_pos_invoice WHERE name = $1",
        )
        .bind(&name)
        .fetch_one(&pool)
        .await
        .unwrap();
        (
            row.get("docstatus"),
            row.get("paid_amount"),
            row.get("change_amount"),
        )
    };
    assert_eq!(docstatus, 1, "POS Invoice harus tersubmit");
    assert_eq!(paid, Decimal::from(350));
    assert_eq!(change, Decimal::from(50));

    // Stock Ledger Entry keluar 2 unit dengan nilai 2 * 100 = 200.
    let sle = sqlx::query(
        "SELECT actual_qty, stock_value_difference FROM doc_stock_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&name)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(sle.len(), 1, "satu SLE keluar per item");
    assert_eq!(sle[0].get::<Decimal, _>("actual_qty"), Decimal::from(-2));
    assert_eq!(
        sle[0].get::<Decimal, _>("stock_value_difference"),
        Decimal::from(-200)
    );

    // GL seimbang (debit == kredit) dan COGS/persediaan dari engine valuasi.
    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, credit, "jurnal POS + COGS harus seimbang");

    let cogs = format!("HPP {suffix}");
    let inventory = format!("Persediaan {suffix}");
    let cogs_debit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND account = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&cogs)
    .fetch_one(&pool)
    .await
    .unwrap();
    let inventory_credit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND account = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&inventory)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(cogs_debit, Decimal::from(200));
    assert_eq!(inventory_credit, Decimal::from(200));

    // Pembayaran split: kas 200, bank 150, kembalian 50 (kredit kas).
    let cash_debit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit), 0) FROM doc_gl_entry WHERE company = $1 AND account = $2",
    )
    .bind(&company)
    .bind(&cash)
    .fetch_one(&pool)
    .await
    .unwrap();
    let card_debit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit), 0) FROM doc_gl_entry WHERE company = $1 AND account = $2",
    )
    .bind(&company)
    .bind(&card)
    .fetch_one(&pool)
    .await
    .unwrap();
    let change_credit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND account = $2 AND voucher_subtype = 'POS Change'",
    )
    .bind(&company)
    .bind(&cash)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(cash_debit, Decimal::from(200));
    assert_eq!(card_debit, Decimal::from(150));
    assert_eq!(change_credit, Decimal::from(50));

    // Struk 58 mm dan 80 mm dari dokumen yang sudah tersubmit.
    for (paper, expected_size) in [("58", "58mm 210mm"), ("80", "80mm 297mm")] {
        match render_document_with_paper(
            &state,
            &principal,
            "pos_invoice",
            &name,
            "preview",
            Some(paper),
        )
        .await
        .unwrap()
        {
            RenderedPrint::Preview(html) => {
                assert!(
                    html.contains(expected_size),
                    "preview {paper} mm harus memuat ukuran {expected_size}: {html}"
                );
                assert!(html.contains(&item), "struk harus memuat item");
            }
            _ => panic!("harus menghasilkan HTML"),
        }
        match render_document_with_paper(
            &state,
            &principal,
            "pos_invoice",
            &name,
            "pdf",
            Some(paper),
        )
        .await
        .unwrap()
        {
            RenderedPrint::Pdf(bytes) => {
                assert!(bytes.starts_with(b"%PDF"), "PDF {paper} mm harus valid");
                assert!(bytes.len() > 100);
            }
            _ => panic!("harus menghasilkan PDF"),
        }
    }
}

#[tokio::test]
async fn pos_invoice_underpayment_is_rejected_without_posting() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS Kurang {suffix}");
    let item = format!("POS-UNDER-{suffix}");
    let warehouse = format!("POS-UNDER-WH-{suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    seed_stock(&pool, &principal, &company, &item, &warehouse, 10).await;

    let name = format!("ACC-PSINV-UNDER-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &item,
            warehouse: &warehouse,
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &format!("Kas {suffix}"),
            change_account: Some(&format!("Kas {suffix}")),
            grand_total: Decimal::from(300),
            update_stock: true,
            items: vec![(2, Decimal::from(150))],
            payments: vec![("Tunai", &format!("Kas {suffix}"), Decimal::from(100))],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    let error = submit_pos_invoice(&state, &principal, &name)
        .await
        .unwrap_err();
    assert!(
        matches!(error, countimo_server::ServerError::Validation(_)),
        "unexpected error: {error}"
    );
    assert!(
        error.to_string().contains("kurang"),
        "pesan harus jelas: {error}"
    );

    let docstatus: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_pos_invoice WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 0, "dokumen tetap draft");
    let sle_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_stock_ledger_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(sle_count, 0, "tidak boleh ada SLE parsial");
    let gl_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(gl_count, 0, "tidak boleh ada GL parsial");
}

#[tokio::test]
async fn pos_invoice_duplicate_submit_is_rejected() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS Dobel {suffix}");
    let item = format!("POS-DUP-{suffix}");
    let warehouse = format!("POS-DUP-WH-{suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    seed_stock(&pool, &principal, &company, &item, &warehouse, 10).await;

    let name = format!("ACC-PSINV-DUP-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &item,
            warehouse: &warehouse,
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &format!("Kas {suffix}"),
            change_account: Some(&format!("Kas {suffix}")),
            grand_total: Decimal::from(150),
            update_stock: true,
            items: vec![(1, Decimal::from(150))],
            payments: vec![("Tunai", &format!("Kas {suffix}"), Decimal::from(150))],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    submit_pos_invoice(&state, &principal, &name).await.unwrap();
    let sle_before: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_stock_ledger_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    let gl_before: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();

    let duplicate = submit_pos_invoice(&state, &principal, &name).await;
    assert!(
        matches!(
            duplicate.unwrap_err(),
            countimo_server::ServerError::Conflict(_)
        ),
        "submit kedua harus ditolak"
    );

    let sle_after: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_stock_ledger_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    let gl_after: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_gl_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(sle_after, sle_before, "tidak ada SLE ganda");
    assert_eq!(gl_after, gl_before, "tidak ada GL ganda");
}

#[tokio::test]
async fn pos_invoice_pdf_get_alias_serves_58_and_80_mm() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS GET {suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    let cash = format!("Kas {suffix}");
    let name = format!("ACC-PSINV-GET-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &format!("POS-GET-{suffix}"),
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &cash,
            change_account: Some(&cash),
            grand_total: Decimal::from(150),
            update_stock: false,
            items: vec![(1, Decimal::from(150))],
            payments: vec![("Tunai", &cash, Decimal::from(150))],
            taxes: vec![],
        },
    )
    .await;
    sqlx::query("UPDATE doc_pos_invoice SET docstatus = 1 WHERE name = $1")
        .bind(&name)
        .execute(&pool)
        .await
        .unwrap();

    let app = countimo_server::build_app_with_state(app_state(&pool));
    for paper in ["58", "80"] {
        let mut request = Request::builder()
            .method("GET")
            .uri(format!(
                "/api/v1/print/pos_invoice/{name}/pdf?paper={paper}"
            ))
            .body(Body::empty())
            .unwrap();
        request.extensions_mut().insert(principal.clone());
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "GET pdf {paper} mm harus 200"
        );
        assert_eq!(
            response
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("application/pdf")
        );
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.starts_with(b"%PDF"));
    }
}

#[tokio::test]
async fn pos_invoice_without_stock_update_posts_no_sle_or_cogs() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS Tanpa Stok {suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    let cash = format!("Kas {suffix}");
    let name = format!("ACC-PSINV-NOSTK-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &format!("POS-NOSTK-{suffix}"),
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &cash,
            change_account: Some(&cash),
            grand_total: Decimal::from(150),
            update_stock: false,
            items: vec![(1, Decimal::from(150))],
            payments: vec![("Tunai", &cash, Decimal::from(150))],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    let outcome = submit_pos_invoice(&state, &principal, &name).await.unwrap();
    assert_eq!(outcome.stock_ledger_entries, 0);
    assert_eq!(outcome.change_amount, Decimal::ZERO);

    let sle_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_stock_ledger_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(sle_count, 0, "update_stock = false tidak boleh membuat SLE");

    let cogs = format!("HPP {suffix}");
    let cogs_debit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit), 0) FROM doc_gl_entry WHERE company = $1 AND account = $2",
    )
    .bind(&company)
    .bind(&cogs)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(cogs_debit, Decimal::ZERO, "tanpa stok tidak ada COGS");

    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, credit, "jurnal penjualan tetap seimbang");
    let cash_debit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit), 0) FROM doc_gl_entry WHERE company = $1 AND account = $2",
    )
    .bind(&company)
    .bind(&cash)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(cash_debit, Decimal::from(150));
}

#[tokio::test]
async fn pos_invoice_tax_chain_maps_previous_row_after_skipped_row() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS Pajak {suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    let cash = format!("Kas {suffix}");
    let tax = format!("PPN Keluaran {suffix}");
    let tax_skip = format!("TAX-TANPA-AKUN-{suffix}");
    let tax_ppn = format!("TAX-PPN-{suffix}");
    let tax_chain = format!("TAX-LANJUT-{suffix}");
    let name = format!("ACC-PSINV-TAX-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &format!("POS-TAX-{suffix}"),
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &cash,
            change_account: Some(&cash),
            // 100 net + 10 (10%) + 11 (10% of previous row total) = 121.
            grand_total: Decimal::from(121),
            update_stock: false,
            items: vec![(1, Decimal::from(100))],
            payments: vec![("Tunai", &cash, Decimal::from(121))],
            taxes: vec![
                // Baris tanpa akun: tidak diposting, tetapi tetap menempati posisi asli 1.
                PosTaxFixture {
                    name: &tax_skip,
                    account_head: None,
                    charge_type: "Actual",
                    rate: Decimal::ZERO,
                    tax_amount: Decimal::from(5),
                    row_id: None,
                },
                PosTaxFixture {
                    name: &tax_ppn,
                    account_head: Some(&tax),
                    charge_type: "On Net Total",
                    rate: Decimal::from(10),
                    tax_amount: Decimal::from(10),
                    row_id: None,
                },
                PosTaxFixture {
                    name: &tax_chain,
                    account_head: Some(&tax),
                    charge_type: "On Previous Row Total",
                    rate: Decimal::from(10),
                    tax_amount: Decimal::from(11),
                    // Merujuk baris asli ke-2 (TAX-PPN), bukan baris tanpa akun.
                    row_id: Some("2"),
                },
            ],
        },
    )
    .await;

    let state = app_state(&pool);
    submit_pos_invoice(&state, &principal, &name).await.unwrap();

    let (count, credit): (i64, Decimal) = sqlx::query_as(
        "SELECT COUNT(*), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND account = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&tax)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 2, "dua baris pajak berakun harus diposting");
    assert_eq!(credit, Decimal::from(21), "10 + 11 sesuai rantai pajak");

    let (debit, credit_total): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, credit_total);
}

#[tokio::test]
async fn pos_invoice_submit_rejects_company_outside_principal_scope() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let allowed_company = format!("PT POS Diizinkan {suffix}");
    let other_company = format!("PT POS Lain {suffix}");
    seed_company_and_accounts(&pool, &allowed_company, &suffix).await;
    seed_company_and_accounts(&pool, &other_company, &format!("{suffix}-lain")).await;
    let principal = test_principal(&allowed_company, &suffix);

    let name = format!("ACC-PSINV-SCOPE-{suffix}");
    let cash = format!("Kas {suffix}-lain");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &other_company,
            item: &format!("POS-SCOPE-{suffix}"),
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}-lain"),
            receivable: &format!("Piutang {suffix}-lain"),
            cash: &cash,
            change_account: Some(&cash),
            grand_total: Decimal::from(100),
            update_stock: false,
            items: vec![(1, Decimal::from(100))],
            payments: vec![("Tunai", &cash, Decimal::from(100))],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    let error = submit_pos_invoice(&state, &principal, &name)
        .await
        .unwrap_err();
    assert!(
        matches!(error, countimo_server::ServerError::Forbidden(_)),
        "unexpected error: {error}"
    );
    let docstatus: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_pos_invoice WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 0);
}

#[tokio::test]
async fn mixed_mode_change_requires_explicit_change_account() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS CHANGE {suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    let cash = format!("Kas {suffix}");
    let card = format!("Bank {suffix}");
    let name = format!("ACC-PSINV-CHANGE-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &format!("POS-CHANGE-ITEM-{suffix}"),
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &cash,
            change_account: None,
            grand_total: Decimal::from(300),
            update_stock: false,
            items: vec![(2, Decimal::from(150))],
            // Tunai 200 + kartu 150 = 350 tender, kembalian 50 tanpa akun eksplisit.
            payments: vec![
                ("Tunai", &cash, Decimal::from(200)),
                ("Kartu", &card, Decimal::from(150)),
            ],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    let error = submit_pos_invoice(&state, &principal, &name)
        .await
        .unwrap_err();
    assert!(
        matches!(error, countimo_server::ServerError::Validation(_)),
        "unexpected error: {error}"
    );
    assert!(
        error.to_string().contains("kembalian"),
        "pesan harus menyebut akun kembalian: {error}"
    );
    let docstatus: i16 =
        sqlx::query_scalar("SELECT docstatus FROM doc_pos_invoice WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(docstatus, 0, "dokumen tetap draft");
}

#[tokio::test]
async fn cash_only_change_uses_the_cash_payment_account() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS CASH {suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    let cash = format!("Kas {suffix}");
    sqlx::query(
        "INSERT INTO doc_mode_of_payment (name, mode_of_payment, type, enabled) \
         VALUES ('Tunai', 'Tunai', 'Cash', TRUE) ON CONFLICT (name) DO NOTHING",
    )
    .execute(&pool)
    .await
    .unwrap();

    let name = format!("ACC-PSINV-CASH-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &format!("POS-CASH-ITEM-{suffix}"),
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &cash,
            change_account: None,
            grand_total: Decimal::from(300),
            update_stock: false,
            items: vec![(2, Decimal::from(150))],
            payments: vec![("Tunai", &cash, Decimal::from(350))],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    let outcome = submit_pos_invoice(&state, &principal, &name).await.unwrap();
    assert_eq!(outcome.change_amount, Decimal::from(50));

    let change_account: String = sqlx::query_scalar(
        "SELECT account FROM doc_gl_entry \
         WHERE voucher_no = $1 AND voucher_subtype = 'POS Change' AND is_cancelled = FALSE",
    )
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(change_account, cash, "kembalian harus memakai akun tunai");
}

/// K1: the stored `grand_total` comes from the client payload. Submit must recompute the
/// authoritative total from items + taxes instead of trusting it, so an inflated value cannot
/// turn an underpaid sale into `Paid` with a negative receivable.
#[tokio::test]
async fn pos_invoice_submit_recomputes_grand_total_from_items() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS TOTAL {suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    let cash = format!("Kas {suffix}");
    let receivable = format!("Piutang {suffix}");
    let name = format!("ACC-PSINV-TOTAL-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &format!("POS-TOTAL-ITEM-{suffix}"),
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &receivable,
            cash: &cash,
            change_account: Some(&cash),
            // Client claims 1000 for 2 x 25 of goods and tenders 1000.
            grand_total: Decimal::from(1000),
            update_stock: false,
            items: vec![(2, Decimal::from(25))],
            payments: vec![("Tunai", &cash, Decimal::from(1000))],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    let outcome = submit_pos_invoice(&state, &principal, &name).await.unwrap();
    assert_eq!(outcome.grand_total, Decimal::from(50));
    assert_eq!(outcome.paid_amount, Decimal::from(1000));
    assert_eq!(outcome.change_amount, Decimal::from(950));

    let (stored_total, stored_base): (Decimal, Decimal) =
        sqlx::query_as("SELECT grand_total, base_grand_total FROM doc_pos_invoice WHERE name = $1")
            .bind(&name)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored_total, Decimal::from(50));
    assert_eq!(stored_base, Decimal::from(50));

    let receivable_credit: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND account = $2 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .bind(&receivable)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        receivable_credit,
        Decimal::from(50),
        "piutang harus sebesar total hasil hitung server"
    );

    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, credit, "jurnal POS harus seimbang");
}

/// K2: `update_stock = true` must not fail for non-stock items (services); they are skipped
/// when building the stock movement plan.
#[tokio::test]
async fn pos_invoice_update_stock_skips_non_stock_items() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS JASA {suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    let cash = format!("Kas {suffix}");
    let item = format!("POS-JASA-{suffix}");
    sqlx::query(
        "INSERT INTO doc_item (name, item_name, is_stock_item, is_sales_item) \
         VALUES ($1, $2, FALSE, TRUE)",
    )
    .bind(&item)
    .bind(&item)
    .execute(&pool)
    .await
    .unwrap();

    let name = format!("ACC-PSINV-JASA-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &item,
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &cash,
            change_account: Some(&cash),
            grand_total: Decimal::from(150),
            update_stock: true,
            items: vec![(1, Decimal::from(150))],
            payments: vec![("Tunai", &cash, Decimal::from(150))],
            taxes: vec![],
        },
    )
    .await;

    let state = app_state(&pool);
    let outcome = submit_pos_invoice(&state, &principal, &name).await.unwrap();
    assert_eq!(
        outcome.stock_ledger_entries, 0,
        "item jasa tidak boleh membuat SLE"
    );

    let sle_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_stock_ledger_entry WHERE company = $1 AND voucher_no = $2",
    )
    .bind(&company)
    .bind(&name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(sle_count, 0);
}

#[tokio::test]
async fn pos_invoice_honors_line_discount_and_syncs_net_and_tax_header_totals() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT POS DISC {suffix}");
    seed_company_and_accounts(&pool, &company, &suffix).await;
    let principal = test_principal(&company, &suffix);
    let cash = format!("Kas {suffix}");
    let tax_acc = format!("PPN Keluaran {suffix}");
    let tax_row_name = format!("POS-TAX-DISC-{suffix}");

    let name = format!("ACC-PSINV-DISC-{suffix}");
    insert_pos_invoice(
        &pool,
        PosFixture {
            name: &name,
            company: &company,
            item: &format!("POS-DISC-ITEM-{suffix}"),
            warehouse: "GUDANG",
            income_account: &format!("Pendapatan {suffix}"),
            receivable: &format!("Piutang {suffix}"),
            cash: &cash,
            change_account: Some(&cash),
            grand_total: Decimal::from(999_999),
            update_stock: false,
            // 2 units @ 55_000 = 110_000; apply 5_000 unit discount -> net 100_000 + 11% PPN = 111_000
            items: vec![(2, Decimal::from(55_000))],
            payments: vec![("Tunai", &cash, Decimal::from(111_000))],
            taxes: vec![PosTaxFixture {
                name: &tax_row_name,
                account_head: Some(&tax_acc),
                charge_type: "On Net Total",
                rate: Decimal::from(11),
                tax_amount: Decimal::ZERO,
                row_id: None,
            }],
        },
    )
    .await;
    sqlx::query("UPDATE doc_pos_invoice_item SET discount_amount = 5000 WHERE parent = $1")
        .bind(&name)
        .execute(&pool)
        .await
        .unwrap();

    let state = app_state(&pool);
    let outcome = submit_pos_invoice(&state, &principal, &name).await.unwrap();
    assert_eq!(outcome.grand_total, Decimal::from(111_000));

    let (total, net_total, tax_total, grand_total): (Decimal, Decimal, Decimal, Decimal) =
        sqlx::query_as(
            "SELECT total, net_total, total_taxes_and_charges, grand_total \
             FROM doc_pos_invoice WHERE name = $1",
        )
        .bind(&name)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(total, Decimal::from(100_000));
    assert_eq!(net_total, Decimal::from(100_000));
    assert_eq!(tax_total, Decimal::from(11_000));
    assert_eq!(grand_total, Decimal::from(111_000));
}
