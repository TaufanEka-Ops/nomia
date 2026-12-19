//! Extended accounting/stock submittable lifecycle (`exchange_rate_revaluation`,
//! `process_payment_reconciliation`, `unreconcile_payment`,
//! `repost_accounting_ledger`, `repost_payment_ledger`,
//! `repost_item_valuation`, and `stock_reservation_entry`).

use chrono::{NaiveDate, Utc};
use countimo_ledger::{
    JournalEntryLine, JournalEntryVoucher, LedgerEngine, LedgerVoucherInput,
    PaymentReconciliationAllocation, PaymentReconciliationVoucher, UnreconcileAllocationLine,
    UnreconcilePaymentVoucher,
};
use countimo_stock::StockContext;
use countimo_types::{AuthPrincipal, CountimoError};
use rust_decimal::Decimal;
use sqlx::{PgConnection, Row};

use crate::ServerError;
use crate::ledger_lifecycle_routes::{cancel_posting_artifacts, load_ledger_context, persist_plan};
use crate::lifecycle::{CancelOutcome, SubmitOutcome, ensure_company_allowed};

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn ledger_error(err: countimo_ledger::LedgerError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

pub(crate) fn is_extended_accounting_slug(slug: &str) -> bool {
    matches!(
        slug,
        "exchange_rate_revaluation"
            | "process_payment_reconciliation"
            | "unreconcile_payment"
            | "repost_accounting_ledger"
            | "repost_payment_ledger"
            | "repost_item_valuation"
            | "stock_reservation_entry"
    )
}

fn parent_table_for_slug(slug: &str) -> &'static str {
    match slug {
        "exchange_rate_revaluation" => "doc_exchange_rate_revaluation",
        "process_payment_reconciliation" => "doc_process_payment_reconciliation",
        "unreconcile_payment" => "doc_unreconcile_payment",
        "repost_accounting_ledger" => "doc_repost_accounting_ledger",
        "repost_payment_ledger" => "doc_repost_payment_ledger",
        "repost_item_valuation" => "doc_repost_item_valuation",
        "stock_reservation_entry" => "doc_stock_reservation_entry",
        other => panic!("slug akuntansi lanjutan tidak dikenal: {other}"),
    }
}

fn voucher_type_for_slug(slug: &str) -> &'static str {
    match slug {
        "exchange_rate_revaluation" => "Exchange Rate Revaluation",
        "process_payment_reconciliation" => "Process Payment Reconciliation",
        "unreconcile_payment" => "Unreconcile Payment",
        "repost_accounting_ledger" => "Repost Accounting Ledger",
        "repost_payment_ledger" => "Repost Payment Ledger",
        "repost_item_valuation" => "Repost Item Valuation",
        "stock_reservation_entry" => "Stock Reservation Entry",
        other => panic!("slug akuntansi lanjutan tidak dikenal: {other}"),
    }
}

fn date_expr_for_slug(slug: &str) -> &'static str {
    match slug {
        "exchange_rate_revaluation" => "COALESCE(posting_date, CURRENT_DATE)",
        "repost_payment_ledger" => "COALESCE(posting_date, CURRENT_DATE)",
        "repost_item_valuation" => "COALESCE(posting_date, CURRENT_DATE)",
        _ => "CURRENT_DATE",
    }
}

async fn load_company_status(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
) -> Result<(String, Option<NaiveDate>, i16), ServerError> {
    let table = parent_table_for_slug(slug);
    let date_expr = date_expr_for_slug(slug);
    let row = sqlx::query(&format!(
        "SELECT company, {date_expr} AS doc_date, docstatus FROM \"{table}\" \
         WHERE name = $1 FOR UPDATE"
    ))
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
    let company: Option<String> = row.try_get("company")?;
    let company =
        company.ok_or_else(|| validation(format!("dokumen '{name}' tidak memiliki company")))?;
    Ok((company, row.try_get("doc_date")?, row.try_get("docstatus")?))
}

async fn set_docstatus(
    conn: &mut PgConnection,
    table: &str,
    name: &str,
    docstatus: i16,
    modified_by: &str,
) -> Result<(), ServerError> {
    sqlx::query(&format!(
        "UPDATE \"{table}\" SET docstatus = $2, modified = NOW(), modified_by = $3 WHERE name = $1"
    ))
    .bind(name)
    .bind(docstatus)
    .bind(modified_by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub(crate) async fn submit_extended_accounting_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    let (company, doc_date, docstatus) = load_company_status(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &company)?;
    if docstatus != 0 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {docstatus} (harus draft)"
        )));
    }
    let posting_date = doc_date.unwrap_or_else(|| Utc::now().date_naive());
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;
    let gl_entries = match slug {
        "exchange_rate_revaluation" => {
            submit_exchange_rate_revaluation(&mut *conn, name, posting_date, &ctx).await?
        }
        "process_payment_reconciliation" => {
            submit_process_payment_reconciliation(&mut *conn, &company, name, posting_date, &ctx)
                .await?
        }
        "unreconcile_payment" => {
            submit_unreconcile_payment(&mut *conn, &company, name, posting_date, &ctx).await?
        }
        "repost_accounting_ledger" => {
            submit_repost_accounting_ledger(&mut *conn, &company, name).await?
        }
        "repost_payment_ledger" => submit_repost_payment_ledger(&mut *conn, &company, name).await?,
        "repost_item_valuation" => submit_repost_item_valuation(&mut *conn, &company, name).await?,
        "stock_reservation_entry" => submit_stock_reservation(&mut *conn, &company, name).await?,
        _ => unreachable!("slug akuntansi lanjutan sudah disaring"),
    };
    set_docstatus(
        &mut *conn,
        parent_table_for_slug(slug),
        name,
        1,
        &principal.user_id,
    )
    .await?;
    Ok(SubmitOutcome {
        voucher_type: voucher_type_for_slug(slug).to_owned(),
        voucher_no: name.to_owned(),
        stock_ledger_entries: 0,
        gl_entries,
        repost_queued: 0,
    })
}

pub(crate) async fn cancel_extended_accounting_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let (company, doc_date, docstatus) = load_company_status(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &company)?;
    if docstatus != 1 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {docstatus} (harus submitted)"
        )));
    }
    let posting_date = doc_date.unwrap_or_else(|| Utc::now().date_naive());
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;
    let artifacts = cancel_posting_artifacts(
        &mut *conn,
        &company,
        &ctx,
        &[],
        &[name.to_owned()],
        &[name.to_owned()],
        &format!("CANCEL-EXT-{name}"),
        true,
    )
    .await?;
    match slug {
        "exchange_rate_revaluation" => {
            sqlx::query(
                "UPDATE doc_exchange_rate_revaluation SET total_gain_loss = 0, \
                        gain_loss_unbooked = 0, gain_loss_booked = 0, modified = NOW() \
                 WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
        }
        "process_payment_reconciliation" => {
            sqlx::query(
                "UPDATE doc_process_payment_reconciliation SET status = 'Cancelled', \
                        modified = NOW() WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
        }
        "repost_accounting_ledger" => {
            sqlx::query(
                "UPDATE doc_repost_accounting_ledger SET status = 'Cancelled', modified = NOW() \
                 WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
        }
        "repost_payment_ledger" => {
            sqlx::query("UPDATE doc_repost_payment_ledger SET modified = NOW() WHERE name = $1")
                .bind(name)
                .execute(&mut *conn)
                .await?;
        }
        "repost_item_valuation" => {
            sqlx::query(
                "UPDATE doc_repost_item_valuation SET status = 'Cancelled', modified = NOW() \
                 WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
        }
        "stock_reservation_entry" => {
            sqlx::query(
                "UPDATE doc_stock_reservation_entry SET status = 'Cancelled', reserved_qty = 0, \
                        modified = NOW() WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
        }
        _ => {}
    }
    set_docstatus(
        &mut *conn,
        parent_table_for_slug(slug),
        name,
        2,
        &principal.user_id,
    )
    .await?;
    Ok(CancelOutcome {
        voucher_type: voucher_type_for_slug(slug).to_owned(),
        voucher_no: name.to_owned(),
        cancelled_sle: artifacts.cancelled_sle,
        reversed_gl: artifacts.reversed_gl,
    })
}

async fn submit_exchange_rate_revaluation(
    conn: &mut PgConnection,
    name: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<usize, ServerError> {
    let rows = sqlx::query(
        "SELECT name, account, party_type, party, balance_in_account_currency, \
                current_exchange_rate, new_exchange_rate, balance_in_base_currency \
         FROM doc_exchange_rate_revaluation_account \
         WHERE parent = $1 AND parentfield = 'accounts' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Ok(0);
    }
    let gain_loss_account: Option<String> = sqlx::query_scalar(
        "SELECT COALESCE(NULLIF(unrealized_exchange_gain_loss_account, ''), \
                         NULLIF(exchange_gain_loss_account, '')) \
         FROM doc_company WHERE name = $1",
    )
    .bind(&ctx.company)
    .fetch_optional(&mut *conn)
    .await?
    .flatten()
    .and_then(|value: String| nonempty(Some(value)));

    let mut lines = Vec::new();
    let mut total_gain_loss = Decimal::ZERO;
    for row in rows {
        let row_name: String = row.try_get("name")?;
        let account = nonempty(row.try_get("account")?)
            .ok_or_else(|| validation("baris revaluasi wajib memiliki akun"))?;
        let balance_acct: Decimal = row
            .try_get::<Option<Decimal>, _>("balance_in_account_currency")?
            .unwrap_or(Decimal::ZERO);
        let new_rate: Decimal = row
            .try_get::<Option<Decimal>, _>("new_exchange_rate")?
            .unwrap_or(Decimal::ZERO);
        if new_rate <= Decimal::ZERO {
            return Err(validation(format!(
                "new_exchange_rate akun '{account}' harus lebih besar dari 0"
            )));
        }
        let current_rate: Decimal = row
            .try_get::<Option<Decimal>, _>("current_exchange_rate")?
            .filter(|rate| *rate > Decimal::ZERO)
            .or_else(|| {
                let base: Decimal = row
                    .try_get::<Option<Decimal>, _>("balance_in_base_currency")
                    .ok()
                    .flatten()
                    .unwrap_or(Decimal::ZERO);
                if balance_acct.is_zero() {
                    None
                } else {
                    Some(base / balance_acct)
                }
            })
            .unwrap_or(Decimal::ONE);
        let new_balance_base = (balance_acct * new_rate).round_dp(9);
        let old_base = row
            .try_get::<Option<Decimal>, _>("balance_in_base_currency")?
            .filter(|value| !value.is_zero())
            .unwrap_or_else(|| (balance_acct * current_rate).round_dp(9));
        let gain_loss = (new_balance_base - old_base).round_dp(9);
        sqlx::query(
            "UPDATE doc_exchange_rate_revaluation_account \
             SET new_balance_in_account_currency = $2, new_balance_in_base_currency = $3, \
                 gain_loss = $4, zero_balance = $5, modified = NOW() \
             WHERE name = $1",
        )
        .bind(&row_name)
        .bind(balance_acct)
        .bind(new_balance_base)
        .bind(gain_loss)
        .bind(balance_acct.is_zero())
        .execute(&mut *conn)
        .await?;
        total_gain_loss += gain_loss;
        if gain_loss.is_zero() {
            continue;
        }
        let gl_account = gain_loss_account.clone().ok_or_else(|| {
            validation(format!(
                "akun selisih kurs belum dikonfigurasi untuk company '{}'",
                ctx.company
            ))
        })?;
        let party_type = nonempty(row.try_get("party_type")?);
        let party = nonempty(row.try_get("party")?);
        let magnitude = gain_loss.abs();
        let make_line = |account: String, debit: Decimal, credit: Decimal| JournalEntryLine {
            detail_no: Some(row_name.clone()),
            account,
            debit_in_account_currency: debit,
            credit_in_account_currency: credit,
            exchange_rate: Decimal::ONE,
            party_type: party_type.clone(),
            party: party.clone(),
            against_voucher_type: None,
            against_voucher_no: None,
            cost_center: None,
            project: None,
            is_advance: false,
            remarks: Some(format!("Revaluasi kurs {name}")),
        };
        if gain_loss > Decimal::ZERO {
            lines.push(make_line(account, magnitude, Decimal::ZERO));
            lines.push(make_line(gl_account, Decimal::ZERO, magnitude));
        } else {
            lines.push(make_line(gl_account, magnitude, Decimal::ZERO));
            lines.push(make_line(account, Decimal::ZERO, magnitude));
        }
    }
    let gl_entries = if lines.is_empty() {
        0
    } else {
        let voucher = JournalEntryVoucher {
            voucher_no: name.to_owned(),
            voucher_subtype: Some("Exchange Rate Revaluation".to_owned()),
            posting_date,
            transaction_date: None,
            due_date: None,
            lines,
            finance_book: None,
            is_opening: false,
            remarks: Some(format!("Revaluasi kurs {name}")),
        };
        let plan = LedgerEngine
            .plan_submit(&LedgerVoucherInput::JournalEntry(voucher), &ctx.ledger)
            .map_err(ledger_error)?;
        persist_plan(conn, &format!("LGR-{name}"), &plan).await?
    };
    sqlx::query(
        "UPDATE doc_exchange_rate_revaluation \
         SET total_gain_loss = $2, gain_loss_unbooked = 0, gain_loss_booked = $2, \
             modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .bind(total_gain_loss)
    .execute(&mut *conn)
    .await?;
    Ok(gl_entries)
}

async fn submit_process_payment_reconciliation(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<usize, ServerError> {
    let header = sqlx::query(
        "SELECT party_type, party, receivable_payable_account, cost_center, \
                from_invoice_date, to_invoice_date \
         FROM doc_process_payment_reconciliation WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let party_type = nonempty(header.try_get("party_type")?);
    let party = nonempty(header.try_get("party")?);
    let account = nonempty(header.try_get("receivable_payable_account")?);
    let cost_center = nonempty(header.try_get("cost_center")?);
    let Some((party_type, party, account)) = party_type
        .filter(|value| !value.is_empty())
        .zip(party.filter(|value| !value.is_empty()))
        .zip(account.filter(|value| !value.is_empty()))
        .map(|((pt, party), account)| (pt, party, account))
    else {
        sqlx::query(
            "UPDATE doc_process_payment_reconciliation SET status = 'Completed', \
                    modified = NOW() WHERE name = $1",
        )
        .bind(name)
        .execute(&mut *conn)
        .await?;
        return Ok(0);
    };
    let account_known = ctx.ledger.accounts.contains_key(&account);
    if !account_known {
        sqlx::query(
            "UPDATE doc_process_payment_reconciliation SET status = 'Completed', \
                    modified = NOW() WHERE name = $1",
        )
        .bind(name)
        .execute(&mut *conn)
        .await?;
        return Ok(0);
    }
    let rows = sqlx::query(
        "SELECT name, voucher_type, voucher_no, due_date, amount, \
                amount_in_account_currency \
         FROM doc_payment_ledger_entry \
         WHERE company = $1 AND account = $2 AND party_type = $3 AND party = $4 \
           AND delinked = FALSE \
           AND ($5::date IS NULL OR posting_date >= $5) \
         ORDER BY posting_date, name",
    )
    .bind(company)
    .bind(&account)
    .bind(&party_type)
    .bind(&party)
    .bind(header.try_get::<Option<NaiveDate>, _>("from_invoice_date")?)
    .fetch_all(&mut *conn)
    .await?;

    struct InvoiceRow {
        voucher_type: String,
        voucher_no: String,
        amount_base: Decimal,
        amount_acct: Decimal,
        acct_remaining: Decimal,
        due_date: Option<NaiveDate>,
    }
    let mut invoices: Vec<InvoiceRow> = Vec::new();
    let mut payments: Vec<(String, String, Decimal, Decimal, Decimal, Decimal)> = Vec::new();
    for row in rows {
        let voucher_type: String = row
            .try_get::<Option<String>, _>("voucher_type")?
            .unwrap_or_default();
        let voucher_no: String = row
            .try_get::<Option<String>, _>("voucher_no")?
            .unwrap_or_default();
        if voucher_type == "Process Payment Reconciliation" || voucher_type == "Unreconcile Payment"
        {
            continue;
        }
        let amount: Decimal = row.try_get("amount")?;
        let amount_acct: Decimal = row.try_get("amount_in_account_currency")?;
        if amount > Decimal::ZERO && amount_acct > Decimal::ZERO {
            invoices.push(InvoiceRow {
                voucher_type,
                voucher_no,
                amount_base: amount,
                amount_acct,
                acct_remaining: amount_acct,
                due_date: row.try_get("due_date")?,
            });
        } else if amount < Decimal::ZERO && amount_acct < Decimal::ZERO {
            payments.push((
                voucher_type,
                voucher_no,
                -amount,
                -amount_acct,
                -amount,
                -amount_acct,
            ));
        }
    }

    let mut allocations = Vec::new();
    for (
        pay_type,
        pay_no,
        pay_base_total,
        pay_acct_total,
        mut pay_base_remaining,
        mut pay_acct_remaining,
    ) in payments
    {
        for invoice in &mut invoices {
            if pay_acct_remaining <= Decimal::ZERO || invoice.acct_remaining <= Decimal::ZERO {
                continue;
            }
            let allocated_acct = pay_acct_remaining.min(invoice.acct_remaining);
            if allocated_acct <= Decimal::ZERO {
                continue;
            }
            let pay_fraction = if pay_acct_total.is_zero() {
                Decimal::ZERO
            } else {
                allocated_acct / pay_acct_total
            };
            let invoice_fraction = if invoice.amount_acct.is_zero() {
                Decimal::ZERO
            } else {
                allocated_acct / invoice.amount_acct
            };
            let payment_base = (pay_base_total * pay_fraction).round_dp(9);
            let invoice_base = (invoice.amount_base * invoice_fraction).round_dp(9);
            if payment_base <= Decimal::ZERO || invoice_base <= Decimal::ZERO {
                continue;
            }
            allocations.push(PaymentReconciliationAllocation {
                payment_voucher_type: pay_type.clone(),
                payment_voucher_no: pay_no.clone(),
                invoice_voucher_type: invoice.voucher_type.clone(),
                invoice_voucher_no: invoice.voucher_no.clone(),
                allocated_amount_in_account_currency: allocated_acct,
                payment_amount_base: payment_base,
                invoice_amount_base: invoice_base,
                due_date: invoice.due_date,
                cost_center: cost_center.clone(),
            });
            pay_acct_remaining -= allocated_acct;
            pay_base_remaining -= payment_base;
            invoice.acct_remaining -= allocated_acct;
            if pay_acct_remaining <= Decimal::ZERO || pay_base_remaining <= Decimal::ZERO {
                break;
            }
        }
    }
    if allocations.is_empty() {
        sqlx::query(
            "UPDATE doc_process_payment_reconciliation SET status = 'Completed', \
                    modified = NOW() WHERE name = $1",
        )
        .bind(name)
        .execute(&mut *conn)
        .await?;
        return Ok(0);
    }
    let exchange_gain_loss_account: Option<String> =
        sqlx::query_scalar("SELECT exchange_gain_loss_account FROM doc_company WHERE name = $1")
            .bind(company)
            .fetch_optional(&mut *conn)
            .await?
            .flatten()
            .and_then(|value: String| nonempty(Some(value)));
    let voucher = PaymentReconciliationVoucher {
        voucher_no: name.to_owned(),
        posting_date,
        party_account: account,
        party_type,
        party,
        allocations,
        exchange_gain_loss_account,
        cost_center,
        finance_book: None,
        remarks: Some(format!("Rekonsiliasi pembayaran {name}")),
    };
    let plan = LedgerEngine
        .plan_submit(
            &LedgerVoucherInput::PaymentReconciliation(voucher),
            &ctx.ledger,
        )
        .map_err(ledger_error)?;
    let gl_entries = persist_plan(conn, &format!("LGR-{name}"), &plan).await?;
    sqlx::query(
        "UPDATE doc_process_payment_reconciliation SET status = 'Completed', \
                error_log = NULL, modified = NOW() WHERE name = $1",
    )
    .bind(name)
    .execute(&mut *conn)
    .await?;
    Ok(gl_entries)
}

async fn submit_unreconcile_payment(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<usize, ServerError> {
    let header = sqlx::query(
        "SELECT voucher_type, voucher_no FROM doc_unreconcile_payment WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let payment_voucher_type = nonempty(header.try_get("voucher_type")?).unwrap_or_default();
    let payment_voucher_no = nonempty(header.try_get("voucher_no")?).unwrap_or_default();
    let rows = sqlx::query(
        "SELECT account, party_type, party, reference_doctype, reference_name, \
                allocated_amount, account_currency \
         FROM doc_unreconcile_payment_entries \
         WHERE parent = $1 ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Ok(0);
    }
    let mut account: Option<String> = None;
    let mut party_type: Option<String> = None;
    let mut party: Option<String> = None;
    let mut lines = Vec::new();
    for row in rows {
        let row_account = nonempty(row.try_get("account")?).unwrap_or_default();
        let row_party_type = nonempty(row.try_get("party_type")?).unwrap_or_default();
        let row_party = nonempty(row.try_get("party")?).unwrap_or_default();
        let invoice_voucher_type = nonempty(row.try_get("reference_doctype")?)
            .ok_or_else(|| validation("baris unreconcile wajib memiliki reference_doctype"))?;
        let invoice_voucher_no = nonempty(row.try_get("reference_name")?)
            .ok_or_else(|| validation("baris unreconcile wajib memiliki reference_name"))?;
        let allocated: Decimal = row
            .try_get::<Option<Decimal>, _>("allocated_amount")?
            .unwrap_or(Decimal::ZERO);
        if allocated <= Decimal::ZERO {
            continue;
        }
        if account.is_none() {
            account = Some(row_account);
            party_type = Some(row_party_type);
            party = Some(row_party);
        }
        let payment_ple = sqlx::query(
            "SELECT amount, amount_in_account_currency FROM doc_payment_ledger_entry \
             WHERE company = $1 AND voucher_no = $2 AND delinked = FALSE ORDER BY name LIMIT 1",
        )
        .bind(company)
        .bind(&payment_voucher_no)
        .fetch_optional(&mut *conn)
        .await?;
        let invoice_ple = sqlx::query(
            "SELECT amount, amount_in_account_currency, due_date \
             FROM doc_payment_ledger_entry \
             WHERE company = $1 AND voucher_type = $2 AND voucher_no = $3 AND delinked = FALSE \
             ORDER BY name LIMIT 1",
        )
        .bind(company)
        .bind(&invoice_voucher_type)
        .bind(&invoice_voucher_no)
        .fetch_optional(&mut *conn)
        .await?;
        let payment_amount_base = if let Some(ple) = &payment_ple {
            let ple_acct: Decimal = ple.try_get("amount_in_account_currency")?;
            let ple_base: Decimal = ple.try_get("amount")?;
            if !ple_acct.is_zero() {
                (ple_base.abs() * allocated / ple_acct.abs()).round_dp(9)
            } else {
                allocated
            }
        } else {
            allocated
        };
        let (invoice_amount_base, due_date) = if let Some(ple) = &invoice_ple {
            let ple_acct: Decimal = ple.try_get("amount_in_account_currency")?;
            let ple_base: Decimal = ple.try_get("amount")?;
            let base = if !ple_acct.is_zero() {
                (ple_base.abs() * allocated / ple_acct.abs()).round_dp(9)
            } else {
                allocated
            };
            (base, ple.try_get("due_date")?)
        } else {
            (allocated, None)
        };
        if payment_amount_base <= Decimal::ZERO || invoice_amount_base <= Decimal::ZERO {
            continue;
        }
        lines.push(UnreconcileAllocationLine {
            payment_voucher_type: payment_voucher_type.clone(),
            payment_voucher_no: payment_voucher_no.clone(),
            invoice_voucher_type,
            invoice_voucher_no,
            amount_in_account_currency: allocated,
            payment_amount_base,
            invoice_amount_base,
            due_date,
            cost_center: None,
        });
    }
    if lines.is_empty() {
        return Ok(0);
    }
    let party_account =
        account.ok_or_else(|| validation("baris unreconcile wajib memiliki akun"))?;
    let party_type = party_type.ok_or_else(|| validation("party_type wajib diisi"))?;
    let party = party.ok_or_else(|| validation("party wajib diisi"))?;
    let exchange_gain_loss_account: Option<String> =
        sqlx::query_scalar("SELECT exchange_gain_loss_account FROM doc_company WHERE name = $1")
            .bind(company)
            .fetch_optional(&mut *conn)
            .await?
            .flatten()
            .and_then(|value: String| nonempty(Some(value)));
    let voucher = UnreconcilePaymentVoucher {
        voucher_no: name.to_owned(),
        posting_date,
        party_account,
        party_type,
        party,
        lines,
        exchange_gain_loss_account,
        cost_center: None,
        finance_book: None,
        remarks: Some(format!("Pelepasan alokasi pembayaran {name}")),
    };
    let plan = LedgerEngine
        .plan_submit(
            &LedgerVoucherInput::UnreconcilePayment(voucher),
            &ctx.ledger,
        )
        .map_err(ledger_error)?;
    persist_plan(conn, &format!("LGR-{name}"), &plan).await
}

async fn submit_repost_accounting_ledger(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<usize, ServerError> {
    let rows = sqlx::query(
        "SELECT name, voucher_type, voucher_no FROM doc_repost_accounting_ledger_items \
         WHERE parent = $1 ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    for row in rows {
        let row_name: String = row.try_get("name")?;
        let voucher_type = nonempty(row.try_get("voucher_type")?).unwrap_or_default();
        let voucher_no = nonempty(row.try_get("voucher_no")?).unwrap_or_default();
        let status = if voucher_type.is_empty() || voucher_no.is_empty() {
            "Skipped"
        } else {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM doc_gl_entry \
                 WHERE company = $1 AND voucher_type = $2 AND voucher_no = $3)",
            )
            .bind(company)
            .bind(&voucher_type)
            .bind(&voucher_no)
            .fetch_one(&mut *conn)
            .await?;
            if exists { "Reposted" } else { "Skipped" }
        };
        sqlx::query(
            "UPDATE doc_repost_accounting_ledger_items SET status = $2, modified = NOW() \
             WHERE name = $1",
        )
        .bind(&row_name)
        .bind(status)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(
        "UPDATE doc_repost_accounting_ledger SET status = 'Completed', error_log = NULL, \
                modified = NOW() WHERE name = $1",
    )
    .bind(name)
    .execute(&mut *conn)
    .await?;
    Ok(0)
}

async fn submit_repost_payment_ledger(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<usize, ServerError> {
    let rows = sqlx::query(
        "SELECT voucher_type, voucher_no FROM doc_repost_payment_ledger_items \
         WHERE parent = $1 ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let mut missing = 0usize;
    for row in rows {
        let voucher_type = nonempty(row.try_get("voucher_type")?).unwrap_or_default();
        let voucher_no = nonempty(row.try_get("voucher_no")?).unwrap_or_default();
        if voucher_type.is_empty() || voucher_no.is_empty() {
            continue;
        }
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM doc_payment_ledger_entry \
             WHERE company = $1 AND voucher_type = $2 AND voucher_no = $3)",
        )
        .bind(company)
        .bind(&voucher_type)
        .bind(&voucher_no)
        .fetch_one(&mut *conn)
        .await?;
        if !exists {
            missing += 1;
        }
    }
    let status = if missing > 0 { "Failed" } else { "Completed" };
    let error = if missing > 0 {
        Some(format!("{missing} voucher Payment Ledger tidak ditemukan"))
    } else {
        None
    };
    sqlx::query(
        "UPDATE doc_repost_payment_ledger SET repost_status = $2, repost_error_log = $3, \
                modified = NOW() WHERE name = $1",
    )
    .bind(name)
    .bind(status)
    .bind(error)
    .execute(&mut *conn)
    .await?;
    Ok(0)
}

async fn submit_repost_item_valuation(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<usize, ServerError> {
    let row = sqlx::query(
        "SELECT based_on, voucher_type, voucher_no, item_code, warehouse, posting_date \
         FROM doc_repost_item_valuation WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let based_on =
        nonempty(row.try_get("based_on")?).unwrap_or_else(|| "Item and Warehouse".to_owned());
    let item_code = nonempty(row.try_get("item_code")?).unwrap_or_default();
    let warehouse = nonempty(row.try_get("warehouse")?).unwrap_or_default();
    let voucher_type = nonempty(row.try_get("voucher_type")?).unwrap_or_default();
    let voucher_no = nonempty(row.try_get("voucher_no")?).unwrap_or_default();
    let valid_target = if based_on == "Transaction" {
        !voucher_type.is_empty() && !voucher_no.is_empty()
    } else {
        !item_code.is_empty() && !warehouse.is_empty()
    };
    if valid_target {
        let count: i64 = if based_on == "Transaction" {
            sqlx::query_scalar(
                "SELECT COUNT(*) FROM doc_stock_ledger_entry \
                 WHERE company = $1 AND voucher_type = $2 AND voucher_no = $3 \
                   AND is_cancelled = FALSE",
            )
            .bind(company)
            .bind(&voucher_type)
            .bind(&voucher_no)
            .fetch_one(&mut *conn)
            .await?
        } else {
            sqlx::query_scalar(
                "SELECT COUNT(*) FROM doc_stock_ledger_entry \
                 WHERE company = $1 AND item_code = $2 AND warehouse = $3 \
                   AND is_cancelled = FALSE",
            )
            .bind(company)
            .bind(&item_code)
            .bind(&warehouse)
            .fetch_one(&mut *conn)
            .await?
        };
        if count == 0 {
            sqlx::query(
                "UPDATE doc_repost_item_valuation SET status = 'Skipped', \
                        error_log = 'Tidak ada Stock Ledger Entry untuk direpost', \
                        modified = NOW() WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
            return Ok(0);
        }
        sqlx::query(
            "UPDATE doc_repost_item_valuation SET status = 'Queued', error_log = NULL, \
                    modified = NOW() WHERE name = $1",
        )
        .bind(name)
        .execute(&mut *conn)
        .await?;
    } else {
        sqlx::query(
            "UPDATE doc_repost_item_valuation SET status = 'Skipped', \
                    error_log = 'Target repost belum lengkap', modified = NOW() WHERE name = $1",
        )
        .bind(name)
        .execute(&mut *conn)
        .await?;
    }
    Ok(0)
}

async fn submit_stock_reservation(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<usize, ServerError> {
    let row = sqlx::query(
        "SELECT item_code, warehouse, voucher_qty, reserved_qty, available_qty \
         FROM doc_stock_reservation_entry WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let item_code = nonempty(row.try_get("item_code")?).unwrap_or_default();
    let warehouse = nonempty(row.try_get("warehouse")?).unwrap_or_default();
    let voucher_qty: Decimal = row
        .try_get::<Option<Decimal>, _>("voucher_qty")?
        .unwrap_or(Decimal::ZERO);
    let reserved_qty: Decimal = row
        .try_get::<Option<Decimal>, _>("reserved_qty")?
        .unwrap_or(Decimal::ZERO);
    let requested = if reserved_qty > Decimal::ZERO {
        reserved_qty
    } else {
        voucher_qty
    };
    let mut available = Decimal::ZERO;
    if !item_code.is_empty() && !warehouse.is_empty() {
        let bin_qty: Option<Decimal> = sqlx::query_scalar(
            "SELECT actual_qty FROM doc_bin \
             WHERE company = $1 AND item_code = $2 AND warehouse = $3",
        )
        .bind(company)
        .bind(&item_code)
        .bind(&warehouse)
        .fetch_optional(&mut *conn)
        .await?;
        available = bin_qty.unwrap_or(Decimal::ZERO).max(Decimal::ZERO);
    }
    let reserved = requested.max(Decimal::ZERO).min(available);
    let status = if requested <= Decimal::ZERO {
        "Closed"
    } else if reserved >= requested {
        "Reserved"
    } else if reserved > Decimal::ZERO {
        "Partially Reserved"
    } else {
        "Draft"
    };
    sqlx::query(
        "UPDATE doc_stock_reservation_entry \
         SET available_qty = $2, reserved_qty = $3, status = $4, modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .bind(available)
    .bind(reserved)
    .bind(status)
    .execute(&mut *conn)
    .await?;
    Ok(0)
}
