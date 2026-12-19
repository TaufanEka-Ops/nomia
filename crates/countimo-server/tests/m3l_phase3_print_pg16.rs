//! PG16 integration: Phase 3 operational print formats (preview + PDF).

use std::path::Path;
use std::sync::Arc;

use countimo_metadata::MetadataRegistry;
use countimo_server::print_routes::{RenderedPrint, render_document};
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use rust_decimal::Decimal;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(5)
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

fn principal(company: &str, suffix: &str) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-print3-{suffix}"),
        user_id: format!("print3-{suffix}@example.id"),
        username: "print3-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-print3-{suffix}"),
        session_id: format!("sess-print3-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn assert_print(
    state: &countimo_server::AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
    expected_title: &str,
    expected_item: &str,
) {
    match render_document(state, principal, slug, name, "preview")
        .await
        .unwrap_or_else(|err| panic!("preview {slug} gagal: {err}"))
    {
        RenderedPrint::Preview(html) => {
            assert!(html.contains(expected_title), "judul {slug} hilang");
            assert!(html.contains(expected_item), "item {slug} hilang");
        }
        _ => panic!("{slug} harus HTML preview"),
    }
    match render_document(state, principal, slug, name, "pdf")
        .await
        .unwrap_or_else(|err| panic!("pdf {slug} gagal: {err}"))
    {
        RenderedPrint::Pdf(bytes) => assert!(bytes.starts_with(b"%PDF")),
        _ => panic!("{slug} harus PDF"),
    }
}

#[tokio::test]
async fn phase3_print_formats_render_real_documents() {
    let pool = setup_pool().await;
    let suffix = unique_suffix();
    let company = format!("PT Cetak Fase3 {suffix}");
    let principal = principal(&company, &suffix);
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let state = countimo_server::AppState::new(pool.clone(), registry);

    // payment_entry
    let pay = format!("PE-{suffix}");
    sqlx::query(
        "INSERT INTO doc_payment_entry \
            (name, company, posting_date, party, party_name, paid_amount) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 250000)",
    )
    .bind(&pay)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "payment_entry",
        &pay,
        "Bukti Pembayaran",
        "Pembayaran",
    )
    .await;

    // journal_entry
    let je = format!("JE-{suffix}");
    sqlx::query(
        "INSERT INTO doc_journal_entry \
            (name, company, posting_date, voucher_type, total_debit, user_remark) \
         VALUES ($1, $2, '2026-12-01'::date, 'Journal Entry', 100000, 'Penyesuaian')",
    )
    .bind(&je)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_journal_entry_account \
            (name, parent, parenttype, parentfield, idx, account, debit, credit) \
         VALUES ($1, $2, 'Journal Entry', 'accounts', 1, 'Kas', 100000, 0)",
    )
    .bind(format!("JEA-{suffix}"))
    .bind(&je)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "journal_entry",
        &je,
        "Voucher Jurnal Umum",
        "Kas",
    )
    .await;

    // purchase_invoice
    let pi = format!("PI-{suffix}");
    sqlx::query(
        "INSERT INTO doc_purchase_invoice \
            (name, company, posting_date, supplier, supplier_name, grand_total) \
         VALUES ($1, $2, '2026-12-01'::date, 'SUP-1', 'PT Pemasok', 150000)",
    )
    .bind(&pi)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_invoice_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate) \
         VALUES ($1, $2, 'Purchase Invoice', 'items', 1, 'BAHAN-1', 2, 75000)",
    )
    .bind(format!("PII-{suffix}"))
    .bind(&pi)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "purchase_invoice",
        &pi,
        "Faktur Pembelian",
        "BAHAN-1",
    )
    .await;

    // sales_invoice (credit_note + statement_of_account)
    let si = format!("SI-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_sales_invoice \
            (name, company, posting_date, customer, customer_name, grand_total) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 300000)",
    )
    .bind(&si)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_invoice_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate) \
         VALUES ($1, $2, 'Sales Invoice', 'items', 1, 'PRODUK-1', 3, 100000)",
    )
    .bind(format!("SII-P3-{suffix}"))
    .bind(&si)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "credit_note",
        &si,
        "Nota Kredit",
        "PRODUK-1",
    )
    .await;
    assert_print(
        &state,
        &principal,
        "statement_of_account",
        &si,
        "Pernyataan Akun",
        "PRODUK-1",
    )
    .await;

    // sales_order
    let so = format!("SO-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_sales_order \
            (name, company, transaction_date, customer, customer_name, grand_total) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 200000)",
    )
    .bind(&so)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_order_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate) \
         VALUES ($1, $2, 'Sales Order', 'items', 1, 'SO-ITEM', 1, 200000)",
    )
    .bind(format!("SOI-{suffix}"))
    .bind(&so)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "sales_order",
        &so,
        "Pesanan Penjualan",
        "SO-ITEM",
    )
    .await;

    // quotation
    let quote = format!("QUO-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_quotation \
            (name, company, transaction_date, party_name, customer_name, grand_total) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 120000)",
    )
    .bind(&quote)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_quotation_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate) \
         VALUES ($1, $2, 'Quotation', 'items', 1, 'Q-ITEM', 1, 120000)",
    )
    .bind(format!("QI-{suffix}"))
    .bind(&quote)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "quotation",
        &quote,
        "Penawaran Harga",
        "Q-ITEM",
    )
    .await;

    // request_for_quotation
    let rfq = format!("RFQ-{suffix}");
    sqlx::query(
        "INSERT INTO doc_request_for_quotation (name, company, transaction_date, vendor) \
         VALUES ($1, $2, '2026-12-01'::date, 'SUP-1')",
    )
    .bind(&rfq)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_request_for_quotation_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty) \
         VALUES ($1, $2, 'Request for Quotation', 'items', 1, 'RFQ-ITEM', 5)",
    )
    .bind(format!("RFQI-{suffix}"))
    .bind(&rfq)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "request_for_quotation",
        &rfq,
        "Permintaan Penawaran",
        "RFQ-ITEM",
    )
    .await;

    // pick_list
    let pick = format!("PICK-{suffix}");
    sqlx::query(
        "INSERT INTO doc_pick_list (name, company, customer, customer_name) \
         VALUES ($1, $2, 'CUST-1', 'PT Pelanggan')",
    )
    .bind(&pick)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_pick_list_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, picked_qty) \
         VALUES ($1, $2, 'Pick List', 'locations', 1, 'PICK-ITEM', 4, 4)",
    )
    .bind(format!("PICKI-{suffix}"))
    .bind(&pick)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "pick_list",
        &pick,
        "Daftar Ambil Barang",
        "PICK-ITEM",
    )
    .await;

    // dunning + balance_confirmation
    let dunning = format!("DUN-{suffix}");
    sqlx::query(
        "INSERT INTO doc_dunning \
            (name, company, posting_date, customer, customer_name, grand_total) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan', 75000)",
    )
    .bind(&dunning)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "dunning",
        &dunning,
        "Surat Tagihan",
        "Tagihan",
    )
    .await;
    assert_print(
        &state,
        &principal,
        "balance_confirmation",
        &dunning,
        "Konfirmasi Saldo",
        "Konfirmasi Saldo",
    )
    .await;

    // subcontracting_order
    let sco = format!("SCO-{suffix}");
    sqlx::query(
        "INSERT INTO doc_subcontracting_order \
            (name, company, transaction_date, supplier, supplier_name, total) \
         VALUES ($1, $2, '2026-12-01'::date, 'SUP-MAKLON', 'CV Maklon', 400000)",
    )
    .bind(&sco)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_subcontracting_order_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate) \
         VALUES ($1, $2, 'Subcontracting Order', 'items', 1, 'FG-MAKLON', 2, 200000)",
    )
    .bind(format!("SCOI-{suffix}"))
    .bind(&sco)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "subcontracting_order",
        &sco,
        "Pesanan Maklon",
        "FG-MAKLON",
    )
    .await;

    // asset
    let asset = format!("AST-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_asset \
            (name, company, purchase_date, item_code, asset_name, total_asset_cost) \
         VALUES ($1, $2, '2026-12-01'::date, 'MESIN-1', 'Mesin Produksi', 5000000)",
    )
    .bind(&asset)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "asset",
        &asset,
        "Kartu Aset Tetap",
        "Aset Tetap",
    )
    .await;

    // timesheet
    let ts = format!("TS-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_timesheet \
            (name, company, start_date, parent_project, employee_name, total_costing_amount) \
         VALUES ($1, $2, '2026-12-01'::date, 'PROJ-1', 'Budi', 300000)",
    )
    .bind(&ts)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_timesheet_detail \
            (name, parent, parenttype, parentfield, idx, description, hours, costing_rate) \
         VALUES ($1, $2, 'Timesheet', 'time_logs', 1, 'Instalasi', 3, 100000)",
    )
    .bind(format!("TSD-{suffix}"))
    .bind(&ts)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "timesheet",
        &ts,
        "Lembar Jam Kerja",
        "Instalasi",
    )
    .await;

    // maintenance_visit + maintenance_schedule
    let mv = format!("MV-{suffix}");
    sqlx::query(
        "INSERT INTO doc_maintenance_visit \
            (name, company, mntc_date, customer, customer_name) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan')",
    )
    .bind(&mv)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "maintenance_visit",
        &mv,
        "Kunjungan Pemeliharaan",
        "Kunjungan Pemeliharaan",
    )
    .await;
    let ms = format!("MS-{suffix}");
    sqlx::query(
        "INSERT INTO doc_maintenance_schedule \
            (name, company, transaction_date, customer, customer_name) \
         VALUES ($1, $2, '2026-12-01'::date, 'CUST-1', 'PT Pelanggan')",
    )
    .bind(&ms)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state,
        &principal,
        "maintenance_schedule",
        &ms,
        "Kunjungan Pemeliharaan",
        "Jadwal Pemeliharaan",
    )
    .await;

    // contract
    let contract = format!("CTR-P3-{suffix}");
    sqlx::query(
        "INSERT INTO doc_contract (name, party_name, party_full_name, start_date) \
         VALUES ($1, 'CUST-1', 'PT Pelanggan', '2026-12-01'::date)",
    )
    .bind(&contract)
    .execute(&pool)
    .await
    .unwrap();
    assert_print(
        &state, &principal, "contract", &contract, "Kontrak", "Kontrak",
    )
    .await;

    let _ = Decimal::ZERO;
}
