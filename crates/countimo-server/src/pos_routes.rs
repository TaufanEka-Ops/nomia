//! POS Invoice submit: validates tendered payments, posts GL + stock atomically, and records
//! paid/change amounts on the document.
//!
//! Reuses the existing ledger (`LedgerVoucherInput::PosInvoice`) and stock (`Delivery Note`
//! outgoing semantics) engines instead of duplicating valuation or double-entry logic.

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::post;
use chrono::NaiveDate;
use countimo_ledger::{
    InvoiceTaxChargeLine, LedgerEngine, LedgerVoucherInput, PosInvoiceVoucher, PosPaymentModeLine,
    SalesInvoiceLine, TaxAddDeduct, TaxChargeType, compute_invoice_schedule,
};
use countimo_rbac::AuthorizedTx;
use countimo_stock::{DeliveryNoteVoucher, StockEngine, StockMovementLine, StockVoucherInput};
use countimo_types::{AuthPrincipal, PermissionAction};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{PgConnection, Row};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::ledger_lifecycle_routes::{cancel_posting_artifacts, load_ledger_context};
use crate::lifecycle::{
    CancelOutcome, acquire_locks, apply_bins, enqueue_repost, ensure_policy,
    ensure_serials_available, insert_sle, is_backdated, load_bins,
};
use crate::repost_worker::{insert_gl_entry, insert_payment_ledger_entry, load_stock_context};

/// Result of one successful POS Invoice submit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PosSubmitOutcome {
    pub voucher_no: String,
    pub grand_total: Decimal,
    pub paid_amount: Decimal,
    pub change_amount: Decimal,
    pub gl_entries: usize,
    pub stock_ledger_entries: usize,
    pub repost_queued: usize,
}

struct PosHeader {
    company: String,
    posting_date: NaiveDate,
    customer: String,
    currency: String,
    conversion_rate: Decimal,
    update_stock: bool,
    set_warehouse: Option<String>,
    discount_amount: Decimal,
    additional_discount_percentage: Decimal,
    debit_to: String,
    change_account: Option<String>,
    cash_bank_account: Option<String>,
    cost_center: Option<String>,
    project: Option<String>,
    docstatus: i16,
}

struct PosItem {
    name: String,
    item_code: String,
    qty: Decimal,
    rate: Decimal,
    line_discount: Decimal,
    income_account: String,
    warehouse: Option<String>,
    cost_center: Option<String>,
    project: Option<String>,
    serial_no: Option<String>,
    batch_no: Option<String>,
    serial_and_batch_bundle: Option<String>,
}

struct PosPayment {
    mode_of_payment: String,
    account: String,
    amount: Decimal,
}

async fn load_header(conn: &mut PgConnection, name: &str) -> Result<PosHeader, ServerError> {
    let row = sqlx::query(
        "SELECT company, posting_date, customer, customer_name, currency, conversion_rate, \
                update_stock, set_warehouse, discount_amount, additional_discount_percentage, \
                debit_to, account_for_change_amount, cash_bank_account, cost_center, project, docstatus \
         FROM doc_pos_invoice WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("POS Invoice '{name}' tidak ditemukan")))?;

    let company: Option<String> = row.try_get("company")?;
    let company = company.ok_or_else(|| {
        ServerError::Validation(format!("POS Invoice '{name}' tidak memiliki company"))
    })?;
    let posting_date: Option<NaiveDate> = row.try_get("posting_date")?;
    let posting_date = posting_date.ok_or_else(|| {
        ServerError::Validation("tanggal posting POS Invoice wajib diisi".to_owned())
    })?;
    let customer: Option<String> = row.try_get("customer")?;
    let customer_name: Option<String> = row.try_get("customer_name")?;
    let customer = customer
        .filter(|value| !value.trim().is_empty())
        .or(customer_name)
        .ok_or_else(|| ServerError::Validation("pelanggan POS Invoice wajib diisi".to_owned()))?;
    let currency: Option<String> = row.try_get("currency")?;
    let currency = currency
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| ServerError::Validation("mata uang POS Invoice wajib diisi".to_owned()))?;
    let conversion_rate: Decimal = row.try_get("conversion_rate")?;
    let debit_to: Option<String> = row.try_get("debit_to")?;
    let debit_to = debit_to
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| {
            ServerError::Validation("akun piutang (debit_to) POS Invoice wajib diisi".to_owned())
        })?;
    Ok(PosHeader {
        company,
        posting_date,
        customer,
        currency,
        conversion_rate,
        update_stock: row.try_get("update_stock")?,
        set_warehouse: row.try_get("set_warehouse")?,
        discount_amount: row.try_get("discount_amount")?,
        additional_discount_percentage: row.try_get("additional_discount_percentage")?,
        debit_to,
        change_account: row.try_get("account_for_change_amount")?,
        cash_bank_account: row.try_get("cash_bank_account")?,
        cost_center: row.try_get("cost_center")?,
        project: row.try_get("project")?,
        docstatus: row.try_get("docstatus")?,
    })
}

async fn load_items(conn: &mut PgConnection, name: &str) -> Result<Vec<PosItem>, ServerError> {
    let rows = sqlx::query(
        "SELECT name, item_code, qty, rate, price_list_rate, discount_amount, discount_percentage, \
                income_account, warehouse, cost_center, project, \
                serial_no, batch_no, serial_and_batch_bundle \
         FROM doc_pos_invoice_item WHERE parent = $1 AND parentfield = 'items' \
         ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Err(ServerError::Validation(
            "POS Invoice harus memiliki minimal satu item".to_owned(),
        ));
    }
    let mut items = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        let item_code: Option<String> = row.try_get("item_code")?;
        let item_code = item_code
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ServerError::Validation(format!("item baris {} tanpa kode", index + 1))
            })?;
        let income_account: Option<String> = row.try_get("income_account")?;
        let income_account = income_account
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ServerError::Validation(format!("akun pendapatan item '{item_code}' wajib diisi"))
            })?;
        let qty: Decimal = row.try_get("qty")?;
        if qty <= Decimal::ZERO {
            return Err(ServerError::Validation(format!(
                "kuantitas item '{item_code}' harus lebih besar dari 0"
            )));
        }
        let raw_rate: Decimal = row.try_get("rate")?;
        let price_list_rate: Decimal = row.try_get("price_list_rate")?;
        let disc_amt: Decimal = row.try_get("discount_amount")?;
        let disc_pct: Decimal = row.try_get("discount_percentage")?;
        if disc_amt < Decimal::ZERO || disc_pct < Decimal::ZERO {
            return Err(ServerError::Validation(format!(
                "diskon item '{item_code}' tidak boleh negatif"
            )));
        }
        let (unit_rate, line_discount) = if price_list_rate > Decimal::ZERO {
            if raw_rate < price_list_rate {
                (price_list_rate, qty * (price_list_rate - raw_rate))
            } else if disc_amt > Decimal::ZERO {
                (price_list_rate, qty * disc_amt)
            } else if disc_pct > Decimal::ZERO {
                (
                    price_list_rate,
                    qty * price_list_rate * disc_pct / Decimal::from(100),
                )
            } else {
                (raw_rate, Decimal::ZERO)
            }
        } else if disc_amt > Decimal::ZERO {
            (raw_rate, qty * disc_amt)
        } else if disc_pct > Decimal::ZERO {
            (raw_rate, qty * raw_rate * disc_pct / Decimal::from(100))
        } else {
            (raw_rate, Decimal::ZERO)
        };
        items.push(PosItem {
            name: row.try_get("name")?,
            item_code,
            qty,
            rate: unit_rate,
            line_discount,
            income_account,
            warehouse: row.try_get("warehouse")?,
            cost_center: row.try_get("cost_center")?,
            project: row.try_get("project")?,
            serial_no: row.try_get("serial_no").unwrap_or_default(),
            batch_no: row.try_get("batch_no").unwrap_or_default(),
            serial_and_batch_bundle: row.try_get("serial_and_batch_bundle").unwrap_or_default(),
        });
    }
    Ok(items)
}

async fn load_payments(
    conn: &mut PgConnection,
    name: &str,
    header: &PosHeader,
) -> Result<Vec<PosPayment>, ServerError> {
    let rows = sqlx::query(
        "SELECT mode_of_payment, account, amount FROM doc_sales_invoice_payment \
         WHERE parent = $1 AND parentfield = 'payments' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Err(ServerError::Validation(
            "POS Invoice memerlukan minimal satu pembayaran".to_owned(),
        ));
    }
    let mut payments = Vec::with_capacity(rows.len());
    for row in rows {
        let mode_of_payment: Option<String> = row.try_get("mode_of_payment")?;
        let account: Option<String> = row.try_get("account")?;
        let account = account
            .filter(|value| !value.trim().is_empty())
            .or_else(|| header.cash_bank_account.clone())
            .ok_or_else(|| {
                ServerError::Validation(format!(
                    "akun pembayaran '{}' wajib diisi",
                    mode_of_payment.as_deref().unwrap_or("?")
                ))
            })?;
        let amount: Decimal = row.try_get("amount")?;
        if amount <= Decimal::ZERO {
            return Err(ServerError::Validation(format!(
                "nominal pembayaran '{}' harus lebih besar dari 0",
                mode_of_payment.as_deref().unwrap_or("?")
            )));
        }
        payments.push(PosPayment {
            mode_of_payment: mode_of_payment.unwrap_or_default(),
            account,
            amount,
        });
    }
    Ok(payments)
}

/// Resolves the account credited for POS change.
///
/// An explicit `account_for_change_amount` always wins. Without it, mixed-mode
/// payments (more than one tender row) are rejected instead of silently
/// crediting the first tender, and a single cash tender falls back to its own
/// account.
async fn resolve_change_account(
    conn: &mut PgConnection,
    explicit: Option<&str>,
    payments: &[PosPayment],
    change_amount: Decimal,
) -> Result<Option<String>, ServerError> {
    if change_amount <= Decimal::ZERO {
        return Ok(None);
    }
    if let Some(account) = explicit
        .map(str::trim)
        .filter(|account| !account.is_empty())
    {
        return Ok(Some(account.to_owned()));
    }
    if payments.len() > 1 {
        return Err(ServerError::Validation(
            "akun kembalian (account_for_change_amount) wajib diisi untuk pembayaran multi-metode"
                .to_owned(),
        ));
    }
    let Some(payment) = payments.first() else {
        return Err(ServerError::Validation(
            "akun kembalian tidak ditemukan: tidak ada pembayaran".to_owned(),
        ));
    };
    let is_cash: Option<bool> =
        sqlx::query_scalar("SELECT (type = 'Cash') FROM doc_mode_of_payment WHERE name = $1")
            .bind(&payment.mode_of_payment)
            .fetch_optional(&mut *conn)
            .await?;
    if is_cash.unwrap_or(false)
        || payment.mode_of_payment.eq_ignore_ascii_case("cash")
        || payment.mode_of_payment.eq_ignore_ascii_case("tunai")
    {
        Ok(Some(payment.account.clone()))
    } else {
        Err(ServerError::Validation(format!(
            "akun kembalian (account_for_change_amount) wajib diisi: pembayaran '{}' bukan tunai",
            payment.mode_of_payment
        )))
    }
}

async fn load_taxes(
    conn: &mut PgConnection,
    name: &str,
) -> Result<Vec<InvoiceTaxChargeLine>, ServerError> {
    let rows = sqlx::query(
        "SELECT name, charge_type, account_head, rate, tax_amount, row_id, description, \
                cost_center, project, included_in_print_rate \
         FROM doc_sales_taxes_and_charges WHERE parent = $1 AND parentfield = 'taxes' \
         ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let names: Vec<String> = rows.iter().map(|row| row.get("name")).collect();
    // Only rows with an account_head are posted. Previous-row references must be resolved in the
    // ORIGINAL row order and then mapped into the KEPT (posted) indices, otherwise a skipped row
    // silently shifts every chained reference.
    let mut kept_original = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let account_head: Option<String> = row.try_get("account_head")?;
        if account_head.is_some_and(|value| !value.trim().is_empty()) {
            kept_original.push(index);
        }
    }
    let kept_position = |original: usize| kept_original.iter().position(|&row| row == original);

    let mut taxes = Vec::with_capacity(kept_original.len());
    for (kept_index, &original) in kept_original.iter().enumerate() {
        let row = &rows[original];
        let account_head: String = row
            .try_get::<Option<String>, _>("account_head")?
            .unwrap_or_default();
        let charge_type_raw: Option<String> = row.try_get("charge_type")?;
        let rate: Decimal = row.try_get("rate")?;
        let tax_amount: Decimal = row.try_get("tax_amount")?;
        let included_in_print_rate: bool = row.try_get("included_in_print_rate")?;
        let row_id: Option<String> = row.try_get("row_id")?;
        let referenced_kept = |kind: &str| -> Result<usize, ServerError> {
            let referenced = previous_row_original(row_id.as_deref(), &names, original)?;
            let mapped = kept_position(referenced).ok_or_else(|| {
                ServerError::Validation(format!(
                    "pajak baris {} ({kind}) merujuk baris {} yang tidak memiliki akun",
                    original + 1,
                    referenced + 1
                ))
            })?;
            if mapped >= kept_index {
                return Err(ServerError::Validation(format!(
                    "pajak baris {} ({kind}) harus merujuk baris pajak sebelumnya",
                    original + 1
                )));
            }
            Ok(mapped)
        };
        let charge_type = match charge_type_raw.as_deref().unwrap_or("Actual") {
            "Actual" => TaxChargeType::Actual {
                amount_trx: tax_amount,
            },
            "On Net Total" => TaxChargeType::OnNetTotal {
                rate_percent: rate,
                included_in_print_rate,
            },
            "On Previous Row Amount" => TaxChargeType::OnPreviousRowAmount {
                row_index: referenced_kept("On Previous Row Amount")?,
                rate_percent: rate,
                included_in_print_rate,
            },
            "On Previous Row Total" => TaxChargeType::OnPreviousRowTotal {
                row_index: referenced_kept("On Previous Row Total")?,
                rate_percent: rate,
                included_in_print_rate,
            },
            other => {
                return Err(ServerError::Validation(format!(
                    "jenis pajak '{other}' belum didukung pada POS Invoice"
                )));
            }
        };
        taxes.push(InvoiceTaxChargeLine {
            account_head,
            charge_type,
            add_deduct: TaxAddDeduct::Add,
            cost_center: row.try_get("cost_center")?,
            project: row.try_get("project")?,
            description: row.try_get("description")?,
        });
    }
    Ok(taxes)
}

/// Resolves a previous-row reference to its ORIGINAL (unfiltered) row index.
pub(crate) fn previous_row_original(
    row_id: Option<&str>,
    names: &[String],
    current: usize,
) -> Result<usize, ServerError> {
    let raw = row_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            ServerError::Validation(format!(
                "pajak baris {} merujuk baris sebelumnya tanpa row_id",
                current + 1
            ))
        })?;
    let index = if let Ok(number) = raw.parse::<usize>() {
        number.saturating_sub(1)
    } else {
        names.iter().position(|name| name == raw).ok_or_else(|| {
            ServerError::Validation(format!(
                "pajak baris {} merujuk row_id '{raw}' yang tidak ditemukan",
                current + 1
            ))
        })?
    };
    if index >= current {
        return Err(ServerError::Validation(format!(
            "pajak baris {} harus merujuk baris sebelumnya",
            current + 1
        )));
    }
    Ok(index)
}

fn quantize2(value: Decimal) -> Decimal {
    value.round_dp(2)
}

/// Submits a stored POS Invoice: validates payment coverage, posts ledger + stock postings in
/// one transaction, then marks the document submitted with paid/change amounts.
pub async fn submit_pos_invoice(
    state: &AppState,
    principal: &AuthPrincipal,
    name: &str,
) -> Result<PosSubmitOutcome, ServerError> {
    ensure_policy(state, principal, "pos_invoice", PermissionAction::Submit).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let outcome = submit_pos_invoice_in_tx(tx.tx_mut(), principal, name).await?;
    tx.commit().await?;
    crate::messaging_routes::emit_lifecycle_webhook(
        state,
        principal,
        "pos_invoice",
        "on_submit",
        name,
    )
    .await;
    Ok(outcome)
}

/// In-transaction POS Invoice submit used by both the POS endpoint and workflow lifecycle dispatch.
pub(crate) async fn submit_pos_invoice_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    name: &str,
) -> Result<PosSubmitOutcome, ServerError> {
    let header = load_header(conn, name).await?;
    if !principal
        .allowed_companies
        .iter()
        .any(|allowed| allowed == &header.company)
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{}'",
            header.company
        )));
    }
    if header.docstatus != 0 {
        return Err(ServerError::Conflict(format!(
            "POS Invoice '{name}' berstatus {} (harus draft)",
            header.docstatus
        )));
    }
    if header.conversion_rate <= Decimal::ZERO {
        return Err(ServerError::Validation(
            "kurs konversi POS Invoice harus lebih besar dari 0".to_owned(),
        ));
    }

    let items = load_items(conn, name).await?;
    let payments = load_payments(conn, name, &header).await?;
    let taxes = load_taxes(conn, name).await?;

    let mut ctx = load_stock_context(conn, &header.company).await?;
    ctx.posting_time = chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap();

    // The client-supplied `grand_total` is not trusted: derive the authoritative total from the
    // stored item lines and taxes with the same schedule the ledger engine uses below.
    let trx_dp = if header
        .currency
        .eq_ignore_ascii_case(&ctx.ledger.base_currency)
    {
        ctx.ledger.clamped_base_precision()
    } else {
        2
    };
    let raw_lines: Vec<(Decimal, Decimal, Decimal)> = items
        .iter()
        .map(|item| (item.qty, item.rate, item.line_discount))
        .collect();
    if header.additional_discount_percentage < Decimal::ZERO {
        return Err(ServerError::Validation(
            "persentase diskon tambahan POS Invoice tidak boleh negatif".to_owned(),
        ));
    }
    let line_subtotal: Decimal = raw_lines
        .iter()
        .map(|&(q, r, d)| (q * r - d).round_dp(trx_dp))
        .sum();
    let effective_global_discount = if header.discount_amount > Decimal::ZERO {
        header.discount_amount
    } else if header.additional_discount_percentage > Decimal::ZERO {
        (line_subtotal * header.additional_discount_percentage / Decimal::from(100))
            .round_dp(trx_dp)
    } else {
        header.discount_amount
    };
    let schedule = compute_invoice_schedule(
        &raw_lines,
        effective_global_discount,
        false,
        &taxes,
        false,
        trx_dp,
    )
    .map_err(|err| ServerError::Validation(err.to_string()))?;
    let net_total: Decimal = schedule.line_posting_trx.iter().copied().sum();
    let total_taxes_and_charges: Decimal = schedule.taxes.iter().map(|t| t.signed_tax_trx).sum();
    let grand_total = schedule.grand_total_trx;
    if grand_total <= Decimal::ZERO {
        return Err(ServerError::Validation(
            "grand total POS Invoice harus lebih besar dari 0".to_owned(),
        ));
    }

    let paid_amount = payments
        .iter()
        .try_fold(Decimal::ZERO, |total, payment| {
            total.checked_add(payment.amount)
        })
        .ok_or_else(|| ServerError::Validation("total pembayaran meluap".to_owned()))?;
    if paid_amount < grand_total {
        return Err(ServerError::Validation(format!(
            "pembayaran kurang: dibayar {paid_amount}, grand total {grand_total}"
        )));
    }
    let change_amount = paid_amount - grand_total;
    let change_account = resolve_change_account(
        conn,
        header.change_account.as_deref(),
        &payments,
        change_amount,
    )
    .await?;

    // Ledger plan: receivable, revenue, tax, split payments, change, and POS settlement.
    let ledger_input = LedgerVoucherInput::PosInvoice(PosInvoiceVoucher {
        voucher_no: name.to_owned(),
        posting_date: header.posting_date,
        transaction_date: None,
        due_date: None,
        customer: header.customer.clone(),
        debit_to_account: header.debit_to.clone(),
        currency: header.currency.clone(),
        conversion_rate: header.conversion_rate,
        is_return: false,
        return_against: None,
        payments: payments
            .iter()
            .map(|payment| PosPaymentModeLine {
                mode_of_payment: payment.mode_of_payment.clone(),
                account: payment.account.clone(),
                amount_trx: payment.amount,
            })
            .collect(),
        change_amount_trx: change_amount,
        change_account,
        update_stock: header.update_stock,
        global_discount_trx: effective_global_discount,
        discount_account: None,
        lines: items
            .iter()
            .map(|item| SalesInvoiceLine {
                detail_no: Some(item.name.clone()),
                qty: item.qty,
                rate_trx: item.rate,
                line_discount_trx: item.line_discount,
                income_account: item.income_account.clone(),
                cost_center: item.cost_center.clone(),
                project: item.project.clone(),
                // COGS is posted by the stock engine from its valuation, not duplicated here.
                stock_cogs: None,
            })
            .collect(),
        taxes,
        cost_center: header.cost_center.clone(),
        project: header.project.clone(),
        finance_book: None,
        remarks: Some(format!("POS Invoice {name}")),
    });
    let ledger_plan = LedgerEngine
        .plan_submit(&ledger_input, &ctx.ledger)
        .map_err(|err| ServerError::Validation(err.to_string()))?;

    // Stock plan (outgoing) reusing Delivery Note semantics when `update_stock` is set.
    // Non-stock items (services) never move stock and must not require a warehouse/bin.
    let mut stock_voucher = None;
    if header.update_stock {
        let item_codes: Vec<String> = items.iter().map(|item| item.item_code.clone()).collect();
        let non_stock_items: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM doc_item WHERE name = ANY($1) AND is_stock_item = FALSE",
        )
        .bind(&item_codes)
        .fetch_all(&mut *conn)
        .await?;
        let stock_items: Vec<&PosItem> = items
            .iter()
            .filter(|item| !non_stock_items.iter().any(|code| code == &item.item_code))
            .collect();
        if !stock_items.is_empty() {
            let mut lines = Vec::with_capacity(stock_items.len());
            for item in stock_items {
                let warehouse = item
                    .warehouse
                    .clone()
                    .or_else(|| header.set_warehouse.clone())
                    .ok_or_else(|| {
                        ServerError::Validation(format!(
                            "item '{}' memerlukan gudang sumber",
                            item.item_code
                        ))
                    })?;
                let mut line = StockMovementLine::new(&item.item_code, item.qty);
                line.detail_no = Some(item.name.clone());
                line.source_warehouse = Some(warehouse);
                line.cost_center = item.cost_center.clone();
                line.project = item.project.clone();
                line.serial_no = item.serial_no.clone();
                line.batch_no = item.batch_no.clone();
                line.serial_and_batch_bundle = item.serial_and_batch_bundle.clone();
                lines.push(line);
            }
            stock_voucher = Some(StockVoucherInput::DeliveryNote(DeliveryNoteVoucher {
                voucher_no: name.to_owned(),
                posting_date: header.posting_date,
                lines,
            }));
        }
    }

    let mut stock_ledger_entries = 0usize;
    let mut repost_queued = 0usize;
    let mut stock_gl_entries = 0usize;
    if let Some(voucher) = stock_voucher {
        let locks = StockEngine.lock_keys_for(std::slice::from_ref(&voucher), &header.company);
        if locks.is_empty() {
            return Err(ServerError::Validation(
                "POS Invoice tidak menyentuh gudang mana pun".to_owned(),
            ));
        }
        acquire_locks(conn, &locks).await?;
        ensure_serials_available(conn, &header.company, &voucher).await?;
        let initial = load_bins(conn, &header.company, &locks).await?;
        let stock_plan = StockEngine
            .plan_submit(&voucher, &ctx, &initial)
            .map_err(|err| ServerError::Validation(err.to_string()))?;
        let backdated = is_backdated(conn, &header.company, &locks, header.posting_date).await?;

        for entry in &stock_plan.stock_ledger_entries {
            insert_sle(conn, entry).await?;
        }
        apply_bins(conn, &header.company, &locks, &stock_plan.resulting_state).await?;
        stock_ledger_entries = stock_plan.stock_ledger_entries.len();

        if let Some(gl) = &stock_plan.ledger_posting_plan {
            for (index, entry) in gl.gl_entries.iter().enumerate() {
                insert_gl_entry(conn, &format!("STKP-{name}"), index, entry).await?;
                stock_gl_entries += 1;
            }
        }
        if backdated {
            repost_queued = enqueue_repost(conn, &voucher, &locks).await?;
        }
    }

    for (index, entry) in ledger_plan.gl_entries.iter().enumerate() {
        insert_gl_entry(conn, &format!("POSP-{name}"), index, entry).await?;
    }
    for (index, entry) in ledger_plan.payment_ledger_entries.iter().enumerate() {
        insert_payment_ledger_entry(conn, &format!("POSP-{name}"), index, entry).await?;
    }

    let base_total = quantize2(line_subtotal * header.conversion_rate);
    let base_net_total = quantize2(net_total * header.conversion_rate);
    let base_tax_total = quantize2(total_taxes_and_charges * header.conversion_rate);
    let base_discount = quantize2(effective_global_discount * header.conversion_rate);
    let base_paid = quantize2(paid_amount * header.conversion_rate);
    let base_change = quantize2(change_amount * header.conversion_rate);
    let base_grand_total = quantize2(grand_total * header.conversion_rate);
    let outstanding = (grand_total - paid_amount).max(Decimal::ZERO);
    sqlx::query(
        "UPDATE doc_pos_invoice SET docstatus = 1, status = 'Paid', \
                total = $2, base_total = $3, net_total = $4, base_net_total = $5, \
                total_taxes_and_charges = $6, base_total_taxes_and_charges = $7, \
                discount_amount = $8, base_discount_amount = $9, \
                grand_total = $10, base_grand_total = $11, \
                paid_amount = $12, base_paid_amount = $13, \
                change_amount = $14, base_change_amount = $15, \
                outstanding_amount = $16, modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .bind(line_subtotal)
    .bind(base_total)
    .bind(net_total)
    .bind(base_net_total)
    .bind(total_taxes_and_charges)
    .bind(base_tax_total)
    .bind(effective_global_discount)
    .bind(base_discount)
    .bind(grand_total)
    .bind(base_grand_total)
    .bind(paid_amount)
    .bind(base_paid)
    .bind(change_amount)
    .bind(base_change)
    .bind(outstanding)
    .execute(&mut *conn)
    .await?;

    Ok(PosSubmitOutcome {
        voucher_no: name.to_owned(),
        grand_total,
        paid_amount,
        change_amount,
        gl_entries: ledger_plan.gl_entries.len() + stock_gl_entries,
        stock_ledger_entries,
        repost_queued,
    })
}

/// In-transaction POS Invoice cancel used by the generic lifecycle endpoint.
pub(crate) async fn cancel_pos_invoice_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let row = sqlx::query(
        "SELECT company, posting_date, docstatus FROM doc_pos_invoice \
         WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("POS Invoice '{name}' tidak ditemukan")))?;
    let company: Option<String> = row.try_get("company")?;
    let company = company.ok_or_else(|| {
        ServerError::Validation(format!("POS Invoice '{name}' tidak memiliki company"))
    })?;
    if !principal
        .allowed_companies
        .iter()
        .any(|allowed| allowed == &company)
        && !(principal.tier.is_admin_server() && principal.allowed_companies.is_empty())
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{company}'"
        )));
    }
    let docstatus: i16 = row.try_get("docstatus")?;
    if docstatus != 1 {
        return Err(ServerError::Conflict(format!(
            "POS Invoice '{name}' berstatus {docstatus} (harus submitted)"
        )));
    }
    let posting_date: Option<NaiveDate> = row.try_get("posting_date")?;
    let posting_date = posting_date.unwrap_or_else(|| chrono::Utc::now().date_naive());
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;
    let artifacts = cancel_posting_artifacts(
        &mut *conn,
        &company,
        &ctx,
        &[name.to_owned()],
        &[name.to_owned(), format!("STK-{name}")],
        &[name.to_owned()],
        &format!("CANCEL-POS-{name}"),
        false,
    )
    .await?;
    sqlx::query(
        "UPDATE doc_pos_invoice SET docstatus = 2, modified = NOW(), modified_by = $2 \
         WHERE name = $1",
    )
    .bind(name)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    Ok(CancelOutcome {
        voucher_type: "POS Invoice".to_owned(),
        voucher_no: name.to_owned(),
        cancelled_sle: artifacts.cancelled_sle,
        reversed_gl: artifacts.reversed_gl,
    })
}

/// Router for POS Invoice actions.
pub fn router() -> axum::Router<AppState> {
    axum::Router::new().route(
        "/api/v1/pos/invoices/{name}/submit",
        post(submit_pos_invoice_handler),
    )
}

async fn submit_pos_invoice_handler(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<PosSubmitOutcome>, ServerError> {
    Ok(Json(submit_pos_invoice(&state, &principal, &name).await?))
}
