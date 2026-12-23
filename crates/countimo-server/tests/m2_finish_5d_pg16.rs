//! PG16 integration: seeder, reports (trial balance), and CoreTax NSFP allocation (TC-TAX-01).

use std::path::Path;
use std::sync::Arc;

use countimo_metadata::MetadataRegistry;
use countimo_server::coretax_routes::{
    NsfpAllocateRequest, NsfpImportRequest, StoreBatchRequest, allocate_nsfp, import_nsfp,
    load_stored_batch, nsfp_status, store_batch,
};
use countimo_server::reports_routes::{
    RunReportRequest, accounts_aging, balance_sheet, cash_flow, profit_and_loss, trial_balance,
};
use countimo_server::setup_routes::seed_company;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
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

fn principal(company: &str, suffix: u128) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-5d-{suffix}"),
        user_id: format!("fin-{suffix}@example.id"),
        username: "fin-tester".to_owned(),
        tier: UserTier::Tier1AdminOps,
        device_id: format!("dev-5d-{suffix}"),
        session_id: format!("sess-5d-{suffix}"),
        roles: vec!["System Manager".to_owned(), "Accounts Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

#[tokio::test]
async fn seeder_reports_and_nsfp_concurrency_work() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT 5D {suffix}");
    let principal = principal(&company, suffix);
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let state = countimo_server::AppState::new(pool.clone(), registry);

    // Seeder.
    let seeded = seed_company(&state, &principal, &company).await.unwrap();
    assert_eq!(seeded["accounts"], 17);
    assert_eq!(seeded["stock_entry_types"], 13);
    assert_eq!(seeded["print_formats"], 8);
    assert_eq!(seeded["tax_templates"], 4);
    assert_eq!(seeded["knowledge_entries"], 3);
    let accounts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM doc_account WHERE company = $1")
        .bind(&company)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(accounts, 17);
    let stock_types: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM doc_stock_entry_type")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(stock_types >= 13);
    let formats: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM doc_print_format")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(formats >= 8);
    let taxes: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM doc_sales_taxes_and_charges_template WHERE company = $1)               + (SELECT COUNT(*) FROM doc_purchase_taxes_and_charges_template WHERE company = $1)",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(taxes, 4);
    let knowledge: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sys_knowledge_entry WHERE source_ref = 'seed-indonesia'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(knowledge >= 3);

    // Reports: balanced 1000 revenue + 400 expense.
    let cash = format!("{company} - Kas");
    let revenue = format!("{company} - Pendapatan Penjualan");
    let expense = format!("{company} - Beban Operasional");
    for (name, account, debit, credit) in [
        ("GL-CASH", cash.as_str(), 1000, 0),
        ("GL-REV", revenue.as_str(), 0, 1000),
        ("GL-EXP", expense.as_str(), 400, 0),
        ("GL-CASH2", cash.as_str(), 0, 400),
    ] {
        sqlx::query(
            "INSERT INTO doc_gl_entry \
                (name, posting_date, company, account, account_currency, voucher_type, \
                 voucher_no, transaction_currency, debit, credit, debit_in_account_currency, \
                 credit_in_account_currency, is_opening, is_advance, is_cancelled) \
             VALUES ($1, '2026-05-01'::date, $2, $3, 'IDR', 'Journal Entry', 'JE-5D', 'IDR', \
                     $4, $5, $4, $5, 'No', 'No', FALSE)",
        )
        .bind(format!("{name}-{suffix}"))
        .bind(&company)
        .bind(account)
        .bind(Decimal::from(debit))
        .bind(Decimal::from(credit))
        .execute(&pool)
        .await
        .unwrap();
    }
    let report = trial_balance(
        &state,
        &principal,
        &RunReportRequest {
            company: company.clone(),
            from_date: None,
            to_date: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(report["balanced"].as_bool(), Some(true));
    assert!(report["total_debit"].to_string().contains("1400"));
    assert!(report["total_credit"].to_string().contains("1400"));

    let pnl = profit_and_loss(
        &state,
        &principal,
        &RunReportRequest {
            company: company.clone(),
            from_date: None,
            to_date: None,
        },
    )
    .await
    .unwrap();
    assert!(pnl["net_profit"].to_string().contains("600"));
    let bs = balance_sheet(
        &state,
        &principal,
        &RunReportRequest {
            company: company.clone(),
            from_date: None,
            to_date: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(bs["balanced"].as_bool(), Some(true));
    let cash_report = cash_flow(
        &state,
        &principal,
        &RunReportRequest {
            company: company.clone(),
            from_date: None,
            to_date: None,
        },
    )
    .await
    .unwrap();
    assert!(cash_report["operating"].to_string().contains("600"));

    let receivable = format!("{company} - Piutang Usaha");
    sqlx::query(
        "INSERT INTO doc_gl_entry \
            (name, posting_date, company, account, account_currency, voucher_type, voucher_no, \
             party_type, party, transaction_currency, debit, credit, debit_in_account_currency, \
             credit_in_account_currency, is_opening, is_advance, is_cancelled) \
         VALUES ($1, '2026-05-01'::date, $2, $3, 'IDR', 'Sales Invoice', 'SINV-AGING', \
                 'Customer', 'Pelanggan A', 'IDR', 500, 0, 500, 0, 'No', 'No', FALSE)",
    )
    .bind(format!("GL-AR-{suffix}"))
    .bind(&company)
    .bind(&receivable)
    .execute(&pool)
    .await
    .unwrap();
    let aging = accounts_aging(
        &state,
        &principal,
        &RunReportRequest {
            company: company.clone(),
            from_date: None,
            to_date: None,
        },
    )
    .await
    .unwrap();
    assert!(aging["items"][0]["over_120"].to_string().contains("500"));

    // CoreTax NSFP: import one number, allocate concurrently (TC-TAX-01).
    let imported = import_nsfp(
        &state,
        &principal,
        &NsfpImportRequest {
            company: company.clone(),
            numbers: vec![format!("010000000000{suffix}")],
        },
    )
    .await
    .unwrap();
    assert_eq!(imported, 1);

    let request = NsfpAllocateRequest {
        company: company.clone(),
        count: 1,
        linked_si: Some("SINV-1".to_owned()),
    };
    let (first, second) = tokio::join!(
        allocate_nsfp(&state, &principal, &request),
        allocate_nsfp(&state, &principal, &request)
    );
    let total = first.unwrap().len() + second.unwrap().len();
    assert_eq!(total, 1, "satu NSFP tidak boleh dialokasikan dua kali");

    let status = nsfp_status(&state, &principal, &company).await.unwrap();
    assert_eq!(status["available"].as_i64(), Some(0));
    assert_eq!(status["used"].as_i64(), Some(1));
}

#[tokio::test]
async fn coretax_batch_validates_and_exports_xml_v1() {
    use countimo_coretax::{
        BuyerDocumentType, CoreTaxBatch, CoreTaxBatchInvoice, CoreTaxBatchLine, GoodsServiceOpt,
        TaxInvoiceOpt,
    };
    use countimo_types::TaxTransactionCode;
    let line = CoreTaxBatchLine {
        opt: GoodsServiceOpt::Goods,
        code: "000000".to_owned(),
        name: "Produk Contoh".to_owned(),
        unit_code: "UM.0018".to_owned(),
        price: Decimal::from(1_000_000),
        qty: Decimal::ONE,
        total_discount: Decimal::ZERO,
        tax_base: Decimal::from(1_000_000),
        other_tax_base: Decimal::new(91_666_667, 2),
        vat_rate: Decimal::from(12),
        vat: Decimal::new(11_000_000, 2),
        stlg_rate: Decimal::ZERO,
        stlg: Decimal::ZERO,
    };
    let batch = CoreTaxBatch {
        batch_id: "TAX-EXP-TEST".to_owned(),
        company: "PT Countimo Indonesia".to_owned(),
        seller_tin: "0123456789012345".to_owned(),
        invoices: vec![CoreTaxBatchInvoice {
            invoice_id: "SINV-TEST".to_owned(),
            tax_invoice_number: Some("0400260000000001".to_owned()),
            tax_invoice_date: chrono::NaiveDate::from_ymd_opt(2026, 12, 8).unwrap(),
            tax_invoice_opt: TaxInvoiceOpt::Normal,
            is_replacement: false,
            transaction_code: TaxTransactionCode::Code04,
            add_info: None,
            custom_doc: None,
            custom_doc_month_year: None,
            ref_desc: Some("SINV-TEST".to_owned()),
            facility_stamp: None,
            seller_idtku: "0123456789012345000000".to_owned(),
            buyer_tin: "9876543210987654".to_owned(),
            buyer_document: BuyerDocumentType::Tin,
            buyer_country: "IDN".to_owned(),
            buyer_document_number: None,
            buyer_name: "PT Pelanggan Nusantara".to_owned(),
            buyer_address: "Jl. Jenderal Sudirman Kav. 1".to_owned(),
            buyer_email: Some("pajak@pelanggan.co.id".to_owned()),
            buyer_idtku: Some("9876543210987654000000".to_owned()),
            coretax_status: None,
            active_exporter_batch: None,
            lines: vec![line],
            total_tax_base: Decimal::from(1_000_000),
            total_other_tax_base: Decimal::new(91_666_667, 2),
            total_vat_amount: Decimal::new(11_000_000, 2),
            total_stlg_amount: Decimal::ZERO,
        }],
    };
    let summary = countimo_server::coretax_routes::validate_batch_payload(&batch).unwrap();
    assert_eq!(summary["invoice_count"], 1);
    let exported = countimo_server::coretax_routes::export_batch_payload(&batch).unwrap();
    assert!(
        exported["xml"]
            .as_str()
            .unwrap()
            .contains("<TaxInvoiceBulk")
    );
    assert_eq!(exported["sha256"].as_str().unwrap().len(), 64);

    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let principal = principal(&batch.company, suffix);
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let state = countimo_server::AppState::new(pool.clone(), registry);
    let stored = store_batch(
        &state,
        &principal,
        &StoreBatchRequest {
            name: "BATCH-TEST".to_owned(),
            batch: batch.clone(),
        },
    )
    .await
    .unwrap();
    assert_eq!(stored["sha256"], exported["sha256"]);
    let loaded = load_stored_batch(&state, &principal, &batch.company, "BATCH-TEST")
        .await
        .unwrap();
    assert!(loaded["xml"].as_str().unwrap().contains("<TaxInvoiceBulk"));
}

#[tokio::test]
async fn tier3_stock_user_is_denied_403_on_financial_reports_coretax_seeder_and_logo_upload() {
    use countimo_server::ServerError;
    use countimo_server::print_routes::{LogoUploadRequest, upload_logo};
    use countimo_server::reports_routes::manufacturing_cost;

    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT I1 RBAC {suffix}");
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let state = countimo_server::AppState::new(pool, registry);

    let stock_user = AuthPrincipal {
        auth_account_id: format!("acc-stk-{suffix}"),
        user_id: format!("stk-{suffix}@example.id"),
        username: "stock-clerk".to_owned(),
        tier: UserTier::Tier3Staff,
        device_id: format!("dev-stk-{suffix}"),
        session_id: format!("sess-stk-{suffix}"),
        roles: vec!["Stock User".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.clone()],
        ai_policy: AiAccountPolicy::default(),
    };

    let rep_req = RunReportRequest {
        company: company.clone(),
        from_date: None,
        to_date: None,
    };
    assert!(matches!(
        profit_and_loss(&state, &stock_user, &rep_req).await,
        Err(ServerError::Forbidden(_))
    ));
    assert!(matches!(
        balance_sheet(&state, &stock_user, &rep_req).await,
        Err(ServerError::Forbidden(_))
    ));
    assert!(matches!(
        manufacturing_cost(&state, &stock_user, &rep_req).await,
        Err(ServerError::Forbidden(_))
    ));
    assert!(matches!(
        allocate_nsfp(
            &state,
            &stock_user,
            &NsfpAllocateRequest {
                company: company.clone(),
                count: 1,
                linked_si: None,
            }
        )
        .await,
        Err(ServerError::Forbidden(_))
    ));
    assert!(matches!(
        seed_company(&state, &stock_user, &company).await,
        Err(ServerError::Forbidden(_))
    ));
    assert!(matches!(
        upload_logo(
            &state,
            &stock_user,
            &LogoUploadRequest {
                company: company.clone(),
                filename: "logo.png".to_owned(),
                data_base64: "iVBORw0KGgo=".to_owned(),
            }
        )
        .await,
        Err(ServerError::Forbidden(_))
    ));
}

#[tokio::test]
async fn seeded_company_supports_uat_sales_invoice_submit_cancel_and_amend_without_line_income_account()
 {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT UAT Sejahtera {suffix}");
    let principal = principal(&company, suffix);
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let state = countimo_server::AppState::new(pool.clone(), registry);

    let seeded = seed_company(&state, &principal, &company).await.unwrap();
    assert_eq!(seeded["uoms"], 6);
    assert_eq!(seeded["warehouses"], 3);

    let (default_income, default_receivable): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT default_income_account, default_receivable_account FROM doc_company WHERE name = $1",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        default_income.as_deref(),
        Some(format!("{company} - Pendapatan Penjualan").as_str())
    );
    let debit_to = default_receivable.expect("default_receivable_account terisi");

    // Buat Sales Invoice seperti dari tabel ringkas Desktop (income_account baris item NULL, PPN 11%)
    let si_name = format!("SINV-UAT-{suffix}");
    let ppn_account = format!("{company} - PPN Keluaran");
    sqlx::query(
        "INSERT INTO doc_sales_invoice \
            (name, company, customer, customer_name, posting_date, debit_to, currency, \
             conversion_rate, selling_price_list, price_list_currency, plc_conversion_rate, \
             total, net_total, base_net_total, total_taxes_and_charges, grand_total, \
             base_grand_total, docstatus) \
         VALUES ($1, $2, 'Pelanggan Umum', 'Pelanggan Umum', '2026-12-20'::date, $3, 'IDR', \
                 1, 'Harga Jual Standar', 'IDR', 1, 105000, 105000, 105000, 11550, \
                 116550, 116550, 0)",
    )
    .bind(&si_name)
    .bind(&company)
    .bind(&debit_to)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO doc_sales_invoice_item \
            (name, parent, parenttype, parentfield, idx, item_code, item_name, qty, uom, \
             conversion_factor, rate, amount, base_rate, base_amount, income_account) \
         VALUES ($1, $2, 'Sales Invoice', 'items', 1, 'Kopi Bubuk 250g', 'Kopi Bubuk 250g', \
                 3, 'Pcs', 1, 35000, 105000, 35000, 105000, NULL)",
    )
    .bind(format!("{si_name}-ITM-1"))
    .bind(&si_name)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO doc_sales_taxes_and_charges \
            (name, parent, parenttype, parentfield, idx, charge_type, account_head, \
             description, rate, tax_amount, total) \
         VALUES ($1, $2, 'Sales Invoice', 'taxes', 1, 'On Net Total', $3, 'PPN 11%', \
                 11, 11550, 116550)",
    )
    .bind(format!("{si_name}-TAX-1"))
    .bind(&si_name)
    .bind(&ppn_account)
    .execute(&pool)
    .await
    .unwrap();

    let submitted = countimo_server::lifecycle::submit_generic_document(
        &state,
        &principal,
        "sales_invoice",
        &si_name,
    )
    .await
    .expect("submit Sales Invoice UAT wajib lulus memakai default_income_account");
    assert!(submitted.gl_entries >= 3);

    let cancelled = countimo_server::lifecycle::cancel_generic_document(
        &state,
        &principal,
        "sales_invoice",
        &si_name,
    )
    .await
    .expect("cancel Sales Invoice UAT wajib lulus");
    assert!(cancelled.reversed_gl >= 3);

    let amended = countimo_server::lifecycle::amend_stored_document(
        &state,
        &principal,
        "sales_invoice",
        &si_name,
    )
    .await
    .expect("amend Sales Invoice yang dibatalkan wajib lulus");
    let expected_amended_name = format!("{si_name}-1");
    assert_eq!(amended["new_name"], expected_amended_name);
    assert_eq!(amended["amended_from"], si_name);
    assert_eq!(amended["docstatus"], 0);

    let (copied_items, copied_taxes): (i64, i64) = sqlx::query_as(
        "SELECT \
            (SELECT COUNT(*) FROM doc_sales_invoice_item WHERE parent = $1), \
            (SELECT COUNT(*) FROM doc_sales_taxes_and_charges WHERE parent = $1)",
    )
    .bind(&expected_amended_name)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(copied_items, 1);
    assert_eq!(copied_taxes, 1);
}
