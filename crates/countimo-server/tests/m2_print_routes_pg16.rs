//! PG16 integration: print routes (PDF/HTML preview + RLS logo asset).

use std::path::Path;
use std::sync::Arc;

use base64::Engine;
use countimo_metadata::MetadataRegistry;
use countimo_server::print_routes::{
    LogoUploadRequest, RenderedPrint, load_logo, render_document, upload_logo,
};
use countimo_types::{AiAccountPolicy, AuthPrincipal, PaperSize, UserTier};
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

const ONE_PX_PNG_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

#[tokio::test]
async fn print_preview_pdf_and_logo_asset_work() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Print {suffix}");
    let doc_name = format!("DN-PRINT-{suffix}");
    sqlx::query(
        "INSERT INTO doc_delivery_note (name, company, posting_date, docstatus, set_warehouse) \
         VALUES ($1, $2, '2026-04-01'::date, 0, 'GUDANG')",
    )
    .bind(&doc_name)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_delivery_note_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, warehouse) \
         VALUES ($1, $2, 'Delivery Note', 'items', 1, 'ITEM-PRINT', 2, 1500, 'GUDANG')",
    )
    .bind(format!("DNI-PRINT-{suffix}"))
    .bind(&doc_name)
    .execute(&pool)
    .await
    .unwrap();

    let principal = AuthPrincipal {
        auth_account_id: format!("acc-print-{suffix}"),
        user_id: format!("print-{suffix}@example.id"),
        username: "print-tester".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: format!("dev-print-{suffix}"),
        session_id: format!("sess-print-{suffix}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.clone()],
        ai_policy: AiAccountPolicy::default(),
    };
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let state = countimo_server::AppState::new(pool.clone(), registry);

    match render_document(&state, &principal, "delivery_note", &doc_name, "pdf")
        .await
        .unwrap()
    {
        RenderedPrint::Pdf(bytes) => assert!(bytes.starts_with(b"%PDF")),
        _ => panic!("harus menghasilkan PDF"),
    }
    match render_document(&state, &principal, "delivery_note", &doc_name, "preview")
        .await
        .unwrap()
    {
        RenderedPrint::Preview(html) => {
            assert!(html.contains("@page { size: 210mm 297mm"));
            assert!(html.contains("ITEM-PRINT"));
        }
        _ => panic!("harus menghasilkan HTML"),
    }

    let upload = LogoUploadRequest {
        company: company.clone(),
        filename: "logo.png".to_owned(),
        data_base64: ONE_PX_PNG_BASE64.to_owned(),
    };
    let stored = upload_logo(&state, &principal, &upload).await.unwrap();
    assert_eq!(stored["mime_type"], "image/png");
    assert!(stored["asset_id"].as_str().is_some_and(|id| !id.is_empty()));

    let logo = load_logo(&state, &principal, &company)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(logo["mime_type"], "image/png");
    let encoded = logo["data_base64"].as_str().unwrap();
    assert_eq!(
        base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .unwrap(),
        base64::engine::general_purpose::STANDARD
            .decode(ONE_PX_PNG_BASE64)
            .unwrap()
    );

    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM sys_company_asset WHERE company = $1")
            .bind(&company)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 1);

    // I3a: Sales Invoice print PDF and HTML preview work end-to-end
    let si_name = format!("SINV-PRINT-{suffix}");
    sqlx::query(
        "INSERT INTO doc_sales_invoice \
            (name, company, posting_date, customer, customer_name, currency, grand_total, docstatus) \
         VALUES ($1, $2, '2026-04-02'::date, 'CUST-1', 'PT Pelanggan Cetak', 'IDR', 333000, 1)",
    )
    .bind(&si_name)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_sales_invoice_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate) \
         VALUES ($1, $2, 'Sales Invoice', 'items', 1, 'ITEM-SINV', 2, 150000)",
    )
    .bind(format!("SINVI-PRINT-{suffix}"))
    .bind(&si_name)
    .execute(&pool)
    .await
    .unwrap();
    match render_document(&state, &principal, "sales_invoice", &si_name, "pdf")
        .await
        .unwrap()
    {
        RenderedPrint::Pdf(bytes) => assert!(bytes.starts_with(b"%PDF")),
        _ => panic!("Sales Invoice harus menghasilkan PDF"),
    }

    // I3b: Reconciling a Submitted Bank Transaction (docstatus = 1) succeeds via reconcile endpoint
    let bt_name = format!("BTN-REC-{suffix}");
    sqlx::query(
        "INSERT INTO doc_bank_transaction \
            (name, company, date, status, deposit, withdrawal, unallocated_amount, docstatus) \
         VALUES ($1, $2, '2026-04-03'::date, 'Unreconciled', 250000, 0, 250000, 1)",
    )
    .bind(&bt_name)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    let rec = countimo_server::lifecycle::reconcile_bank_transaction(
        &state,
        &principal,
        &bt_name,
        "Reconciled",
    )
    .await
    .unwrap();
    assert_eq!(rec["status"], "Reconciled");
    assert_eq!(rec["allocated_amount"], "250000.000000000");
    assert_eq!(rec["unallocated_amount"], "0");

    // Custom print format override stored in doc_print_format.format_data.
    let format_name = format!("Custom Surat Jalan {suffix}");
    let mut custom_layout = countimo_print::presets::delivery_note();
    custom_layout.paper_size = PaperSize::A5;
    let format_data = serde_json::to_string(&custom_layout).unwrap();
    sqlx::query(
        "INSERT INTO doc_print_format \
            (name, doc_type, print_format_for, paper_size, standard, disabled, format_data) \
         VALUES ($1, 'Delivery Note', 'DocType', 'A5', 'No', FALSE, $2)",
    )
    .bind(&format_name)
    .bind(&format_data)
    .execute(&pool)
    .await
    .unwrap();
    let preview = render_document(&state, &principal, "delivery_note", &doc_name, "preview")
        .await
        .unwrap();
    sqlx::query("DELETE FROM doc_print_format WHERE name = $1")
        .bind(&format_name)
        .execute(&pool)
        .await
        .unwrap();
    match preview {
        RenderedPrint::Preview(html) => assert!(
            html.contains("@page { size: 148mm 210mm"),
            "format_data kustom harus menentukan ukuran A5: {html}"
        ),
        _ => panic!("harus menghasilkan HTML"),
    }
}
