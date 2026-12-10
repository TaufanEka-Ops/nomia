//! Indonesian company seeder: PSAK chart of accounts, stock entry types, and print presets.

use axum::Json;
use axum::extract::State;
use axum::routing::post;
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, StockEntryPurpose};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;

#[derive(Debug, Clone, Deserialize)]
pub struct SeedCompanyRequest {
    pub company: String,
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new().route("/api/v1/setup/seed-indonesia-company", post(seed_handler))
}

const ACCOUNTS: &[(&str, &str, &str)] = &[
    ("Persediaan Barang", "Asset", "Stock"),
    ("Barang Dalam Proses", "Asset", "Stock"),
    ("Piutang Usaha", "Asset", "Receivable"),
    ("Kas", "Asset", "Cash"),
    ("Bank", "Asset", "Bank"),
    ("Hutang Usaha", "Liability", "Payable"),
    ("SRNB", "Liability", "Stock Received But Not Billed"),
    ("PPN Keluaran", "Liability", "Tax"),
    ("PPN Masukan", "Asset", "Tax"),
    ("Modal Disetor", "Equity", "Equity"),
    ("Laba Ditahan", "Equity", "Equity"),
    ("Pendapatan Penjualan", "Income", "Income Account"),
    ("HPP", "Expense", "Cost of Goods Sold"),
    ("Beban Operasional", "Expense", "Expense Account"),
    ("Penyesuaian Persediaan", "Expense", "Stock Adjustment"),
    ("Selisih Kurs", "Expense", "Expense Account"),
];

const PRINT_PRESETS: &[(&str, &str, &str)] = &[
    ("Faktur Penjualan", "Sales Invoice", "A4"),
    ("Surat Jalan", "Delivery Note", "A4"),
    ("Pesanan Pembelian", "Purchase Order", "A4"),
    ("Penerimaan Barang", "Purchase Receipt", "A4"),
    ("Slip Work Order", "Work Order", "A5"),
    ("Faktur Pajak", "Sales Invoice", "A4"),
    ("Struk POS 58 mm", "POS Invoice", "Receipt 58 mm"),
    ("Struk POS 80 mm", "POS Invoice", "Receipt 80 mm"),
];

/// Seeds a deterministic Indonesian company chart of accounts, 13 stock entry types, and print presets.
pub async fn seed_company(
    state: &AppState,
    principal: &AuthPrincipal,
    company: &str,
) -> Result<Value, ServerError> {
    if !principal.tier.is_admin_server()
        && !principal
            .allowed_companies
            .iter()
            .any(|allowed| allowed == company)
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{company}'"
        )));
    }
    let account_name = |base: &str| format!("{company} - {base}");
    let inventory = account_name("Persediaan Barang");
    let adjustment = account_name("Penyesuaian Persediaan");
    let srnb = account_name("SRNB");

    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    sqlx::query(
        "INSERT INTO doc_company \
            (name, company_name, default_currency, country, valuation_method, \
             enable_perpetual_inventory, default_inventory_account, \
             stock_adjustment_account, stock_received_but_not_billed) \
         VALUES ($1, $1, 'IDR', 'Indonesia', 'FIFO', TRUE, $2, $3, $4) \
         ON CONFLICT (name) DO UPDATE SET \
            default_inventory_account = EXCLUDED.default_inventory_account, \
            stock_adjustment_account = EXCLUDED.stock_adjustment_account, \
            stock_received_but_not_billed = EXCLUDED.stock_received_but_not_billed, \
            enable_perpetual_inventory = TRUE, modified = NOW()",
    )
    .bind(company)
    .bind(&inventory)
    .bind(&adjustment)
    .bind(&srnb)
    .execute(&mut **tx.tx_mut())
    .await?;

    for (base, root, kind) in ACCOUNTS {
        sqlx::query(
            "INSERT INTO doc_account \
                (name, company, account_name, root_type, account_type, account_currency, \
                 is_group, disabled, lft, rgt) \
             VALUES ($1, $2, $3, $4, $5, 'IDR', FALSE, FALSE, 0, 0) \
             ON CONFLICT (name) DO NOTHING",
        )
        .bind(account_name(base))
        .bind(company)
        .bind(base)
        .bind(root)
        .bind(kind)
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    for purpose in StockEntryPurpose::ALL {
        sqlx::query(
            "INSERT INTO doc_stock_entry_type (name, purpose, is_standard) \
             VALUES ($1, $1, TRUE) ON CONFLICT (name) DO NOTHING",
        )
        .bind(purpose.as_str())
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    for (name, doc_type, paper) in PRINT_PRESETS {
        sqlx::query(
            "INSERT INTO doc_print_format \
                (name, doc_type, print_format_for, paper_size, standard, disabled) \
             VALUES ($1, $2, 'DocType', $3, 'Yes', FALSE) ON CONFLICT (name) DO NOTHING",
        )
        .bind(name)
        .bind(doc_type)
        .bind(paper)
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    tx.commit().await?;
    Ok(json!({
        "company": company,
        "accounts": ACCOUNTS.len(),
        "stock_entry_types": StockEntryPurpose::ALL.len(),
        "print_formats": PRINT_PRESETS.len(),
    }))
}

async fn seed_handler(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<SeedCompanyRequest>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(seed_company(&state, &principal, &body.company).await?))
}
