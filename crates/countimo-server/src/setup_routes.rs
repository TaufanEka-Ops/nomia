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

const DEFAULT_UOMS: &[(&str, bool)] = &[
    ("Pcs", true),
    ("Unit", true),
    ("Box", true),
    ("Kg", false),
    ("Liter", false),
    ("Jam", false),
];

const DEFAULT_ITEM_GROUPS: &[(&str, Option<&str>, bool, i32, i32)] = &[
    ("Semua Grup Barang", None, true, 1, 6),
    ("Produk Jadi", Some("Semua Grup Barang"), false, 2, 3),
    ("Bahan Baku", Some("Semua Grup Barang"), false, 4, 5),
];

const DEFAULT_PRICE_LISTS: &[(&str, bool, bool)] = &[
    ("Harga Jual Standar", false, true),
    ("Harga Beli Standar", true, false),
];

fn company_abbr(company: &str) -> String {
    let initials: String = company
        .split_whitespace()
        .filter_map(|word| word.chars().find(|ch| ch.is_ascii_alphanumeric()))
        .map(|ch| ch.to_ascii_uppercase())
        .take(5)
        .collect();
    if initials.is_empty() {
        "CTM".to_owned()
    } else {
        initials
    }
}

/// Seeds a deterministic Indonesian company chart of accounts, master defaults, 13 stock entry types, and print presets.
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
    let abbr = company_abbr(company);
    let inventory = account_name("Persediaan Barang");
    let adjustment = account_name("Penyesuaian Persediaan");
    let srnb = account_name("SRNB");
    let receivable = account_name("Piutang Usaha");
    let payable = account_name("Hutang Usaha");
    let income = account_name("Pendapatan Penjualan");
    let cogs = account_name("HPP");
    let opex = account_name("Beban Operasional");
    let cash = account_name("Kas");
    let bank = account_name("Bank");
    let fx_gain_loss = account_name("Selisih Kurs");
    let main_cost_center = format!("{company} - Pusat Biaya Utama");
    let main_warehouse = format!("{company} - Gudang Utama");
    let wip_warehouse = format!("{company} - Gudang Produksi (WIP)");
    let fg_warehouse = format!("{company} - Gudang Barang Jadi");

    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;

    sqlx::query(
        "INSERT INTO doc_currency \
            (name, currency_name, enabled, symbol, number_format) \
         VALUES ('IDR', 'IDR', TRUE, 'Rp', '#.###,##') \
         ON CONFLICT DO NOTHING",
    )
    .execute(&mut **tx.tx_mut())
    .await?;

    sqlx::query(
        "INSERT INTO doc_country (name, country_name, code) \
         VALUES ('Indonesia', 'Indonesia', 'id') \
         ON CONFLICT DO NOTHING",
    )
    .execute(&mut **tx.tx_mut())
    .await?;

    for (mop, mop_type) in [
        ("Tunai", "Cash"),
        ("Transfer Bank", "Bank"),
        ("QRIS", "Bank"),
    ] {
        sqlx::query(
            "INSERT INTO doc_mode_of_payment (name, mode_of_payment, enabled, type) \
             VALUES ($1, $1, TRUE, $2) ON CONFLICT DO NOTHING",
        )
        .bind(mop)
        .bind(mop_type)
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    let year_str = chrono::Utc::now().format("%Y").to_string();
    let fy_start = chrono::NaiveDate::from_ymd_opt(year_str.parse::<i32>().unwrap_or(2026), 1, 1);
    let fy_end = chrono::NaiveDate::from_ymd_opt(year_str.parse::<i32>().unwrap_or(2026), 12, 31);
    sqlx::query(
        "INSERT INTO doc_fiscal_year \
            (name, year, year_start_date, year_end_date, disabled) \
         VALUES ($1, $1, $2, $3, FALSE) ON CONFLICT DO NOTHING",
    )
    .bind(&year_str)
    .bind(fy_start)
    .bind(fy_end)
    .execute(&mut **tx.tx_mut())
    .await?;

    for (uom, whole) in DEFAULT_UOMS {
        sqlx::query(
            "INSERT INTO doc_uom (name, uom_name, enabled, must_be_whole_number) \
             VALUES ($1, $1, TRUE, $2) ON CONFLICT DO NOTHING",
        )
        .bind(uom)
        .bind(whole)
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    let existing_groups: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM doc_item_group")
        .fetch_one(&mut **tx.tx_mut())
        .await?;
    if existing_groups == 0 {
        for (group_name, parent, is_group, lft, rgt) in DEFAULT_ITEM_GROUPS {
            sqlx::query(
                "INSERT INTO doc_item_group \
                    (name, item_group_name, parent_item_group, is_group, lft, rgt) \
                 VALUES ($1, $1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
            )
            .bind(group_name)
            .bind(parent)
            .bind(is_group)
            .bind(lft)
            .bind(rgt)
            .execute(&mut **tx.tx_mut())
            .await?;
        }
    }

    for (pl_name, is_buying, is_selling) in DEFAULT_PRICE_LISTS {
        sqlx::query(
            "INSERT INTO doc_price_list \
                (name, price_list_name, currency, enabled, buying, selling) \
             VALUES ($1, $1, 'IDR', TRUE, $2, $3) ON CONFLICT DO NOTHING",
        )
        .bind(pl_name)
        .bind(is_buying)
        .bind(is_selling)
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    sqlx::query(
        "INSERT INTO doc_customer \
            (name, customer_name, customer_type, default_currency, default_price_list) \
         VALUES ('Pelanggan Umum', 'Pelanggan Umum', 'Individual', 'IDR', 'Harga Jual Standar') \
         ON CONFLICT DO NOTHING",
    )
    .execute(&mut **tx.tx_mut())
    .await?;

    sqlx::query(
        "INSERT INTO doc_supplier \
            (name, supplier_name, supplier_type, default_currency, default_price_list) \
         VALUES ('Pemasok Umum', 'Pemasok Umum', 'Company', 'IDR', 'Harga Beli Standar') \
         ON CONFLICT DO NOTHING",
    )
    .execute(&mut **tx.tx_mut())
    .await?;

    sqlx::query(
        "INSERT INTO doc_company \
            (name, company_name, abbr, default_currency, country, valuation_method, \
             enable_perpetual_inventory, default_inventory_account, \
             stock_adjustment_account, stock_received_but_not_billed, \
             default_receivable_account, default_payable_account, \
             default_income_account, default_expense_account, \
             default_cash_account, default_bank_account, \
             exchange_gain_loss_account, unrealized_exchange_gain_loss_account, \
             round_off_account, cost_center, default_warehouse, \
             default_wip_warehouse, default_fg_warehouse, lft, rgt) \
         VALUES ($1, $1, $2, 'IDR', 'Indonesia', 'FIFO', TRUE, $3, $4, $5, \
                 $6, $7, $8, $9, $10, $11, $12, $12, $13, $14, $15, $16, $17, 1, 2) \
         ON CONFLICT (name) DO UPDATE SET \
            abbr = COALESCE(NULLIF(doc_company.abbr, ''), EXCLUDED.abbr), \
            default_inventory_account = EXCLUDED.default_inventory_account, \
            stock_adjustment_account = EXCLUDED.stock_adjustment_account, \
            stock_received_but_not_billed = EXCLUDED.stock_received_but_not_billed, \
            default_receivable_account = COALESCE(NULLIF(doc_company.default_receivable_account, ''), EXCLUDED.default_receivable_account), \
            default_payable_account = COALESCE(NULLIF(doc_company.default_payable_account, ''), EXCLUDED.default_payable_account), \
            default_income_account = COALESCE(NULLIF(doc_company.default_income_account, ''), EXCLUDED.default_income_account), \
            default_expense_account = COALESCE(NULLIF(doc_company.default_expense_account, ''), EXCLUDED.default_expense_account), \
            default_cash_account = COALESCE(NULLIF(doc_company.default_cash_account, ''), EXCLUDED.default_cash_account), \
            default_bank_account = COALESCE(NULLIF(doc_company.default_bank_account, ''), EXCLUDED.default_bank_account), \
            exchange_gain_loss_account = COALESCE(NULLIF(doc_company.exchange_gain_loss_account, ''), EXCLUDED.exchange_gain_loss_account), \
            unrealized_exchange_gain_loss_account = COALESCE(NULLIF(doc_company.unrealized_exchange_gain_loss_account, ''), EXCLUDED.unrealized_exchange_gain_loss_account), \
            round_off_account = COALESCE(NULLIF(doc_company.round_off_account, ''), EXCLUDED.round_off_account), \
            cost_center = COALESCE(NULLIF(doc_company.cost_center, ''), EXCLUDED.cost_center), \
            default_warehouse = COALESCE(NULLIF(doc_company.default_warehouse, ''), EXCLUDED.default_warehouse), \
            default_wip_warehouse = COALESCE(NULLIF(doc_company.default_wip_warehouse, ''), EXCLUDED.default_wip_warehouse), \
            default_fg_warehouse = COALESCE(NULLIF(doc_company.default_fg_warehouse, ''), EXCLUDED.default_fg_warehouse), \
            enable_perpetual_inventory = TRUE, modified = NOW()",
    )
    .bind(company)
    .bind(&abbr)
    .bind(&inventory)
    .bind(&adjustment)
    .bind(&srnb)
    .bind(&receivable)
    .bind(&payable)
    .bind(&income)
    .bind(&cogs)
    .bind(&cash)
    .bind(&bank)
    .bind(&fx_gain_loss)
    .bind(&opex)
    .bind(&main_cost_center)
    .bind(&main_warehouse)
    .bind(&wip_warehouse)
    .bind(&fg_warehouse)
    .execute(&mut **tx.tx_mut())
    .await?;

    for (idx, (base, root, kind)) in ACCOUNTS.iter().enumerate() {
        let lft = (idx as i32) * 2 + 1;
        let rgt = lft + 1;
        sqlx::query(
            "INSERT INTO doc_account \
                (name, company, account_name, root_type, account_type, account_currency, \
                 is_group, disabled, lft, rgt) \
             VALUES ($1, $2, $3, $4, $5, 'IDR', FALSE, FALSE, $6, $7) \
             ON CONFLICT (name) DO UPDATE SET \
                lft = CASE WHEN doc_account.lft = 0 AND doc_account.rgt = 0 THEN EXCLUDED.lft ELSE doc_account.lft END, \
                rgt = CASE WHEN doc_account.lft = 0 AND doc_account.rgt = 0 THEN EXCLUDED.rgt ELSE doc_account.rgt END",
        )
        .bind(account_name(base))
        .bind(company)
        .bind(base)
        .bind(root)
        .bind(kind)
        .bind(lft)
        .bind(rgt)
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    sqlx::query(
        "INSERT INTO doc_cost_center \
            (name, cost_center_name, company, is_group, disabled, lft, rgt) \
         VALUES ($1, 'Pusat Biaya Utama', $2, FALSE, FALSE, 1, 2) \
         ON CONFLICT (name) DO NOTHING",
    )
    .bind(&main_cost_center)
    .bind(company)
    .execute(&mut **tx.tx_mut())
    .await?;

    for (idx, (wh_full, wh_label)) in [
        (&main_warehouse, "Gudang Utama"),
        (&wip_warehouse, "Gudang Produksi (WIP)"),
        (&fg_warehouse, "Gudang Barang Jadi"),
    ]
    .iter()
    .enumerate()
    {
        let lft = (idx as i32) * 2 + 1;
        let rgt = lft + 1;
        sqlx::query(
            "INSERT INTO doc_warehouse \
                (name, warehouse_name, company, account, is_group, disabled, lft, rgt) \
             VALUES ($1, $2, $3, $4, FALSE, FALSE, $5, $6) \
             ON CONFLICT (name) DO NOTHING",
        )
        .bind(wh_full)
        .bind(wh_label)
        .bind(company)
        .bind(&inventory)
        .bind(lft)
        .bind(rgt)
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
            "Nomia memakai FIFO atau Moving Average dengan Decimal; backdated receipt memicu Repost Item Valuation.",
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
        "uoms": DEFAULT_UOMS.len(),
        "item_groups": DEFAULT_ITEM_GROUPS.len(),
        "warehouses": 3,
        "cost_centers": 1,
        "price_lists": DEFAULT_PRICE_LISTS.len(),
    }))
}

async fn seed_handler(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<SeedCompanyRequest>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(seed_company(&state, &principal, &body.company).await?))
}
