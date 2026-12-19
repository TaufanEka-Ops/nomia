//! Grouped report engine for Phase 3 operational reports (§4).
//!
//! Every report is a declarative SQL query bound to `($1 company, $2 from_date,
//! $3 to_date)` and executed inside `AuthorizedTx` after company + policy checks.

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use rust_decimal::Decimal;
use serde_json::{Map, Value, json};
use sqlx::postgres::PgRow;
use sqlx::{Column, Row, TypeInfo};

use crate::AppState;
use crate::ServerError;
use crate::lifecycle::ensure_policy;
use crate::reports_routes::{RunReportRequest, ensure_report_company};

pub struct GroupedReportSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub module: &'static str,
    pub permission_slug: &'static str,
    pub sql: &'static str,
}

pub fn spec_for(id: &str) -> Option<&'static GroupedReportSpec> {
    REPORT_SPECS.iter().find(|spec| spec.id == id)
}

pub fn all_specs() -> &'static [GroupedReportSpec] {
    REPORT_SPECS
}

fn row_to_json(row: &PgRow) -> Result<Value, ServerError> {
    let mut map = Map::new();
    for (index, column) in row.columns().iter().enumerate() {
        let value = match column.type_info().name() {
            "NUMERIC" => row
                .try_get::<Option<Decimal>, _>(index)?
                .map_or(Value::Null, |value| json!(value)),
            "INT2" => row
                .try_get::<Option<i16>, _>(index)?
                .map_or(Value::Null, |value| json!(value)),
            "INT4" => row
                .try_get::<Option<i32>, _>(index)?
                .map_or(Value::Null, |value| json!(value)),
            "INT8" => row
                .try_get::<Option<i64>, _>(index)?
                .map_or(Value::Null, |value| json!(value)),
            "BOOL" => row
                .try_get::<Option<bool>, _>(index)?
                .map_or(Value::Null, |value| json!(value)),
            "DATE" => row
                .try_get::<Option<NaiveDate>, _>(index)?
                .map_or(Value::Null, |value| json!(value.to_string())),
            "TIMESTAMPTZ" => row
                .try_get::<Option<DateTime<Utc>>, _>(index)?
                .map_or(Value::Null, |value| json!(value.to_rfc3339())),
            "TIMESTAMP" => row
                .try_get::<Option<NaiveDateTime>, _>(index)?
                .map_or(Value::Null, |value| json!(value.to_string())),
            _ => row
                .try_get::<Option<String>, _>(index)?
                .map_or(Value::Null, Value::String),
        };
        map.insert(column.name().to_owned(), value);
    }
    Ok(Value::Object(map))
}

/// Executes one declarative grouped report inside an authorized transaction.
pub async fn run_grouped_report(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
    spec: &GroupedReportSpec,
) -> Result<Value, ServerError> {
    ensure_report_company(principal, &body.company)?;
    ensure_policy(
        state,
        principal,
        spec.permission_slug,
        PermissionAction::Report,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(spec.sql)
        .bind(&body.company)
        .bind(body.from_date)
        .bind(body.to_date)
        .fetch_all(&mut **tx.tx_mut())
        .await?;
    tx.commit().await?;
    let items = rows
        .iter()
        .map(row_to_json)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({
        "report": spec.id,
        "label": spec.label,
        "module": spec.module,
        "company": body.company,
        "items": items,
        "total": items.len(),
    }))
}

pub static REPORT_SPECS: &[GroupedReportSpec] = &[
    GroupedReportSpec {
        id: "account_balance",
        label: "Saldo Akun",
        module: "Accounts",
        permission_slug: "gl_entry",
        sql: r#"
            SELECT g.account,
                   COALESCE(MAX(a.account_type), '') AS account_type,
                   COALESCE(SUM(g.debit), 0) AS debit,
                   COALESCE(SUM(g.credit), 0) AS credit,
                   COALESCE(SUM(g.debit - g.credit), 0) AS balance
            FROM doc_gl_entry g
            LEFT JOIN doc_account a ON a.name = g.account AND a.company = g.company
            WHERE g.company = $1 AND g.is_cancelled = FALSE
              AND ($2::date IS NULL OR g.posting_date >= $2)
              AND ($3::date IS NULL OR g.posting_date <= $3)
            GROUP BY g.account
            ORDER BY g.account
        "#,
    },
    GroupedReportSpec {
        id: "day_book",
        label: "Buku Harian",
        module: "Accounts",
        permission_slug: "gl_entry",
        sql: r#"
            SELECT posting_date, voucher_type, voucher_no, account, party,
                   debit, credit, remarks
            FROM doc_gl_entry
            WHERE company = $1 AND is_cancelled = FALSE
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            ORDER BY posting_date, voucher_no, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "payment_ledger",
        label: "Buku Pembayaran",
        module: "Accounts",
        permission_slug: "gl_entry",
        sql: r#"
            SELECT posting_date, voucher_type, voucher_no, party_type, party,
                   account, debit, credit
            FROM doc_gl_entry
            WHERE company = $1 AND is_cancelled = FALSE
              AND voucher_type IN ('Payment Entry', 'Sales Invoice', 'Purchase Invoice')
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            ORDER BY posting_date, voucher_no, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "sales_register",
        label: "Register Penjualan",
        module: "Accounts",
        permission_slug: "sales_invoice",
        sql: r#"
            SELECT name AS invoice, posting_date, customer, customer_name, status,
                   net_total, grand_total, docstatus
            FROM doc_sales_invoice
            WHERE company = $1 AND COALESCE(is_return, FALSE) = FALSE
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            ORDER BY posting_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "purchase_register",
        label: "Register Pembelian",
        module: "Accounts",
        permission_slug: "purchase_invoice",
        sql: r#"
            SELECT name AS invoice, posting_date, supplier, supplier_name, status,
                   net_total, grand_total, docstatus
            FROM doc_purchase_invoice
            WHERE company = $1 AND COALESCE(is_return, FALSE) = FALSE
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            ORDER BY posting_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "customer_ledger_summary",
        label: "Ringkasan Buku Pelanggan",
        module: "Accounts",
        permission_slug: "gl_entry",
        sql: r#"
            SELECT party AS customer, account,
                   COALESCE(SUM(debit), 0) AS debit,
                   COALESCE(SUM(credit), 0) AS credit,
                   COALESCE(SUM(debit - credit), 0) AS balance
            FROM doc_gl_entry
            WHERE company = $1 AND is_cancelled = FALSE AND party_type = 'Customer'
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY party, account
            ORDER BY party, account
        "#,
    },
    GroupedReportSpec {
        id: "supplier_ledger_summary",
        label: "Ringkasan Buku Pemasok",
        module: "Accounts",
        permission_slug: "gl_entry",
        sql: r#"
            SELECT party AS supplier, account,
                   COALESCE(SUM(debit), 0) AS debit,
                   COALESCE(SUM(credit), 0) AS credit,
                   COALESCE(SUM(debit - credit), 0) AS balance
            FROM doc_gl_entry
            WHERE company = $1 AND is_cancelled = FALSE AND party_type = 'Supplier'
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY party, account
            ORDER BY party, account
        "#,
    },
    GroupedReportSpec {
        id: "gross_profit",
        label: "Laba Kotor",
        module: "Accounts",
        permission_slug: "sales_invoice",
        sql: r#"
            SELECT si.name AS invoice, si.posting_date, sii.item_code,
                   COALESCE(SUM(sii.qty), 0) AS qty,
                   COALESCE(SUM(sii.amount), 0) AS sales_amount,
                   COALESCE(SUM(sii.qty * COALESCE(i.valuation_rate, 0)), 0) AS cost_amount,
                   COALESCE(SUM(sii.amount - sii.qty * COALESCE(i.valuation_rate, 0)), 0) AS gross_profit
            FROM doc_sales_invoice si
            JOIN doc_sales_invoice_item sii
              ON sii.parent = si.name AND sii.parentfield = 'items'
            LEFT JOIN doc_item i ON i.name = sii.item_code
            WHERE si.company = $1 AND si.docstatus = 1
              AND ($2::date IS NULL OR si.posting_date >= $2)
              AND ($3::date IS NULL OR si.posting_date <= $3)
            GROUP BY si.name, si.posting_date, sii.item_code
            ORDER BY si.posting_date, si.name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "financial_ratios",
        label: "Rasio Keuangan",
        module: "Accounts",
        permission_slug: "gl_entry",
        sql: r#"
            WITH totals AS (
                SELECT
                    COALESCE(SUM(CASE WHEN a.root_type = 'Asset' THEN g.debit - g.credit ELSE 0 END), 0) AS assets,
                    COALESCE(SUM(CASE WHEN a.root_type = 'Liability' THEN g.credit - g.debit ELSE 0 END), 0) AS liabilities,
                    COALESCE(SUM(CASE WHEN a.root_type = 'Equity' THEN g.credit - g.debit ELSE 0 END), 0) AS equity,
                    COALESCE(SUM(CASE WHEN a.root_type = 'Income' THEN g.credit - g.debit ELSE 0 END), 0) AS income,
                    COALESCE(SUM(CASE WHEN a.root_type = 'Expense' THEN g.debit - g.credit ELSE 0 END), 0) AS expense
                FROM doc_gl_entry g
                LEFT JOIN doc_account a ON a.name = g.account AND a.company = g.company
                WHERE g.company = $1 AND g.is_cancelled = FALSE
                  AND ($2::date IS NULL OR g.posting_date >= $2)
                  AND ($3::date IS NULL OR g.posting_date <= $3)
            )
            SELECT assets, liabilities, equity, income, expense,
                   income - expense AS net_profit,
                   CASE WHEN liabilities <> 0 THEN assets / liabilities ELSE 0 END AS assets_to_liabilities,
                   CASE WHEN income <> 0 THEN (income - expense) / income ELSE 0 END AS profit_margin
            FROM totals
        "#,
    },
    GroupedReportSpec {
        id: "voucher_wise_balance",
        label: "Saldo per Voucher",
        module: "Accounts",
        permission_slug: "gl_entry",
        sql: r#"
            SELECT voucher_type, voucher_no,
                   COALESCE(SUM(debit), 0) AS debit,
                   COALESCE(SUM(credit), 0) AS credit,
                   COALESCE(SUM(debit - credit), 0) AS balance
            FROM doc_gl_entry
            WHERE company = $1 AND is_cancelled = FALSE
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY voucher_type, voucher_no
            ORDER BY voucher_no
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "invalid_ledger_entries",
        label: "Jurnal Tidak Valid",
        module: "Accounts",
        permission_slug: "gl_entry",
        sql: r#"
            SELECT name, posting_date, account, voucher_type, voucher_no, debit, credit
            FROM doc_gl_entry
            WHERE company = $1 AND is_cancelled = FALSE
              AND (debit < 0 OR credit < 0 OR (debit = 0 AND credit = 0)
                   OR account IS NULL OR account = '')
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            ORDER BY posting_date, name
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "pos_register",
        label: "Register Kasir POS",
        module: "Accounts",
        permission_slug: "pos_invoice",
        sql: r#"
            SELECT name AS pos_invoice, posting_date, customer, customer_name,
                   net_total, grand_total, docstatus
            FROM doc_pos_invoice
            WHERE company = $1
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            ORDER BY posting_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "fixed_asset_register",
        label: "Daftar Aset Tetap",
        module: "Assets",
        permission_slug: "asset",
        sql: r#"
            SELECT name AS asset, asset_name, item_code, asset_category, purchase_date,
                   total_asset_cost, opening_accumulated_depreciation,
                   value_after_depreciation, status, is_fully_depreciated
            FROM doc_asset
            WHERE company = $1
              AND ($2::date IS NULL OR purchase_date >= $2)
              AND ($3::date IS NULL OR purchase_date <= $3)
            ORDER BY name
        "#,
    },
    GroupedReportSpec {
        id: "asset_depreciation_ledger",
        label: "Buku Penyusutan Aset",
        module: "Assets",
        permission_slug: "asset",
        sql: r#"
            SELECT d.parent AS asset, d.schedule_date, d.depreciation_amount,
                   d.accumulated_depreciation_amount, d.journal_entry
            FROM doc_depreciation_schedule d
            JOIN doc_asset a ON a.name = d.parent
            WHERE a.company = $1
              AND ($2::date IS NULL OR d.schedule_date >= $2)
              AND ($3::date IS NULL OR d.schedule_date <= $3)
            ORDER BY d.parent, d.schedule_date
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "asset_depreciations_and_balances",
        label: "Penyusutan dan Saldo Aset",
        module: "Assets",
        permission_slug: "asset",
        sql: r#"
            SELECT a.name AS asset, a.asset_name, a.total_asset_cost,
                   a.opening_accumulated_depreciation,
                   COALESCE(SUM(d.depreciation_amount), 0) AS total_depreciation,
                   COALESCE(MAX(d.accumulated_depreciation_amount), 0) AS accumulated_depreciation,
                   a.value_after_depreciation
            FROM doc_asset a
            LEFT JOIN doc_depreciation_schedule d ON d.parent = a.name
            WHERE a.company = $1
              AND ($2::date IS NULL OR a.purchase_date >= $2)
              AND ($3::date IS NULL OR a.purchase_date <= $3)
            GROUP BY a.name, a.asset_name, a.total_asset_cost,
                     a.opening_accumulated_depreciation, a.value_after_depreciation
            ORDER BY a.name
        "#,
    },
    GroupedReportSpec {
        id: "asset_activity",
        label: "Aktivitas Aset",
        module: "Assets",
        permission_slug: "asset",
        sql: r#"
            SELECT aa.name, aa.asset, aa.date, aa."user", aa.subject
            FROM doc_asset_activity aa
            JOIN doc_asset a ON a.name = aa.asset
            WHERE a.company = $1
              AND ($2::date IS NULL OR aa.date::date >= $2)
              AND ($3::date IS NULL OR aa.date::date <= $3)
            ORDER BY aa.date DESC
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "stock_balance",
        label: "Saldo Stok",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT item_code, warehouse, company, actual_qty, reserved_qty,
                   ordered_qty, projected_qty, valuation_rate, stock_value, stock_uom
            FROM doc_bin
            WHERE company = $1
            ORDER BY item_code, warehouse
        "#,
    },
    GroupedReportSpec {
        id: "stock_ledger",
        label: "Kartu Stok",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT posting_date, item_code, warehouse, voucher_type, voucher_no,
                   actual_qty, qty_after_transaction, valuation_rate, stock_value,
                   stock_value_difference, project
            FROM doc_stock_ledger_entry
            WHERE company = $1 AND COALESCE(is_cancelled, FALSE) = FALSE
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            ORDER BY posting_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "warehouse_wise_stock_balance",
        label: "Saldo Stok per Gudang",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT warehouse,
                   COALESCE(SUM(actual_qty), 0) AS actual_qty,
                   COALESCE(SUM(reserved_qty), 0) AS reserved_qty,
                   COALESCE(SUM(stock_value), 0) AS stock_value
            FROM doc_bin
            WHERE company = $1
            GROUP BY warehouse
            ORDER BY warehouse
        "#,
    },
    GroupedReportSpec {
        id: "item_shortage_report",
        label: "Laporan Kekurangan Barang",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT b.item_code, b.warehouse, b.actual_qty, b.projected_qty,
                   COALESCE(i.safety_stock, 0) AS safety_stock
            FROM doc_bin b
            LEFT JOIN doc_item i ON i.name = b.item_code
            WHERE b.company = $1
              AND COALESCE(i.safety_stock, 0) > 0
              AND b.projected_qty <= i.safety_stock
            ORDER BY b.item_code, b.warehouse
        "#,
    },
    GroupedReportSpec {
        id: "reserved_stock",
        label: "Stok Tertahan",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT item_code, warehouse, reserved_qty, actual_qty, projected_qty
            FROM doc_bin
            WHERE company = $1 AND COALESCE(reserved_qty, 0) > 0
            ORDER BY reserved_qty DESC, item_code
        "#,
    },
    GroupedReportSpec {
        id: "total_stock_summary",
        label: "Ringkasan Total Stok",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT item_code,
                   COALESCE(SUM(actual_qty), 0) AS actual_qty,
                   COALESCE(SUM(reserved_qty), 0) AS reserved_qty,
                   COALESCE(SUM(stock_value), 0) AS stock_value
            FROM doc_bin
            WHERE company = $1
            GROUP BY item_code
            ORDER BY item_code
        "#,
    },
    GroupedReportSpec {
        id: "stock_ageing",
        label: "Umur Stok",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT item_code, warehouse,
                   MIN(posting_date) AS first_posting_date,
                   MAX(posting_date) AS last_posting_date,
                   COALESCE(SUM(actual_qty), 0) AS net_qty,
                   COALESCE(SUM(stock_value_difference), 0) AS stock_value
            FROM doc_stock_ledger_entry
            WHERE company = $1 AND COALESCE(is_cancelled, FALSE) = FALSE
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY item_code, warehouse
            ORDER BY item_code, warehouse
        "#,
    },
    GroupedReportSpec {
        id: "available_batch_report",
        label: "Laporan Batch Tersedia",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT batch_id, item, item_name, batch_qty, manufacturing_date, expiry_date
            FROM doc_batch
            WHERE COALESCE(disabled, FALSE) = FALSE AND COALESCE(batch_qty, 0) > 0
            ORDER BY expiry_date NULLS LAST, batch_id
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "batch_item_expiry_status",
        label: "Status Kedaluwarsa Batch",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT batch_id, item, item_name, expiry_date, batch_qty,
                   CASE
                       WHEN expiry_date IS NULL THEN 'Tanpa Kedaluwarsa'
                       WHEN expiry_date < CURRENT_DATE THEN 'Kedaluwarsa'
                       WHEN expiry_date <= CURRENT_DATE + 30 THEN 'Segera Kedaluwarsa'
                       ELSE 'Aman'
                   END AS expiry_status
            FROM doc_batch
            WHERE COALESCE(disabled, FALSE) = FALSE
            ORDER BY expiry_date NULLS LAST
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "serial_no_ledger",
        label: "Buku Nomor Seri",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT name AS serial_no, item_code, warehouse, status, maintenance_status,
                   warranty_expiry_date, amc_expiry_date, company
            FROM doc_serial_no
            WHERE company = $1
            ORDER BY name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "stock_ledger_invariant_check",
        label: "Pemeriksaan Invarian Stok",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT name, item_code, warehouse, posting_date, actual_qty,
                   qty_after_transaction, stock_value, stock_value_difference
            FROM doc_stock_ledger_entry
            WHERE company = $1 AND COALESCE(is_cancelled, FALSE) = FALSE
              AND (qty_after_transaction < 0 OR item_code IS NULL OR item_code = '')
            ORDER BY posting_date, name
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "item_wise_consumption",
        label: "Konsumsi per Barang",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT item_code, warehouse,
                   COALESCE(SUM(actual_qty), 0) AS net_qty,
                   COALESCE(SUM(CASE WHEN actual_qty < 0 THEN -actual_qty ELSE 0 END), 0) AS consumed_qty,
                   COALESCE(SUM(stock_value_difference), 0) AS value_change
            FROM doc_stock_ledger_entry
            WHERE company = $1 AND COALESCE(is_cancelled, FALSE) = FALSE
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY item_code, warehouse
            ORDER BY item_code, warehouse
        "#,
    },
    GroupedReportSpec {
        id: "item_prices",
        label: "Harga Barang",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT item_code, price_list, customer, supplier, currency,
                   price_list_rate, valid_from, valid_upto
            FROM doc_item_price
            WHERE ($2::date IS NULL OR valid_from >= $2)
              AND ($3::date IS NULL OR valid_upto <= $3)
            ORDER BY item_code, price_list
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "item_where_used",
        label: "Barang Digunakan Di BOM",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT bi.parent AS bom, b.item AS parent_item, bi.item_code, bi.qty, bi.uom
            FROM doc_bom_item bi
            JOIN doc_bom b ON b.name = bi.parent
            WHERE b.company = $1
            ORDER BY bi.item_code, bi.parent
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "stock_projected_qty",
        label: "Proyeksi Stok",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT item_code, warehouse, actual_qty, planned_qty, ordered_qty,
                   reserved_qty, projected_qty
            FROM doc_bin
            WHERE company = $1
            ORDER BY projected_qty ASC, item_code, warehouse
        "#,
    },
    GroupedReportSpec {
        id: "bom_explorer",
        label: "Penjelajah BOM",
        module: "Manufacturing",
        permission_slug: "work_order",
        sql: r#"
            SELECT b.name AS bom, b.item AS product_item, b.quantity AS bom_quantity,
                   bi.item_code,
                   COALESCE(bi.item_name, i.item_name, bi.item_code) AS item_name,
                   bi.qty, bi.uom, bi.rate, bi.amount, b.is_active
            FROM doc_bom b
            LEFT JOIN doc_bom_item bi ON bi.parent = b.name
            LEFT JOIN doc_item i ON i.name = bi.item_code
            WHERE b.company = $1
            ORDER BY b.name, bi.idx
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "bom_stock_analysis",
        label: "Analisis Stok BOM",
        module: "Manufacturing",
        permission_slug: "work_order",
        sql: r#"
            SELECT b.name AS bom, b.item AS product_item, bi.item_code,
                   bi.qty AS required_qty,
                   COALESCE(SUM(bin.actual_qty), 0) AS available_qty,
                   COALESCE(SUM(bin.actual_qty), 0) - bi.qty AS difference
            FROM doc_bom b
            JOIN doc_bom_item bi ON bi.parent = b.name
            LEFT JOIN doc_bin bin
              ON bin.item_code = bi.item_code
             AND bin.warehouse = b.default_source_warehouse
            WHERE b.company = $1
            GROUP BY b.name, b.item, bi.item_code, bi.qty
            ORDER BY b.name, bi.item_code
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "job_card_summary",
        label: "Ringkasan Kartu Kerja",
        module: "Manufacturing",
        permission_slug: "work_order",
        sql: r#"
            SELECT jc.name, jc.work_order, jc.operation, jc.status, jc.for_quantity,
                   jc.total_completed_qty, jc.process_loss_qty, jc.total_time_in_mins,
                   jc.posting_date
            FROM doc_job_card jc
            WHERE jc.company = $1
              AND ($2::date IS NULL OR jc.posting_date >= $2)
              AND ($3::date IS NULL OR jc.posting_date <= $3)
            ORDER BY jc.posting_date, jc.name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "production_plan_summary",
        label: "Ringkasan Rencana Produksi",
        module: "Manufacturing",
        permission_slug: "work_order",
        sql: r#"
            SELECT name, company, item_code, status, posting_date,
                   total_planned_qty, total_produced_qty, from_date, to_date
            FROM doc_production_plan
            WHERE company = $1
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            ORDER BY posting_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "quality_inspection_summary",
        label: "Ringkasan Inspeksi Mutu",
        module: "Quality",
        permission_slug: "quality_inspection",
        sql: r#"
            SELECT qi.name, qi.company, qi.report_date, qi.item_code, qi.item_name,
                   qi.status, qi.inspection_type, qi.reference_type, qi.reference_name
            FROM doc_quality_inspection qi
            WHERE qi.company = $1
              AND ($2::date IS NULL OR qi.report_date >= $2)
              AND ($3::date IS NULL OR qi.report_date <= $3)
            ORDER BY qi.report_date, qi.name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "process_loss_report",
        label: "Laporan Susut Proses",
        module: "Manufacturing",
        permission_slug: "work_order",
        sql: r#"
            SELECT jc.work_order, jc.production_item,
                   COALESCE(SUM(jc.for_quantity), 0) AS for_quantity,
                   COALESCE(SUM(jc.total_completed_qty), 0) AS completed_qty,
                   COALESCE(SUM(jc.process_loss_qty), 0) AS process_loss_qty
            FROM doc_job_card jc
            WHERE jc.company = $1 AND jc.docstatus = 1
              AND ($2::date IS NULL OR jc.posting_date >= $2)
              AND ($3::date IS NULL OR jc.posting_date <= $3)
            GROUP BY jc.work_order, jc.production_item
            ORDER BY jc.work_order
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "downtime_analysis",
        label: "Analisis Waktu Henti",
        module: "Manufacturing",
        permission_slug: "work_order",
        sql: r#"
            SELECT workstation, stop_reason,
                   COALESCE(SUM(EXTRACT(EPOCH FROM (to_time - from_time)) / 60), 0) AS downtime_minutes,
                   COUNT(*) AS entries
            FROM doc_downtime_entry
            WHERE ($2::date IS NULL OR from_time::date >= $2)
              AND ($3::date IS NULL OR from_time::date <= $3)
            GROUP BY workstation, stop_reason
            ORDER BY workstation, stop_reason
        "#,
    },
    GroupedReportSpec {
        id: "cost_of_poor_quality",
        label: "Biaya Mutu Buruk",
        module: "Quality",
        permission_slug: "quality_inspection",
        sql: r#"
            SELECT item_code, COALESCE(item_name, item_code) AS item_name,
                   COUNT(*) AS inspection_count,
                   COUNT(*) FILTER (WHERE LOWER(COALESCE(status, '')) = 'rejected') AS rejected_count
            FROM doc_quality_inspection
            WHERE company = $1
              AND ($2::date IS NULL OR report_date >= $2)
              AND ($3::date IS NULL OR report_date <= $3)
            GROUP BY item_code, item_name
            ORDER BY rejected_count DESC, item_code
        "#,
    },
    GroupedReportSpec {
        id: "procurement_tracker",
        label: "Pelacak Pengadaan",
        module: "Buying",
        permission_slug: "purchase_order",
        sql: r#"
            SELECT name AS purchase_order, transaction_date, supplier, supplier_name,
                   status, grand_total, per_received, per_billed
            FROM doc_purchase_order
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            ORDER BY transaction_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "purchase_order_analysis",
        label: "Analisis Pesanan Pembelian",
        module: "Buying",
        permission_slug: "purchase_order",
        sql: r#"
            SELECT supplier, COALESCE(MAX(supplier_name), '') AS supplier_name,
                   COUNT(*) AS order_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount,
                   COALESCE(SUM(total_qty), 0) AS total_qty
            FROM doc_purchase_order
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            GROUP BY supplier
            ORDER BY total_amount DESC
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "purchase_order_trends",
        label: "Tren Pesanan Pembelian",
        module: "Buying",
        permission_slug: "purchase_order",
        sql: r#"
            SELECT to_char(transaction_date, 'YYYY-MM') AS period,
                   COUNT(*) AS order_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount
            FROM doc_purchase_order
            WHERE company = $1 AND transaction_date IS NOT NULL
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            GROUP BY 1
            ORDER BY 1
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "item_wise_purchase_history",
        label: "Riwayat Pembelian per Barang",
        module: "Buying",
        permission_slug: "purchase_order",
        sql: r#"
            SELECT poi.item_code,
                   COALESCE(poi.item_name, poi.item_code) AS item_name,
                   po.supplier,
                   COALESCE(SUM(poi.qty), 0) AS qty,
                   COALESCE(SUM(poi.amount), 0) AS amount
            FROM doc_purchase_order_item poi
            JOIN doc_purchase_order po ON po.name = poi.parent
            WHERE po.company = $1
              AND ($2::date IS NULL OR po.transaction_date >= $2)
              AND ($3::date IS NULL OR po.transaction_date <= $3)
            GROUP BY poi.item_code, poi.item_name, po.supplier
            ORDER BY poi.item_code, po.supplier
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "purchase_analytics",
        label: "Analitik Pembelian",
        module: "Buying",
        permission_slug: "purchase_invoice",
        sql: r#"
            SELECT to_char(pi.posting_date, 'YYYY-MM') AS period, pi.supplier,
                   COALESCE(MAX(pi.supplier_name), '') AS supplier_name,
                   COUNT(*) AS invoice_count,
                   COALESCE(SUM(pi.grand_total), 0) AS total_amount
            FROM doc_purchase_invoice pi
            WHERE pi.company = $1 AND pi.posting_date IS NOT NULL
              AND ($2::date IS NULL OR pi.posting_date >= $2)
              AND ($3::date IS NULL OR pi.posting_date <= $3)
            GROUP BY 1, pi.supplier
            ORDER BY 1, pi.supplier
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "supplier_quotation_comparison",
        label: "Perbandingan Penawaran Pemasok",
        module: "Buying",
        permission_slug: "purchase_order",
        sql: r#"
            SELECT name AS quotation, supplier, supplier_name, status,
                   transaction_date, valid_till, grand_total
            FROM doc_supplier_quotation
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            ORDER BY transaction_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "purchase_receipt_trends",
        label: "Tren Penerimaan Barang",
        module: "Buying",
        permission_slug: "purchase_order",
        sql: r#"
            SELECT to_char(posting_date, 'YYYY-MM') AS period,
                   COUNT(*) AS receipt_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount
            FROM doc_purchase_receipt
            WHERE company = $1 AND posting_date IS NOT NULL
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY 1
            ORDER BY 1
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "sales_order_analysis",
        label: "Analisis Pesanan Penjualan",
        module: "Selling",
        permission_slug: "sales_order",
        sql: r#"
            SELECT customer, COALESCE(MAX(customer_name), '') AS customer_name,
                   COUNT(*) AS order_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount
            FROM doc_sales_order
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            GROUP BY customer
            ORDER BY total_amount DESC
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "sales_order_trends",
        label: "Tren Pesanan Penjualan",
        module: "Selling",
        permission_slug: "sales_order",
        sql: r#"
            SELECT to_char(transaction_date, 'YYYY-MM') AS period,
                   COUNT(*) AS order_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount
            FROM doc_sales_order
            WHERE company = $1 AND transaction_date IS NOT NULL
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            GROUP BY 1
            ORDER BY 1
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "quotation_trends",
        label: "Tren Penawaran",
        module: "Selling",
        permission_slug: "sales_order",
        sql: r#"
            SELECT to_char(transaction_date, 'YYYY-MM') AS period,
                   COUNT(*) AS quotation_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount
            FROM doc_quotation
            WHERE company = $1 AND transaction_date IS NOT NULL
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            GROUP BY 1
            ORDER BY 1
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "item_wise_sales_history",
        label: "Riwayat Penjualan per Barang",
        module: "Selling",
        permission_slug: "sales_order",
        sql: r#"
            SELECT soi.item_code,
                   COALESCE(soi.item_name, soi.item_code) AS item_name,
                   so.customer,
                   COALESCE(SUM(soi.qty), 0) AS qty,
                   COALESCE(SUM(soi.amount), 0) AS amount
            FROM doc_sales_order_item soi
            JOIN doc_sales_order so ON so.name = soi.parent
            WHERE so.company = $1
              AND ($2::date IS NULL OR so.transaction_date >= $2)
              AND ($3::date IS NULL OR so.transaction_date <= $3)
            GROUP BY soi.item_code, soi.item_name, so.customer
            ORDER BY soi.item_code, so.customer
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "customers_without_any_sales_transactions",
        label: "Pelanggan Tanpa Transaksi Penjualan",
        module: "Selling",
        permission_slug: "sales_order",
        sql: r#"
            SELECT c.name AS customer, c.customer_name, c.customer_group, c.territory
            FROM doc_customer c
            WHERE COALESCE(c.disabled, FALSE) = FALSE
              AND NOT EXISTS (
                  SELECT 1 FROM doc_sales_invoice si
                  WHERE si.customer = c.name AND si.docstatus = 1
              )
            ORDER BY c.name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "inactive_customers",
        label: "Pelanggan Tidak Aktif",
        module: "Selling",
        permission_slug: "sales_order",
        sql: r#"
            SELECT c.name AS customer, c.customer_name,
                   MAX(si.posting_date) AS last_invoice_date
            FROM doc_customer c
            LEFT JOIN doc_sales_invoice si
              ON si.customer = c.name AND si.docstatus = 1
            WHERE COALESCE(c.disabled, FALSE) = FALSE
            GROUP BY c.name, c.customer_name
            HAVING MAX(si.posting_date) IS NULL
                OR MAX(si.posting_date) < CURRENT_DATE - 90
            ORDER BY last_invoice_date NULLS FIRST
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "inactive_sales_items",
        label: "Barang Penjualan Tidak Aktif",
        module: "Selling",
        permission_slug: "sales_order",
        sql: r#"
            SELECT i.name AS item_code, i.item_name
            FROM doc_item i
            WHERE COALESCE(i.disabled, FALSE) = FALSE
              AND COALESCE(i.is_sales_item, TRUE) = TRUE
              AND NOT EXISTS (
                  SELECT 1
                  FROM doc_sales_invoice_item sii
                  JOIN doc_sales_invoice si ON si.name = sii.parent
                  WHERE sii.item_code = i.name
                    AND si.docstatus = 1
                    AND si.posting_date >= CURRENT_DATE - 90
              )
            ORDER BY i.name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "sales_analytics",
        label: "Analitik Penjualan",
        module: "Selling",
        permission_slug: "sales_invoice",
        sql: r#"
            SELECT to_char(si.posting_date, 'YYYY-MM') AS period, si.customer,
                   COALESCE(MAX(si.customer_name), '') AS customer_name,
                   COUNT(*) AS invoice_count,
                   COALESCE(SUM(si.grand_total), 0) AS total_amount
            FROM doc_sales_invoice si
            WHERE si.company = $1 AND si.posting_date IS NOT NULL
              AND ($2::date IS NULL OR si.posting_date >= $2)
              AND ($3::date IS NULL OR si.posting_date <= $3)
            GROUP BY 1, si.customer
            ORDER BY 1, si.customer
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "customer_credit_balance",
        label: "Saldo Kredit Pelanggan",
        module: "Selling",
        permission_slug: "sales_invoice",
        sql: r#"
            SELECT party AS customer,
                   COALESCE(SUM(credit - debit), 0) AS credit_balance
            FROM doc_gl_entry
            WHERE company = $1 AND is_cancelled = FALSE AND party_type = 'Customer'
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY party
            ORDER BY credit_balance DESC
        "#,
    },
    GroupedReportSpec {
        id: "customer_wise_item_price",
        label: "Harga Barang per Pelanggan",
        module: "Selling",
        permission_slug: "sales_order",
        sql: r#"
            SELECT item_code, customer, price_list, currency, price_list_rate,
                   valid_from, valid_upto
            FROM doc_item_price
            WHERE customer IS NOT NULL AND TRIM(customer) <> ''
            ORDER BY customer, item_code
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "sales_pipeline_analytics",
        label: "Analitik Pipeline Penjualan",
        module: "CRM",
        permission_slug: "lead",
        sql: r#"
            SELECT COALESCE(sales_stage, '(Tanpa Tahap)') AS sales_stage,
                   COUNT(*) AS opportunity_count,
                   COALESCE(SUM(opportunity_amount), 0) AS total_amount
            FROM doc_opportunity
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            GROUP BY sales_stage
            ORDER BY total_amount DESC
        "#,
    },
    GroupedReportSpec {
        id: "sales_invoice_trends",
        label: "Tren Faktur Penjualan",
        module: "Accounts",
        permission_slug: "sales_invoice",
        sql: r#"
            SELECT to_char(posting_date, 'YYYY-MM') AS period,
                   COUNT(*) AS invoice_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount
            FROM doc_sales_invoice
            WHERE company = $1 AND posting_date IS NOT NULL
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY 1
            ORDER BY 1
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "purchase_invoice_trends",
        label: "Tren Faktur Pembelian",
        module: "Accounts",
        permission_slug: "purchase_invoice",
        sql: r#"
            SELECT to_char(posting_date, 'YYYY-MM') AS period,
                   COUNT(*) AS invoice_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount
            FROM doc_purchase_invoice
            WHERE company = $1 AND posting_date IS NOT NULL
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY 1
            ORDER BY 1
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "delivery_note_trends",
        label: "Tren Surat Jalan",
        module: "Stock",
        permission_slug: "stock_ledger_entry",
        sql: r#"
            SELECT to_char(posting_date, 'YYYY-MM') AS period,
                   COUNT(*) AS delivery_count,
                   COALESCE(SUM(grand_total), 0) AS total_amount
            FROM doc_delivery_note
            WHERE company = $1 AND posting_date IS NOT NULL
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY 1
            ORDER BY 1
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "lead_conversion_time",
        label: "Waktu Konversi Prospek",
        module: "CRM",
        permission_slug: "lead",
        sql: r#"
            SELECT name AS lead, lead_name, lead_owner, status,
                   creation::date AS created_date, qualified_on,
                   qualified_on - creation::date AS conversion_days
            FROM doc_lead
            WHERE company = $1
              AND ($2::date IS NULL OR creation::date >= $2)
              AND ($3::date IS NULL OR creation::date <= $3)
            ORDER BY creation DESC
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "lead_owner_efficiency",
        label: "Efisiensi Pemilik Prospek",
        module: "CRM",
        permission_slug: "lead",
        sql: r#"
            SELECT lead_owner,
                   COUNT(*) AS lead_count,
                   COUNT(*) FILTER (WHERE LOWER(COALESCE(status, '')) = 'converted') AS converted_count,
                   COUNT(*) FILTER (WHERE LOWER(COALESCE(status, '')) IN ('lost quotation', 'do not contact')) AS lost_count
            FROM doc_lead
            WHERE company = $1
              AND ($2::date IS NULL OR creation::date >= $2)
              AND ($3::date IS NULL OR creation::date <= $3)
            GROUP BY lead_owner
            ORDER BY lead_count DESC
        "#,
    },
    GroupedReportSpec {
        id: "lost_opportunity",
        label: "Peluang Hilang",
        module: "CRM",
        permission_slug: "lead",
        sql: r#"
            SELECT name AS opportunity, party_name, customer_name, sales_stage,
                   opportunity_amount, order_lost_reason, lost_on, expected_closing
            FROM doc_opportunity
            WHERE company = $1 AND LOWER(COALESCE(status, '')) = 'lost'
            ORDER BY lost_on DESC NULLS LAST
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "opportunity_summary_by_sales_stage",
        label: "Ringkasan Peluang per Tahap Penjualan",
        module: "CRM",
        permission_slug: "lead",
        sql: r#"
            SELECT COALESCE(sales_stage, '(Tanpa Tahap)') AS sales_stage,
                   COUNT(*) AS opportunity_count,
                   COALESCE(SUM(opportunity_amount), 0) AS total_amount,
                   COALESCE(AVG(probability), 0) AS avg_probability
            FROM doc_opportunity
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            GROUP BY sales_stage
            ORDER BY total_amount DESC
        "#,
    },
    GroupedReportSpec {
        id: "campaign_efficiency",
        label: "Efisiensi Kampanye",
        module: "CRM",
        permission_slug: "lead",
        sql: r#"
            SELECT COALESCE(utm_campaign, '(Tanpa Kampanye)') AS campaign,
                   COUNT(*) AS lead_count,
                   COUNT(*) FILTER (WHERE LOWER(COALESCE(status, '')) = 'converted') AS converted_count
            FROM doc_lead
            WHERE company = $1
              AND ($2::date IS NULL OR creation::date >= $2)
              AND ($3::date IS NULL OR creation::date <= $3)
            GROUP BY utm_campaign
            ORDER BY lead_count DESC
        "#,
    },
    GroupedReportSpec {
        id: "prospects_engaged_but_not_converted",
        label: "Prospek Terlibat Belum Konversi",
        module: "CRM",
        permission_slug: "lead",
        sql: r#"
            SELECT name AS lead, lead_name, lead_owner, status, email_id, mobile_no,
                   creation::date AS created_date
            FROM doc_lead
            WHERE company = $1
              AND LOWER(COALESCE(status, '')) IN ('open', 'replied', 'interested', 'opportunity', 'quotation')
              AND ($2::date IS NULL OR creation::date >= $2)
              AND ($3::date IS NULL OR creation::date <= $3)
            ORDER BY creation DESC
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "first_response_time_for_opportunity",
        label: "Waktu Respons Pertama Peluang",
        module: "CRM",
        permission_slug: "lead",
        sql: r#"
            SELECT name AS opportunity, party_name, customer_name, status,
                   first_response_time, creation::date AS created_date, transaction_date
            FROM doc_opportunity
            WHERE company = $1 AND first_response_time IS NOT NULL
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            ORDER BY first_response_time DESC
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "project_summary",
        label: "Ringkasan Proyek",
        module: "Projects",
        permission_slug: "project",
        sql: r#"
            SELECT name AS project, project_name, status, percent_complete,
                   expected_start_date, expected_end_date, total_sales_amount,
                   total_billed_amount, total_costing_amount, gross_margin
            FROM doc_project
            WHERE company = $1
              AND ($2::date IS NULL OR expected_start_date >= $2)
              AND ($3::date IS NULL OR expected_start_date <= $3)
            ORDER BY name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "daily_timesheet_summary",
        label: "Ringkasan Timesheet Harian",
        module: "Projects",
        permission_slug: "timesheet",
        sql: r#"
            SELECT t.start_date,
                   COALESCE(NULLIF(d.project, ''), t.parent_project) AS project,
                   COALESCE(SUM(d.hours), 0) AS hours,
                   COALESCE(SUM(d.billing_amount), 0) AS billing_amount,
                   COALESCE(SUM(d.costing_amount), 0) AS costing_amount
            FROM doc_timesheet t
            JOIN doc_timesheet_detail d
              ON d.parent = t.name AND d.parentfield = 'time_logs'
            WHERE t.company = $1 AND t.docstatus = 1
              AND ($2::date IS NULL OR t.start_date >= $2)
              AND ($3::date IS NULL OR t.start_date <= $3)
            GROUP BY t.start_date, COALESCE(NULLIF(d.project, ''), t.parent_project)
            ORDER BY t.start_date, project
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "delayed_tasks_summary",
        label: "Ringkasan Tugas Terlambat",
        module: "Projects",
        permission_slug: "project",
        sql: r#"
            SELECT project,
                   COUNT(*) AS delayed_task_count,
                   COALESCE(AVG(progress), 0) AS avg_progress,
                   MIN(exp_end_date) AS earliest_due
            FROM doc_task
            WHERE company = $1 AND exp_end_date IS NOT NULL AND exp_end_date < NOW()
              AND LOWER(COALESCE(status, '')) NOT IN ('completed', 'cancelled', 'template')
            GROUP BY project
            ORDER BY delayed_task_count DESC
        "#,
    },
    GroupedReportSpec {
        id: "project_wise_stock_tracking",
        label: "Lacak Stok per Proyek",
        module: "Projects",
        permission_slug: "project",
        sql: r#"
            SELECT project, item_code, warehouse,
                   COALESCE(SUM(actual_qty), 0) AS net_qty,
                   COALESCE(SUM(stock_value_difference), 0) AS stock_value
            FROM doc_stock_ledger_entry
            WHERE company = $1 AND project IS NOT NULL AND TRIM(project) <> ''
              AND COALESCE(is_cancelled, FALSE) = FALSE
              AND ($2::date IS NULL OR posting_date >= $2)
              AND ($3::date IS NULL OR posting_date <= $3)
            GROUP BY project, item_code, warehouse
            ORDER BY project, item_code
        "#,
    },
    GroupedReportSpec {
        id: "maintenance_schedules",
        label: "Jadwal Pemeliharaan",
        module: "Maintenance",
        permission_slug: "project",
        sql: r#"
            SELECT name AS maintenance_schedule, company, customer, customer_name,
                   transaction_date, status
            FROM doc_maintenance_schedule
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            ORDER BY transaction_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "issue_summary",
        label: "Ringkasan Tiket Layanan",
        module: "Support",
        permission_slug: "issue",
        sql: r#"
            SELECT status, priority,
                   COUNT(*) AS issue_count,
                   COALESCE(AVG(first_response_time), 0) AS avg_first_response_time
            FROM doc_issue
            WHERE company = $1
              AND ($2::date IS NULL OR COALESCE(opening_date, creation::date) >= $2)
              AND ($3::date IS NULL OR COALESCE(opening_date, creation::date) <= $3)
            GROUP BY status, priority
            ORDER BY issue_count DESC
        "#,
    },
    GroupedReportSpec {
        id: "issue_analytics",
        label: "Analitik Tiket Layanan",
        module: "Support",
        permission_slug: "issue",
        sql: r#"
            SELECT COALESCE(issue_type, '(Tanpa Jenis)') AS issue_type,
                   COUNT(*) AS issue_count,
                   COUNT(*) FILTER (WHERE LOWER(COALESCE(status, '')) IN ('resolved', 'closed')) AS resolved_count
            FROM doc_issue
            WHERE company = $1
              AND ($2::date IS NULL OR COALESCE(opening_date, creation::date) >= $2)
              AND ($3::date IS NULL OR COALESCE(opening_date, creation::date) <= $3)
            GROUP BY issue_type
            ORDER BY issue_count DESC
        "#,
    },
    GroupedReportSpec {
        id: "first_response_time_for_issues",
        label: "Waktu Respons Pertama Tiket",
        module: "Support",
        permission_slug: "issue",
        sql: r#"
            SELECT name AS issue, subject, status, priority, first_response_time,
                   opening_date, first_responded_on
            FROM doc_issue
            WHERE company = $1 AND first_response_time IS NOT NULL
              AND ($2::date IS NULL OR COALESCE(opening_date, creation::date) >= $2)
              AND ($3::date IS NULL OR COALESCE(opening_date, creation::date) <= $3)
            ORDER BY first_response_time DESC
            LIMIT 500
        "#,
    },
    GroupedReportSpec {
        id: "support_hour_distribution",
        label: "Distribusi Jam Layanan",
        module: "Support",
        permission_slug: "issue",
        sql: r#"
            SELECT EXTRACT(HOUR FROM COALESCE(opening_time, '00:00'::time))::int AS hour_of_day,
                   COUNT(*) AS issue_count
            FROM doc_issue
            WHERE company = $1
              AND ($2::date IS NULL OR COALESCE(opening_date, creation::date) >= $2)
              AND ($3::date IS NULL OR COALESCE(opening_date, creation::date) <= $3)
            GROUP BY 1
            ORDER BY 1
        "#,
    },
    GroupedReportSpec {
        id: "subcontract_order_summary",
        label: "Ringkasan Pesanan Maklon",
        module: "Subcontracting",
        permission_slug: "subcontracting_order",
        sql: r#"
            SELECT name AS subcontracting_order, supplier, supplier_name, status,
                   transaction_date, schedule_date, total_qty, total, per_received
            FROM doc_subcontracting_order
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            ORDER BY transaction_date, name
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "subcontracted_items_to_be_delivered",
        label: "Barang Maklon Belum Diterima",
        module: "Subcontracting",
        permission_slug: "subcontracting_order",
        sql: r#"
            SELECT so.name AS subcontracting_order, soi.item_code, soi.item_name,
                   soi.qty, soi.received_qty,
                   COALESCE(soi.qty, 0) - COALESCE(soi.received_qty, 0) AS pending_qty
            FROM doc_subcontracting_order so
            JOIN doc_subcontracting_order_item soi ON soi.parent = so.name
            WHERE so.company = $1
              AND COALESCE(soi.qty, 0) > COALESCE(soi.received_qty, 0)
            ORDER BY so.name, soi.item_code
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "subcontracted_raw_materials_to_be_received",
        label: "Bahan Baku Maklon Belum Diterima",
        module: "Subcontracting",
        permission_slug: "subcontracting_order",
        sql: r#"
            SELECT s.parent AS subcontracting_order, s.rm_item_code AS item_code,
                   s.required_qty, s.supplied_qty, s.consumed_qty,
                   COALESCE(s.required_qty, 0) - COALESCE(s.supplied_qty, 0) AS pending_supply_qty
            FROM doc_subcontracting_order_supplied_item s
            JOIN doc_subcontracting_order so ON so.name = s.parent
            WHERE so.company = $1
              AND COALESCE(s.required_qty, 0) > COALESCE(s.supplied_qty, 0)
            ORDER BY s.parent, s.rm_item_code
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "subcontracted_raw_materials_to_be_transferred",
        label: "Bahan Baku Maklon Belum Ditransfer",
        module: "Subcontracting",
        permission_slug: "subcontracting_order",
        sql: r#"
            SELECT s.parent AS subcontracting_order, s.rm_item_code AS item_code,
                   s.required_qty, s.supplied_qty, s.stock_reserved_qty,
                   s.total_supplied_qty
            FROM doc_subcontracting_order_supplied_item s
            JOIN doc_subcontracting_order so ON so.name = s.parent
            WHERE so.company = $1
              AND COALESCE(s.supplied_qty, 0) < COALESCE(s.required_qty, 0)
            ORDER BY s.parent, s.rm_item_code
            LIMIT 1000
        "#,
    },
    GroupedReportSpec {
        id: "subcontracting_inward_order_summary",
        label: "Ringkasan Order Masuk Maklon",
        module: "Subcontracting",
        permission_slug: "subcontracting_order",
        sql: r#"
            SELECT name AS inward_order, customer, customer_name, status,
                   transaction_date, per_raw_material_received, per_produced, per_delivered
            FROM doc_subcontracting_inward_order
            WHERE company = $1
              AND ($2::date IS NULL OR transaction_date >= $2)
              AND ($3::date IS NULL OR transaction_date <= $3)
            ORDER BY transaction_date, name
            LIMIT 1000
        "#,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn grouped_report_ids_are_unique_and_cover_all_modules() {
        let ids: BTreeSet<&str> = all_specs().iter().map(|spec| spec.id).collect();
        assert_eq!(ids.len(), all_specs().len());
        for id in [
            "account_balance",
            "stock_balance",
            "bom_explorer",
            "procurement_tracker",
            "sales_register",
            "fixed_asset_register",
            "sales_pipeline_analytics",
            "project_summary",
            "issue_summary",
            "quality_inspection_summary",
            "subcontract_order_summary",
        ] {
            assert!(spec_for(id).is_some(), "spesifikasi laporan {id} hilang");
        }
    }
}
