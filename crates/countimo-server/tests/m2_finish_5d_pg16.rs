//! PG16 integration: seeder, reports (trial balance), and CoreTax NSFP allocation (TC-TAX-01).

use std::path::Path;
use std::sync::Arc;

use countimo_metadata::MetadataRegistry;
use countimo_server::coretax_routes::{
    NsfpAllocateRequest, NsfpImportRequest, allocate_nsfp, import_nsfp, nsfp_status,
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
        roles: vec!["System Manager".to_owned()],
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
    assert_eq!(seeded["accounts"], 16);
    assert_eq!(seeded["stock_entry_types"], 13);
    assert_eq!(seeded["print_formats"], 8);
    let accounts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM doc_account WHERE company = $1")
        .bind(&company)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(accounts, 16);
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
