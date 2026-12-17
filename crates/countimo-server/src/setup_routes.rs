//! Indonesian company seeder: PSAK chart of accounts, stock entry types, and print presets.

use axum::Json;
use axum::extract::State;
use axum::routing::post;
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction, StockEntryPurpose};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::ensure_policy;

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
    ("PPh 23", "Liability", "Tax"),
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
    ensure_policy(state, principal, "company", PermissionAction::Write).await?;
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

    let ppn_out = account_name("PPN Keluaran");
    let ppn_in = account_name("PPN Masukan");
    let pph23 = account_name("PPh 23");
    let tax_templates: [(&str, &str, &str, &str, &str, Decimal); 4] = [
        (
            "PPN 11%",
            "Sales Taxes and Charges Template",
            "taxes",
            &ppn_out,
            "On Net Total",
            Decimal::from(11),
        ),
        (
            "PPN 12% DPP 11/12",
            "Sales Taxes and Charges Template",
            "taxes",
            &ppn_out,
            "On Net Total",
            Decimal::from(12),
        ),
        (
            "PPN Masukan 11%",
            "Purchase Taxes and Charges Template",
            "taxes",
            &ppn_in,
            "On Net Total",
            Decimal::from(11),
        ),
        (
            "PPh 23",
            "Purchase Taxes and Charges Template",
            "taxes",
            &pph23,
            "On Net Total",
            Decimal::from(2),
        ),
    ];
    for (title, parenttype, parentfield, account, charge_type, rate) in tax_templates {
        let template_name = format!("{title} - {company}");
        let parent_table = if parenttype.starts_with("Purchase") {
            "doc_purchase_taxes_and_charges_template"
        } else {
            "doc_sales_taxes_and_charges_template"
        };
        sqlx::query(&format!(
            "INSERT INTO \"{parent_table}\" (name, title, company, disabled) \
             VALUES ($1, $2, $3, FALSE) ON CONFLICT (name) DO NOTHING"
        ))
        .bind(&template_name)
        .bind(title)
        .bind(company)
        .execute(&mut **tx.tx_mut())
        .await?;
        let child_table = if parenttype.starts_with("Purchase") {
            "doc_purchase_taxes_and_charges"
        } else {
            "doc_sales_taxes_and_charges"
        };
        sqlx::query(&format!(
            "INSERT INTO \"{child_table}\" \
                (name, parent, parenttype, parentfield, idx, charge_type, account_head, \
                 description, rate) \
             VALUES ($1, $2, $3, $4, 1, $5, $6, $7, $8) ON CONFLICT (name) DO NOTHING"
        ))
        .bind(format!("{template_name}-1"))
        .bind(&template_name)
        .bind(parenttype)
        .bind(parentfield)
        .bind(charge_type)
        .bind(account)
        .bind(title)
        .bind(rate)
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    let knowledge = [
        (
            "ppn",
            "PPN Keluaran dan Masukan",
            "PPN 11% dipungut saat penjualan (keluaran) dan dikreditkan saat pembelian (masukan). Kode 04 memakai DPP Nilai Lain 11/12 dengan tarif 12%.",
        ),
        (
            "pph23",
            "PPh 23",
            "PPh 23 dipotong atas jasa sebesar 2% dari DPP dan dicatat sebagai kewajiban pajak.",
        ),
        (
            "stok",
            "Valuasi Persediaan",
            "Countimo memakai FIFO atau Moving Average dengan Decimal; backdated receipt memicu Repost Item Valuation.",
        ),
    ];
    for (key, title, body) in knowledge {
        sqlx::query(
            "INSERT INTO sys_knowledge_entry (entry_id, category, title, body, tags, source_ref) \
             VALUES ($1, 'glossary', $2, $3, $4::jsonb, 'seed-indonesia') \
             ON CONFLICT (entry_id) DO NOTHING",
        )
        .bind(format!("{company}-{key}"))
        .bind(title)
        .bind(body)
        .bind(serde_json::json!([key, "psak", "pajak"]).to_string())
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
        "tax_templates": 4,
        "knowledge_entries": 3,
    }))
}

async fn seed_handler(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<SeedCompanyRequest>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(seed_company(&state, &principal, &body.company).await?))
}
