//! Generic lifecycle submit/cancel for ledger posting vouchers.
//!
//! Wires `journal_entry`, `payment_entry`, `sales_invoice`, `purchase_invoice`, and
//! `period_closing_voucher` into the generic `/api/v1/docs/{slug}/{name}/submit|cancel`
//! lifecycle. Every posting runs inside the caller's `AuthorizedTx` and persists
//! `doc_gl_entry` + `doc_payment_ledger_entry` atomically. Invoices with `update_stock = true`
//! coordinate physical movements through [`StockEngine`] before the ledger plan is persisted.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{NaiveDate, NaiveTime};
use countimo_ledger::{
    AccountReportType, ExistingGlEntry, ExistingPaymentLedgerEntry, InvoiceTaxChargeLine,
    JournalEntryLine, JournalEntryVoucher, LedgerEngine, LedgerPostingPlan, LedgerVoucherInput,
    PartyLedgerAccountType, PaymentAllocationLine, PaymentDeductionLine, PaymentEntryVoucher,
    PaymentType, PeriodAccountBalance, PeriodClosingVoucherInput, PlannedGlEntry,
    PlannedPaymentLedgerEntry, PosPaymentModeLine, PurchaseInvoiceLine, PurchaseInvoiceVoucher,
    SalesInvoiceLine, SalesInvoiceVoucher, TaxAddDeduct, TaxChargeType, compute_invoice_schedule,
};
use countimo_stock::{
    DeliveryNoteVoucher, PurchaseReceiptVoucher, StockBin, StockContext, StockEngine,
    StockMovementLine, StockVoucherInput, empty_state,
};
use countimo_types::{AuthPrincipal, CountimoError, Money};
use rust_decimal::Decimal;
use sqlx::{PgConnection, Row};

use crate::ServerError;
use crate::lifecycle::{
    CancelOutcome, SubmitOutcome, acquire_locks, apply_bins, apply_single_bin, enqueue_repost,
    ensure_company_allowed, ensure_serials_available, insert_sle, is_backdated, load_bins,
};
use crate::repost_worker::{
    insert_gl_entry, insert_payment_ledger_entry, load_events, load_stock_context,
};

/// Whether the generic lifecycle should dispatch `slug` to this module.
pub(crate) fn is_ledger_voucher_slug(slug: &str) -> bool {
    matches!(
        slug,
        "journal_entry"
            | "payment_entry"
            | "sales_invoice"
            | "purchase_invoice"
            | "period_closing_voucher"
    )
}

fn ledger_error(err: countimo_ledger::LedgerError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn stock_error(err: countimo_stock::StockError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn parent_table_for_slug(slug: &str) -> &'static str {
    match slug {
        "journal_entry" => "doc_journal_entry",
        "payment_entry" => "doc_payment_entry",
        "sales_invoice" => "doc_sales_invoice",
        "purchase_invoice" => "doc_purchase_invoice",
        "period_closing_voucher" => "doc_period_closing_voucher",
        other => panic!("slug ledger tidak dikenal: {other}"),
    }
}

fn voucher_type_for_slug(slug: &str) -> &'static str {
    match slug {
        "journal_entry" => "Journal Entry",
        "payment_entry" => "Payment Entry",
        "sales_invoice" => "Sales Invoice",
        "purchase_invoice" => "Purchase Invoice",
        "period_closing_voucher" => "Period Closing Voucher",
        other => panic!("slug ledger tidak dikenal: {other}"),
    }
}

fn date_expr_for_slug(slug: &str) -> &'static str {
    match slug {
        "period_closing_voucher" => "COALESCE(transaction_date, period_end_date)",
        _ => "posting_date",
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct PostingCounts {
    pub gl_entries: usize,
    pub stock_ledger_entries: usize,
    pub repost_queued: usize,
}

impl PostingCounts {
    fn add(&mut self, other: Self) {
        self.gl_entries += other.gl_entries;
        self.stock_ledger_entries += other.stock_ledger_entries;
        self.repost_queued += other.repost_queued;
    }
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn is_yes(value: Option<String>) -> bool {
    value
        .as_deref()
        .map(|text| text.trim().eq_ignore_ascii_case("Yes"))
        .unwrap_or(false)
}

fn positive_or_one(value: Decimal) -> Decimal {
    if value <= Decimal::ZERO {
        Decimal::ONE
    } else {
        value
    }
}

/// Loads the posting context used by both ledger and manufacturing postings:
/// stock/account metadata plus frozen-period, round-off, and fiscal-year company settings.
pub(crate) async fn load_ledger_context(
    conn: &mut PgConnection,
    company: &str,
    posting_date: NaiveDate,
    principal: &AuthPrincipal,
) -> Result<StockContext, ServerError> {
    let mut ctx = load_stock_context(&mut *conn, company).await?;
    ctx.posting_time = NaiveTime::from_hms_opt(0, 0, 0).unwrap_or_default();

    let row = sqlx::query(
        "SELECT accounts_frozen_till_date, role_allowed_for_frozen_entries, \
                round_off_account, round_off_cost_center \
         FROM doc_company WHERE name = $1",
    )
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("company '{company}'")))?;

    ctx.ledger.accounts_frozen_till_date = row.try_get("accounts_frozen_till_date")?;
    let frozen_role: Option<String> = row.try_get("role_allowed_for_frozen_entries")?;
    ctx.ledger.frozen_accounts_modifier_allowed = frozen_role
        .map(|role| {
            let role = role.trim();
            !role.is_empty() && principal.roles.iter().any(|owned| owned == role)
        })
        .unwrap_or(false);
    ctx.ledger.round_off_account = nonempty(row.try_get("round_off_account")?);
    ctx.ledger.round_off_cost_center = nonempty(row.try_get("round_off_cost_center")?);

    let fiscal_year: Option<String> = sqlx::query_scalar(
        "SELECT fy.name FROM doc_fiscal_year fy \
         JOIN doc_fiscal_year_company fyc ON fyc.parent = fy.name \
         WHERE fyc.company = $1 AND COALESCE(fy.disabled, FALSE) = FALSE \
           AND fy.year_start_date <= $2 AND fy.year_end_date >= $2 \
         ORDER BY fy.year_start_date DESC LIMIT 1",
    )
    .bind(company)
    .bind(posting_date)
    .fetch_optional(&mut *conn)
    .await?;
    ctx.ledger.fiscal_year = fiscal_year;
    Ok(ctx)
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
    let company = company.ok_or_else(|| {
        ServerError::Validation(format!("dokumen '{name}' tidak memiliki company"))
    })?;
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

pub(crate) async fn persist_plan(
    conn: &mut PgConnection,
    prefix: &str,
    plan: &LedgerPostingPlan,
) -> Result<usize, ServerError> {
    for (index, entry) in plan.gl_entries.iter().enumerate() {
        insert_gl_entry(conn, prefix, index, entry).await?;
    }
    for (index, entry) in plan.payment_ledger_entries.iter().enumerate() {
        insert_payment_ledger_entry(conn, prefix, index, entry).await?;
    }
    Ok(plan.gl_entries.len())
}

/// Submits a stored ledger voucher inside the caller's transaction.
pub(crate) async fn submit_ledger_voucher_in_tx(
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
    let voucher_type = voucher_type_for_slug(slug);
    let posting_date = doc_date.ok_or_else(|| {
        ServerError::Validation(format!(
            "tanggal posting {voucher_type} '{name}' wajib diisi"
        ))
    })?;
    if matches!(slug, "sales_invoice" | "purchase_invoice") {
        let child_table = if slug == "sales_invoice" {
            "doc_sales_invoice_item"
        } else {
            "doc_purchase_invoice_item"
        };
        let item_count: i64 = sqlx::query_scalar(&format!(
            "SELECT COUNT(*) FROM \"{child_table}\" WHERE parent = $1 AND parentfield = 'items'"
        ))
        .bind(name)
        .fetch_one(&mut *conn)
        .await?;
        if item_count == 0 {
            return Err(ServerError::Validation(format!(
                "{voucher_type} harus memiliki minimal satu item"
            )));
        }
    }
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;
    let counts = match slug {
        "journal_entry" => submit_journal_entry(&mut *conn, name, &ctx).await?,
        "payment_entry" => submit_payment_entry(&mut *conn, name, &ctx).await?,
        "sales_invoice" => submit_sales_invoice(&mut *conn, name, &ctx).await?,
        "purchase_invoice" => submit_purchase_invoice(&mut *conn, name, &ctx).await?,
        "period_closing_voucher" => submit_period_closing_voucher(&mut *conn, name, &ctx).await?,
        _ => unreachable!("slug ledger sudah disaring"),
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
        voucher_type: voucher_type.to_owned(),
        voucher_no: name.to_owned(),
        stock_ledger_entries: counts.stock_ledger_entries,
        gl_entries: counts.gl_entries,
        repost_queued: counts.repost_queued,
    })
}

/// Cancels a stored ledger voucher inside the caller's transaction with dual-mark reversal.
pub(crate) async fn cancel_ledger_voucher_in_tx(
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
    let voucher_type = voucher_type_for_slug(slug);
    let posting_date = doc_date.unwrap_or_else(|| chrono::Utc::now().date_naive());
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;

    let is_invoice = matches!(slug, "sales_invoice" | "purchase_invoice");
    let sle_vouchers: Vec<String> = if is_invoice {
        vec![name.to_owned()]
    } else {
        Vec::new()
    };
    let mut gl_vouchers = vec![name.to_owned()];
    if is_invoice {
        gl_vouchers.push(format!("STK-{name}"));
    }
    let ple_vouchers = vec![name.to_owned()];

    let artifacts = cancel_posting_artifacts(
        &mut *conn,
        &company,
        &ctx,
        &sle_vouchers,
        &gl_vouchers,
        &ple_vouchers,
        &format!("CANCEL-LGR-{name}"),
        false,
    )
    .await?;

    set_docstatus(
        &mut *conn,
        parent_table_for_slug(slug),
        name,
        2,
        &principal.user_id,
    )
    .await?;
    Ok(CancelOutcome {
        voucher_type: voucher_type.to_owned(),
        voucher_no: name.to_owned(),
        cancelled_sle: artifacts.cancelled_sle,
        reversed_gl: artifacts.reversed_gl,
    })
}

pub(crate) struct CancelArtifacts {
    pub cancelled_sle: usize,
    pub reversed_gl: usize,
}

/// Shared dual-mark cancellation for SLEs, GL rows, and Payment Ledger rows.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn cancel_posting_artifacts(
    conn: &mut PgConnection,
    company: &str,
    ctx: &StockContext,
    sle_vouchers: &[String],
    gl_vouchers: &[String],
    ple_vouchers: &[String],
    reverse_prefix: &str,
    allow_empty_gl: bool,
) -> Result<CancelArtifacts, ServerError> {
    let (cancelled_sle, keys) = cancel_sles(conn, company, sle_vouchers).await?;
    let existing_gl = load_existing_gl_for_vouchers(conn, company, gl_vouchers).await?;
    let existing_ple = load_existing_ple_for_vouchers(conn, company, ple_vouchers).await?;

    let mut reversed_gl = 0usize;
    if existing_gl.is_empty() && existing_ple.is_empty() {
        if !allow_empty_gl {
            return Err(ServerError::Validation(
                "tidak ada baris GL maupun Payment Ledger untuk dibatalkan".to_owned(),
            ));
        }
    } else {
        let plan = LedgerEngine
            .plan_cancel(&existing_gl, &existing_ple, &ctx.ledger)
            .map_err(ledger_error)?;
        if !plan.mark_cancelled_gl_ids.is_empty() {
            sqlx::query(
                "UPDATE doc_gl_entry SET is_cancelled = TRUE, modified = NOW() \
                 WHERE name = ANY($1)",
            )
            .bind(&plan.mark_cancelled_gl_ids)
            .execute(&mut *conn)
            .await?;
        }
        for (index, entry) in plan.reverse_gl_entries.iter().enumerate() {
            insert_gl_entry(&mut *conn, reverse_prefix, index, entry).await?;
        }
        if !plan.mark_delinked_ple_ids.is_empty() {
            sqlx::query(
                "UPDATE doc_payment_ledger_entry SET delinked = TRUE, modified = NOW() \
                 WHERE name = ANY($1)",
            )
            .bind(&plan.mark_delinked_ple_ids)
            .execute(&mut *conn)
            .await?;
        }
        for (index, entry) in plan.reverse_ple_entries.iter().enumerate() {
            insert_payment_ledger_entry(&mut *conn, reverse_prefix, index, entry).await?;
        }
        reversed_gl = plan.reverse_gl_entries.len();
    }

    recompute_bins(conn, company, &keys, ctx).await?;
    Ok(CancelArtifacts {
        cancelled_sle,
        reversed_gl,
    })
}

async fn cancel_sles(
    conn: &mut PgConnection,
    company: &str,
    voucher_nos: &[String],
) -> Result<(usize, BTreeSet<(String, String)>), ServerError> {
    if voucher_nos.is_empty() {
        return Ok((0, BTreeSet::new()));
    }
    let rows = sqlx::query(
        "SELECT name, item_code, warehouse FROM doc_stock_ledger_entry \
         WHERE company = $1 AND voucher_no = ANY($2) AND is_cancelled = FALSE \
         ORDER BY name",
    )
    .bind(company)
    .bind(voucher_nos)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Ok((0, BTreeSet::new()));
    }
    let mut names = Vec::with_capacity(rows.len());
    let mut keys: BTreeSet<(String, String)> = BTreeSet::new();
    for row in rows {
        names.push(row.try_get::<String, _>("name")?);
        keys.insert((row.try_get("item_code")?, row.try_get("warehouse")?));
    }
    for (item, warehouse) in &keys {
        let lock = format!("{company}|{item}|{warehouse}");
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
            .bind(lock)
            .execute(&mut *conn)
            .await?;
        sqlx::query(
            "SELECT 1 FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3 \
             FOR UPDATE",
        )
        .bind(company)
        .bind(item)
        .bind(warehouse)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(
        "UPDATE doc_stock_ledger_entry SET is_cancelled = TRUE, modified = NOW() \
         WHERE name = ANY($1)",
    )
    .bind(&names)
    .execute(&mut *conn)
    .await?;
    Ok((names.len(), keys))
}

pub(crate) async fn recompute_bins(
    conn: &mut PgConnection,
    company: &str,
    keys: &BTreeSet<(String, String)>,
    ctx: &StockContext,
) -> Result<(), ServerError> {
    for (item, warehouse) in keys {
        let events = load_events(conn, company, item, warehouse).await?;
        let replay = StockEngine
            .recompute_valuation_chain(&events, &empty_state(), ctx)
            .map_err(stock_error)?;
        let bin = replay
            .final_state
            .get(&(item.clone(), warehouse.clone()))
            .cloned()
            .unwrap_or_else(|| StockBin::new(item, warehouse));
        apply_single_bin(conn, company, item, warehouse, &bin).await?;
    }
    Ok(())
}

pub(crate) async fn load_existing_gl_for_vouchers(
    conn: &mut PgConnection,
    company: &str,
    voucher_nos: &[String],
) -> Result<Vec<ExistingGlEntry>, ServerError> {
    if voucher_nos.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query(
        "SELECT name, posting_date, transaction_date, fiscal_year, due_date, company, account, \
                account_currency, against, party_type, party, voucher_type, voucher_no, \
                voucher_subtype, voucher_detail_no, against_voucher_type, against_voucher, \
                transaction_currency, transaction_exchange_rate, \
                reporting_currency_exchange_rate, debit, credit, \
                debit_in_account_currency, credit_in_account_currency, \
                debit_in_transaction_currency, credit_in_transaction_currency, \
                debit_in_reporting_currency, credit_in_reporting_currency, cost_center, project, \
                finance_book, is_opening, is_advance, is_cancelled, remarks \
         FROM doc_gl_entry \
         WHERE company = $1 AND voucher_no = ANY($2) AND is_cancelled = FALSE \
         ORDER BY name",
    )
    .bind(company)
    .bind(voucher_nos)
    .fetch_all(&mut *conn)
    .await?;
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(posting_date) = row.try_get::<Option<NaiveDate>, _>("posting_date")? else {
            continue;
        };
        let id: String = row.try_get("name")?;
        entries.push(ExistingGlEntry {
            id,
            entry: PlannedGlEntry {
                posting_date,
                transaction_date: row.try_get("transaction_date")?,
                fiscal_year: row.try_get("fiscal_year")?,
                due_date: row.try_get("due_date")?,
                company: row.try_get("company")?,
                account: row.try_get("account")?,
                account_currency: row
                    .try_get::<Option<String>, _>("account_currency")?
                    .unwrap_or_else(|| "IDR".to_owned()),
                against: row.try_get("against")?,
                party_type: row.try_get("party_type")?,
                party: row.try_get("party")?,
                voucher_type: row
                    .try_get::<Option<String>, _>("voucher_type")?
                    .unwrap_or_default(),
                voucher_no: row
                    .try_get::<Option<String>, _>("voucher_no")?
                    .unwrap_or_default(),
                voucher_subtype: row.try_get("voucher_subtype")?,
                voucher_detail_no: row.try_get("voucher_detail_no")?,
                against_voucher_type: row.try_get("against_voucher_type")?,
                against_voucher: row.try_get("against_voucher")?,
                transaction_currency: row
                    .try_get::<Option<String>, _>("transaction_currency")?
                    .unwrap_or_else(|| "IDR".to_owned()),
                transaction_exchange_rate: row.try_get("transaction_exchange_rate")?,
                reporting_currency_exchange_rate: row
                    .try_get("reporting_currency_exchange_rate")?,
                debit: row.try_get("debit")?,
                credit: row.try_get("credit")?,
                debit_in_account_currency: row.try_get("debit_in_account_currency")?,
                credit_in_account_currency: row.try_get("credit_in_account_currency")?,
                debit_in_transaction_currency: row.try_get("debit_in_transaction_currency")?,
                credit_in_transaction_currency: row.try_get("credit_in_transaction_currency")?,
                debit_in_reporting_currency: row.try_get("debit_in_reporting_currency")?,
                credit_in_reporting_currency: row.try_get("credit_in_reporting_currency")?,
                cost_center: row.try_get("cost_center")?,
                project: row.try_get("project")?,
                finance_book: row.try_get("finance_book")?,
                is_opening: flag(row.try_get::<Option<String>, _>("is_opening")?),
                is_advance: flag(row.try_get::<Option<String>, _>("is_advance")?),
                is_cancelled: row.try_get("is_cancelled")?,
                remarks: row.try_get("remarks")?,
            },
        });
    }
    Ok(entries)
}

pub(crate) async fn load_existing_ple_for_vouchers(
    conn: &mut PgConnection,
    company: &str,
    voucher_nos: &[String],
) -> Result<Vec<ExistingPaymentLedgerEntry>, ServerError> {
    if voucher_nos.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query(
        "SELECT name, posting_date, company, account_type, account, party_type, party, due_date, \
                voucher_detail_no, cost_center, finance_book, voucher_type, voucher_no, \
                against_voucher_type, against_voucher_no, amount, account_currency, \
                amount_in_account_currency, delinked, remarks, project \
         FROM doc_payment_ledger_entry \
         WHERE company = $1 AND voucher_no = ANY($2) AND delinked = FALSE \
         ORDER BY name",
    )
    .bind(company)
    .bind(voucher_nos)
    .fetch_all(&mut *conn)
    .await?;
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(posting_date) = row.try_get::<Option<NaiveDate>, _>("posting_date")? else {
            continue;
        };
        let account_type_raw: Option<String> = row.try_get("account_type")?;
        let account_type = match account_type_raw.as_deref().map(str::trim) {
            Some("Receivable") => PartyLedgerAccountType::Receivable,
            Some("Payable") => PartyLedgerAccountType::Payable,
            other => {
                return Err(ServerError::Validation(format!(
                    "tipe akun Payment Ledger '{}' tidak dikenal",
                    other.unwrap_or_default()
                )));
            }
        };
        entries.push(ExistingPaymentLedgerEntry {
            id: row.try_get("name")?,
            entry: PlannedPaymentLedgerEntry {
                posting_date,
                company: row
                    .try_get::<Option<String>, _>("company")?
                    .unwrap_or_default(),
                account_type,
                account: row
                    .try_get::<Option<String>, _>("account")?
                    .unwrap_or_default(),
                party_type: row
                    .try_get::<Option<String>, _>("party_type")?
                    .unwrap_or_default(),
                party: row
                    .try_get::<Option<String>, _>("party")?
                    .unwrap_or_default(),
                due_date: row.try_get("due_date")?,
                voucher_type: row
                    .try_get::<Option<String>, _>("voucher_type")?
                    .unwrap_or_default(),
                voucher_no: row
                    .try_get::<Option<String>, _>("voucher_no")?
                    .unwrap_or_default(),
                voucher_detail_no: row.try_get("voucher_detail_no")?,
                against_voucher_type: row
                    .try_get::<Option<String>, _>("against_voucher_type")?
                    .unwrap_or_default(),
                against_voucher_no: row
                    .try_get::<Option<String>, _>("against_voucher_no")?
                    .unwrap_or_default(),
                amount: row.try_get("amount")?,
                account_currency: row
                    .try_get::<Option<String>, _>("account_currency")?
                    .unwrap_or_else(|| "IDR".to_owned()),
                amount_in_account_currency: row.try_get("amount_in_account_currency")?,
                cost_center: row.try_get("cost_center")?,
                project: row.try_get("project")?,
                finance_book: row.try_get("finance_book")?,
                delinked: row.try_get("delinked")?,
                remarks: row.try_get("remarks")?,
            },
        });
    }
    Ok(entries)
}

fn flag(value: Option<String>) -> countimo_ledger::YesNoFlag {
    match value.as_deref().map(str::trim) {
        Some("Yes") => countimo_ledger::YesNoFlag::Yes,
        _ => countimo_ledger::YesNoFlag::No,
    }
}

async fn submit_journal_entry(
    conn: &mut PgConnection,
    name: &str,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT posting_date, due_date, is_opening, finance_book, user_remark, remark, voucher_type \
         FROM doc_journal_entry WHERE name = $1",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let posting_date: Option<NaiveDate> = header.try_get("posting_date")?;
    let posting_date = posting_date.ok_or_else(|| {
        ServerError::Validation("tanggal posting Journal Entry wajib diisi".to_owned())
    })?;

    let rows = sqlx::query(
        "SELECT name, account, debit_in_account_currency, credit_in_account_currency, \
                exchange_rate, party_type, party, reference_type, reference_name, cost_center, \
                project, is_advance, user_remark \
         FROM doc_journal_entry_account \
         WHERE parent = $1 AND parentfield = 'accounts' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let mut lines = Vec::with_capacity(rows.len());
    for row in rows {
        let account = nonempty(row.try_get("account")?).unwrap_or_default();
        let debit: Decimal = row.try_get("debit_in_account_currency")?;
        let credit: Decimal = row.try_get("credit_in_account_currency")?;
        if account.is_empty() && debit.is_zero() && credit.is_zero() {
            continue;
        }
        let rate_raw: Decimal = row.try_get("exchange_rate")?;
        lines.push(JournalEntryLine {
            detail_no: Some(row.try_get("name")?),
            account,
            debit_in_account_currency: debit,
            credit_in_account_currency: credit,
            exchange_rate: positive_or_one(rate_raw),
            party_type: nonempty(row.try_get("party_type")?),
            party: nonempty(row.try_get("party")?),
            against_voucher_type: nonempty(row.try_get("reference_type")?),
            against_voucher_no: nonempty(row.try_get("reference_name")?),
            cost_center: nonempty(row.try_get("cost_center")?),
            project: nonempty(row.try_get("project")?),
            is_advance: is_yes(row.try_get("is_advance")?),
            remarks: nonempty(row.try_get("user_remark")?),
        });
    }

    let remarks = nonempty(header.try_get("user_remark")?).or(nonempty(header.try_get("remark")?));
    let voucher = JournalEntryVoucher {
        voucher_no: name.to_owned(),
        voucher_subtype: nonempty(header.try_get("voucher_type")?),
        posting_date,
        transaction_date: None,
        due_date: header.try_get("due_date")?,
        lines,
        finance_book: nonempty(header.try_get("finance_book")?),
        is_opening: is_yes(header.try_get("is_opening")?),
        remarks,
    };
    let plan = LedgerEngine
        .plan_submit(&LedgerVoucherInput::JournalEntry(voucher), &ctx.ledger)
        .map_err(ledger_error)?;
    let gl_entries = persist_plan(conn, &format!("LGR-{name}"), &plan).await?;
    Ok(PostingCounts {
        gl_entries,
        ..PostingCounts::default()
    })
}

async fn submit_payment_entry(
    conn: &mut PgConnection,
    name: &str,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT posting_date, payment_type, paid_from, paid_to, paid_amount, received_amount, \
                source_exchange_rate, target_exchange_rate, party_type, party, project, \
                cost_center, remarks \
         FROM doc_payment_entry WHERE name = $1",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let posting_date: Option<NaiveDate> = header.try_get("posting_date")?;
    let posting_date = posting_date.ok_or_else(|| {
        ServerError::Validation("tanggal posting Payment Entry wajib diisi".to_owned())
    })?;
    let payment_type_raw: Option<String> = header.try_get("payment_type")?;
    let payment_type = match payment_type_raw.as_deref().map(str::trim) {
        Some("Receive") => PaymentType::Receive,
        Some("Pay") => PaymentType::Pay,
        Some("Internal Transfer") | Some("InternalTransfer") => PaymentType::InternalTransfer,
        other => {
            return Err(ServerError::Validation(format!(
                "jenis pembayaran '{}' tidak didukung",
                other.unwrap_or_default()
            )));
        }
    };
    let paid_from = nonempty(header.try_get("paid_from")?)
        .ok_or_else(|| ServerError::Validation("paid_from Payment Entry wajib diisi".to_owned()))?;
    let paid_to = nonempty(header.try_get("paid_to")?)
        .ok_or_else(|| ServerError::Validation("paid_to Payment Entry wajib diisi".to_owned()))?;
    let paid_amount: Decimal = header.try_get("paid_amount")?;
    let received_amount: Decimal = header.try_get("received_amount")?;
    let source_rate: Decimal = header.try_get("source_exchange_rate")?;
    let target_rate: Decimal = header.try_get("target_exchange_rate")?;

    let reference_rows = sqlx::query(
        "SELECT name, reference_doctype, reference_name, due_date, allocated_amount, exchange_rate \
         FROM doc_payment_entry_reference \
         WHERE parent = $1 AND parentfield = 'references' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let mut allocations = Vec::with_capacity(reference_rows.len());
    for row in reference_rows {
        let doctype = nonempty(row.try_get("reference_doctype")?).unwrap_or_default();
        let reference = nonempty(row.try_get("reference_name")?).unwrap_or_default();
        let allocated: Decimal = row.try_get("allocated_amount")?;
        if doctype.is_empty() && reference.is_empty() && allocated.is_zero() {
            continue;
        }
        let exchange_rate: Decimal = row.try_get("exchange_rate")?;
        allocations.push(PaymentAllocationLine {
            detail_no: Some(row.try_get("name")?),
            reference_doctype: doctype,
            reference_name: reference,
            allocated_amount_in_party_currency: allocated,
            invoice_exchange_rate: (exchange_rate > Decimal::ZERO).then_some(exchange_rate),
            due_date: row.try_get("due_date")?,
        });
    }

    let deduction_rows = sqlx::query(
        "SELECT name, account, cost_center, amount, description \
         FROM doc_payment_entry_deduction \
         WHERE parent = $1 AND parentfield = 'deductions' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let mut deductions = Vec::with_capacity(deduction_rows.len());
    for row in deduction_rows {
        let account = nonempty(row.try_get("account")?).unwrap_or_default();
        let amount_base: Decimal = row.try_get("amount")?;
        if account.is_empty() && amount_base.is_zero() {
            continue;
        }
        deductions.push(PaymentDeductionLine {
            account,
            amount_base,
            cost_center: nonempty(row.try_get("cost_center")?),
            project: None,
            description: nonempty(row.try_get("description")?),
        });
    }

    let exchange_gain_loss_account: Option<String> =
        sqlx::query_scalar("SELECT exchange_gain_loss_account FROM doc_company WHERE name = $1")
            .bind(&ctx.company)
            .fetch_optional(&mut *conn)
            .await?
            .flatten()
            .and_then(|value: String| nonempty(Some(value)));

    let voucher = PaymentEntryVoucher {
        voucher_no: name.to_owned(),
        payment_type,
        posting_date,
        transaction_date: None,
        party_type: nonempty(header.try_get("party_type")?),
        party: nonempty(header.try_get("party")?),
        paid_from_account: paid_from,
        paid_from_amount: paid_amount,
        source_exchange_rate: positive_or_one(source_rate),
        paid_to_account: paid_to,
        paid_to_amount: received_amount,
        target_exchange_rate: positive_or_one(target_rate),
        allocations,
        deductions,
        exchange_gain_loss_account,
        cost_center: nonempty(header.try_get("cost_center")?),
        project: nonempty(header.try_get("project")?),
        finance_book: None,
        remarks: nonempty(header.try_get("remarks")?),
    };
    let plan = LedgerEngine
        .plan_submit(&LedgerVoucherInput::PaymentEntry(voucher), &ctx.ledger)
        .map_err(ledger_error)?;
    let gl_entries = persist_plan(conn, &format!("LGR-{name}"), &plan).await?;
    Ok(PostingCounts {
        gl_entries,
        ..PostingCounts::default()
    })
}

async fn load_invoice_taxes(
    conn: &mut PgConnection,
    table: &str,
    name: &str,
    purchase_side: bool,
) -> Result<Vec<InvoiceTaxChargeLine>, ServerError> {
    let extra = if purchase_side {
        ", add_deduct_tax"
    } else {
        ""
    };
    let rows = sqlx::query(&format!(
        "SELECT name, charge_type, account_head, rate, tax_amount, row_id, description, \
                cost_center, project, included_in_print_rate{extra} \
         FROM \"{table}\" WHERE parent = $1 AND parentfield = 'taxes' ORDER BY idx, name"
    ))
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let names: Vec<String> = rows.iter().map(|row| row.get("name")).collect();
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
            let referenced =
                crate::pos_routes::previous_row_original(row_id.as_deref(), &names, original)?;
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
                    "jenis pajak '{other}' belum didukung pada faktur"
                )));
            }
        };
        let add_deduct = if purchase_side {
            let raw: Option<String> = row.try_get("add_deduct_tax")?;
            if raw
                .as_deref()
                .is_some_and(|value| value.trim().eq_ignore_ascii_case("Deduct"))
            {
                TaxAddDeduct::Deduct
            } else {
                TaxAddDeduct::Add
            }
        } else {
            TaxAddDeduct::Add
        };
        taxes.push(InvoiceTaxChargeLine {
            account_head,
            charge_type,
            add_deduct,
            cost_center: row.try_get("cost_center")?,
            project: row.try_get("project")?,
            description: row.try_get("description")?,
        });
    }
    Ok(taxes)
}

fn line_discount(
    qty_abs: Decimal,
    raw_rate: Decimal,
    price_list_rate: Decimal,
    disc_amt: Decimal,
    disc_pct: Decimal,
    trx_dp: u32,
) -> (Decimal, Decimal) {
    if price_list_rate > Decimal::ZERO && raw_rate < price_list_rate {
        (
            price_list_rate,
            (qty_abs * (price_list_rate - raw_rate)).round_dp(trx_dp),
        )
    } else if disc_amt > Decimal::ZERO {
        (raw_rate, (qty_abs * disc_amt).round_dp(trx_dp))
    } else if disc_pct > Decimal::ZERO {
        (
            raw_rate,
            (qty_abs * raw_rate * disc_pct / Decimal::from(100)).round_dp(trx_dp),
        )
    } else {
        (raw_rate, Decimal::ZERO)
    }
}

fn global_discount(
    discount_amount: Decimal,
    discount_percentage: Decimal,
    line_subtotal: Decimal,
    trx_dp: u32,
) -> Result<Decimal, ServerError> {
    if discount_amount < Decimal::ZERO || discount_percentage < Decimal::ZERO {
        return Err(ServerError::Validation(
            "diskon faktur tidak boleh negatif".to_owned(),
        ));
    }
    if discount_amount > Decimal::ZERO {
        Ok(discount_amount)
    } else if discount_percentage > Decimal::ZERO {
        Ok((line_subtotal * discount_percentage / Decimal::from(100)).round_dp(trx_dp))
    } else {
        Ok(Decimal::ZERO)
    }
}

struct SalesItemRow {
    name: String,
    item_code: String,
    qty: Decimal,
    unit_rate: Decimal,
    line_discount: Decimal,
    income_account: String,
    warehouse: Option<String>,
    target_warehouse: Option<String>,
    cost_center: Option<String>,
    project: Option<String>,
    serial_no: Option<String>,
    batch_no: Option<String>,
    serial_and_batch_bundle: Option<String>,
}

async fn submit_sales_invoice(
    conn: &mut PgConnection,
    name: &str,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT posting_date, due_date, customer, customer_name, debit_to, currency, \
                conversion_rate, is_return, return_against, is_pos, update_stock, set_warehouse, \
                set_target_warehouse, discount_amount, additional_discount_percentage, \
                additional_discount_account, cost_center, project, remarks, is_opening, \
                change_amount, account_for_change_amount, cash_bank_account \
         FROM doc_sales_invoice WHERE name = $1",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let posting_date: Option<NaiveDate> = header.try_get("posting_date")?;
    let posting_date = posting_date.ok_or_else(|| {
        ServerError::Validation("tanggal posting Sales Invoice wajib diisi".to_owned())
    })?;
    let customer = nonempty(header.try_get("customer")?)
        .or(nonempty(header.try_get("customer_name")?))
        .ok_or_else(|| ServerError::Validation("pelanggan Sales Invoice wajib diisi".to_owned()))?;
    let debit_to = nonempty(header.try_get("debit_to")?).ok_or_else(|| {
        ServerError::Validation("akun piutang (debit_to) Sales Invoice wajib diisi".to_owned())
    })?;
    let currency =
        nonempty(header.try_get("currency")?).unwrap_or_else(|| ctx.ledger.base_currency.clone());
    let conversion_rate_raw: Decimal = header.try_get("conversion_rate")?;
    let conversion_rate = positive_or_one(conversion_rate_raw);
    let is_return: bool = header.try_get("is_return")?;
    let is_pos: bool = header.try_get("is_pos")?;
    let update_stock: bool = header.try_get("update_stock")?;
    let set_warehouse = nonempty(header.try_get("set_warehouse")?);
    let set_target_warehouse = nonempty(header.try_get("set_target_warehouse")?);
    let trx_dp = if currency.eq_ignore_ascii_case(&ctx.ledger.base_currency) {
        ctx.ledger.clamped_base_precision()
    } else {
        2
    };
    let default_income: Option<String> =
        sqlx::query_scalar("SELECT default_income_account FROM doc_company WHERE name = $1")
            .bind(&ctx.company)
            .fetch_optional(&mut *conn)
            .await?
            .flatten()
            .and_then(|value: String| nonempty(Some(value)));

    let item_rows = sqlx::query(
        "SELECT name, item_code, qty, rate, price_list_rate, discount_amount, \
                discount_percentage, income_account, warehouse, target_warehouse, cost_center, \
                project, serial_no, batch_no, serial_and_batch_bundle \
         FROM doc_sales_invoice_item \
         WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if item_rows.is_empty() {
        return Err(ServerError::Validation(
            "Sales Invoice harus memiliki minimal satu item".to_owned(),
        ));
    }
    let mut items = Vec::with_capacity(item_rows.len());
    for (index, row) in item_rows.into_iter().enumerate() {
        let item_code = nonempty(row.try_get("item_code")?).ok_or_else(|| {
            ServerError::Validation(format!("item baris {} tanpa kode", index + 1))
        })?;
        let qty: Decimal = row.try_get("qty")?;
        if is_return {
            if qty.is_zero() {
                return Err(ServerError::Validation(format!(
                    "kuantitas retur item '{item_code}' tidak boleh 0"
                )));
            }
        } else if qty <= Decimal::ZERO {
            return Err(ServerError::Validation(format!(
                "kuantitas item '{item_code}' harus lebih besar dari 0"
            )));
        }
        let raw_rate: Decimal = row.try_get("rate")?;
        let price_list_rate: Decimal = row.try_get("price_list_rate")?;
        let disc_amt: Decimal = row.try_get("discount_amount")?;
        let disc_pct: Decimal = row.try_get("discount_percentage")?;
        if raw_rate < Decimal::ZERO || disc_amt < Decimal::ZERO || disc_pct < Decimal::ZERO {
            return Err(ServerError::Validation(format!(
                "harga/diskon item '{item_code}' tidak boleh negatif"
            )));
        }
        let (unit_rate, line_discount) = line_discount(
            qty.abs(),
            raw_rate,
            price_list_rate,
            disc_amt,
            disc_pct,
            trx_dp,
        );
        let income_account = nonempty(row.try_get("income_account")?)
            .or_else(|| default_income.clone())
            .ok_or_else(|| {
                ServerError::Validation(format!("akun pendapatan item '{item_code}' wajib diisi"))
            })?;
        items.push(SalesItemRow {
            name: row.try_get("name")?,
            item_code,
            qty,
            unit_rate,
            line_discount,
            income_account,
            warehouse: row.try_get("warehouse")?,
            target_warehouse: row.try_get("target_warehouse")?,
            cost_center: row.try_get("cost_center")?,
            project: row.try_get("project")?,
            serial_no: row.try_get("serial_no")?,
            batch_no: row.try_get("batch_no")?,
            serial_and_batch_bundle: row.try_get("serial_and_batch_bundle")?,
        });
    }

    let taxes = load_invoice_taxes(&mut *conn, "doc_sales_taxes_and_charges", name, false).await?;

    let mut pos_payments = Vec::new();
    let mut change_amount = Decimal::ZERO;
    let mut change_account = None;
    if is_pos {
        let cash_bank_account = nonempty(header.try_get("cash_bank_account")?);
        let payment_rows = sqlx::query(
            "SELECT mode_of_payment, account, amount FROM doc_sales_invoice_payment \
             WHERE parent = $1 AND parentfield = 'payments' ORDER BY idx, name",
        )
        .bind(name)
        .fetch_all(&mut *conn)
        .await?;
        for row in payment_rows {
            let mode: Option<String> = row.try_get("mode_of_payment")?;
            let mode = mode.unwrap_or_default();
            let account = nonempty(row.try_get("account")?)
                .or_else(|| cash_bank_account.clone())
                .unwrap_or_default();
            let amount: Decimal = row.try_get("amount")?;
            if mode.trim().is_empty() && account.trim().is_empty() && amount.is_zero() {
                continue;
            }
            if account.trim().is_empty() {
                return Err(ServerError::Validation(format!(
                    "akun pembayaran '{}' wajib diisi",
                    if mode.trim().is_empty() { "?" } else { &mode }
                )));
            }
            pos_payments.push(PosPaymentModeLine {
                mode_of_payment: mode,
                account,
                amount_trx: amount,
            });
        }
        change_amount = header.try_get("change_amount")?;
        change_account = nonempty(header.try_get("account_for_change_amount")?);
    }

    let raw_lines: Vec<(Decimal, Decimal, Decimal)> = items
        .iter()
        .map(|item| (item.qty, item.unit_rate, item.line_discount))
        .collect();
    let line_subtotal: Decimal = raw_lines
        .iter()
        .map(|&(qty, rate, disc)| (qty.abs() * rate - disc).round_dp(trx_dp))
        .sum();
    let discount_amount: Decimal = header.try_get("discount_amount")?;
    let discount_percentage: Decimal = header.try_get("additional_discount_percentage")?;
    let effective_discount =
        global_discount(discount_amount, discount_percentage, line_subtotal, trx_dp)?;
    let discount_account = nonempty(header.try_get("additional_discount_account")?);

    let voucher = SalesInvoiceVoucher {
        voucher_no: name.to_owned(),
        posting_date,
        transaction_date: None,
        due_date: header.try_get("due_date")?,
        customer,
        debit_to_account: debit_to,
        currency: currency.clone(),
        conversion_rate,
        is_return,
        return_against: nonempty(header.try_get("return_against")?),
        is_pos,
        pos_payments,
        pos_change_amount_trx: change_amount,
        pos_change_account: change_account,
        update_stock,
        global_discount_trx: effective_discount,
        discount_account: discount_account.clone(),
        lines: items
            .iter()
            .map(|item| SalesInvoiceLine {
                detail_no: Some(item.name.clone()),
                qty: item.qty,
                rate_trx: item.unit_rate,
                line_discount_trx: item.line_discount,
                income_account: item.income_account.clone(),
                cost_center: item.cost_center.clone(),
                project: item.project.clone(),
                stock_cogs: None,
            })
            .collect(),
        taxes: taxes.clone(),
        cost_center: nonempty(header.try_get("cost_center")?),
        project: nonempty(header.try_get("project")?),
        finance_book: None,
        is_opening: is_yes(header.try_get("is_opening")?),
        remarks: nonempty(header.try_get("remarks")?),
    };
    let ledger_plan = LedgerEngine
        .plan_submit(&LedgerVoucherInput::SalesInvoice(voucher), &ctx.ledger)
        .map_err(ledger_error)?;

    let mut counts = PostingCounts::default();
    if update_stock {
        let item_codes: Vec<String> = items.iter().map(|item| item.item_code.clone()).collect();
        let non_stock_items: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM doc_item WHERE name = ANY($1) AND is_stock_item = FALSE",
        )
        .bind(&item_codes)
        .fetch_all(&mut *conn)
        .await?;
        let is_stock = |code: &str| !non_stock_items.iter().any(|item| item == code);
        if items.iter().any(|item| is_stock(&item.item_code)) {
            let schedule = compute_invoice_schedule(
                &raw_lines,
                effective_discount,
                discount_account.is_some(),
                &taxes,
                is_return,
                trx_dp,
            )
            .map_err(ledger_error)?;
            let mut movements = Vec::new();
            for (index, item) in items.iter().enumerate() {
                if !is_stock(&item.item_code) {
                    continue;
                }
                let qty_abs = item.qty.abs();
                if qty_abs.is_zero() {
                    continue;
                }
                let mut line = StockMovementLine::new(&item.item_code, qty_abs);
                line.detail_no = Some(item.name.clone());
                line.cost_center = item.cost_center.clone();
                line.project = item.project.clone();
                line.serial_no = item.serial_no.clone();
                line.batch_no = item.batch_no.clone();
                line.serial_and_batch_bundle = item.serial_and_batch_bundle.clone();
                if is_return {
                    let warehouse = nonempty(item.target_warehouse.clone())
                        .or_else(|| nonempty(item.warehouse.clone()))
                        .or_else(|| set_target_warehouse.clone())
                        .or_else(|| set_warehouse.clone())
                        .ok_or_else(|| {
                            ServerError::Validation(format!(
                                "item '{}' memerlukan gudang tujuan retur",
                                item.item_code
                            ))
                        })?;
                    let unit_base =
                        (schedule.line_posting_trx[index] * conversion_rate / qty_abs).round_dp(9);
                    line.target_warehouse = Some(warehouse);
                    line.incoming_rate = Money::new(unit_base);
                } else {
                    let warehouse = nonempty(item.warehouse.clone())
                        .or_else(|| set_warehouse.clone())
                        .ok_or_else(|| {
                            ServerError::Validation(format!(
                                "item '{}' memerlukan gudang sumber",
                                item.item_code
                            ))
                        })?;
                    line.source_warehouse = Some(warehouse);
                }
                movements.push(line);
            }
            if !movements.is_empty() {
                let stock_voucher = if is_return {
                    StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                        voucher_no: name.to_owned(),
                        posting_date,
                        lines: movements,
                    })
                } else {
                    StockVoucherInput::DeliveryNote(DeliveryNoteVoucher {
                        voucher_no: name.to_owned(),
                        posting_date,
                        lines: movements,
                    })
                };
                counts.add(
                    post_invoice_stock(
                        &mut *conn,
                        &ctx.company,
                        &stock_voucher,
                        ctx,
                        &format!("STK-{name}"),
                        true,
                    )
                    .await?,
                );
            }
        }
    }

    counts.gl_entries += persist_plan(&mut *conn, &format!("LGR-{name}"), &ledger_plan).await?;
    Ok(counts)
}

struct PurchaseItemRow {
    name: String,
    item_code: String,
    qty: Decimal,
    unit_rate: Decimal,
    line_discount: Decimal,
    expense_account: Option<String>,
    warehouse: Option<String>,
    from_warehouse: Option<String>,
    received_link: bool,
    cost_center: Option<String>,
    project: Option<String>,
    serial_no: Option<String>,
    batch_no: Option<String>,
    serial_and_batch_bundle: Option<String>,
}

async fn submit_purchase_invoice(
    conn: &mut PgConnection,
    name: &str,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT posting_date, due_date, supplier, supplier_name, credit_to, currency, \
                conversion_rate, is_return, return_against, update_stock, set_warehouse, \
                set_from_warehouse, supplier_warehouse, discount_amount, \
                additional_discount_percentage, cost_center, project, remarks, is_opening \
         FROM doc_purchase_invoice WHERE name = $1",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let posting_date: Option<NaiveDate> = header.try_get("posting_date")?;
    let posting_date = posting_date.ok_or_else(|| {
        ServerError::Validation("tanggal posting Purchase Invoice wajib diisi".to_owned())
    })?;
    let supplier = nonempty(header.try_get("supplier")?)
        .or(nonempty(header.try_get("supplier_name")?))
        .ok_or_else(|| {
            ServerError::Validation("pemasok Purchase Invoice wajib diisi".to_owned())
        })?;
    let credit_to = nonempty(header.try_get("credit_to")?).ok_or_else(|| {
        ServerError::Validation("akun hutang (credit_to) Purchase Invoice wajib diisi".to_owned())
    })?;
    let currency =
        nonempty(header.try_get("currency")?).unwrap_or_else(|| ctx.ledger.base_currency.clone());
    let conversion_rate_raw: Decimal = header.try_get("conversion_rate")?;
    let conversion_rate = positive_or_one(conversion_rate_raw);
    let is_return: bool = header.try_get("is_return")?;
    let update_stock: bool = header.try_get("update_stock")?;
    let set_warehouse = nonempty(header.try_get("set_warehouse")?);
    let set_from_warehouse = nonempty(header.try_get("set_from_warehouse")?);
    let supplier_warehouse = nonempty(header.try_get("supplier_warehouse")?);
    let trx_dp = if currency.eq_ignore_ascii_case(&ctx.ledger.base_currency) {
        ctx.ledger.clamped_base_precision()
    } else {
        2
    };
    let default_expense: Option<String> =
        sqlx::query_scalar("SELECT default_expense_account FROM doc_company WHERE name = $1")
            .bind(&ctx.company)
            .fetch_optional(&mut *conn)
            .await?
            .flatten()
            .and_then(|value: String| nonempty(Some(value)));

    let item_rows = sqlx::query(
        "SELECT name, item_code, qty, rate, price_list_rate, discount_amount, \
                discount_percentage, expense_account, warehouse, from_warehouse, purchase_receipt, \
                pr_detail, cost_center, project, serial_no, batch_no, serial_and_batch_bundle \
         FROM doc_purchase_invoice_item \
         WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if item_rows.is_empty() {
        return Err(ServerError::Validation(
            "Purchase Invoice harus memiliki minimal satu item".to_owned(),
        ));
    }
    let mut items = Vec::with_capacity(item_rows.len());
    for (index, row) in item_rows.into_iter().enumerate() {
        let item_code = nonempty(row.try_get("item_code")?).ok_or_else(|| {
            ServerError::Validation(format!("item baris {} tanpa kode", index + 1))
        })?;
        let qty: Decimal = row.try_get("qty")?;
        if is_return {
            if qty.is_zero() {
                return Err(ServerError::Validation(format!(
                    "kuantitas retur item '{item_code}' tidak boleh 0"
                )));
            }
        } else if qty <= Decimal::ZERO {
            return Err(ServerError::Validation(format!(
                "kuantitas item '{item_code}' harus lebih besar dari 0"
            )));
        }
        let raw_rate: Decimal = row.try_get("rate")?;
        let price_list_rate: Decimal = row.try_get("price_list_rate")?;
        let disc_amt: Decimal = row.try_get("discount_amount")?;
        let disc_pct: Decimal = row.try_get("discount_percentage")?;
        if raw_rate < Decimal::ZERO || disc_amt < Decimal::ZERO || disc_pct < Decimal::ZERO {
            return Err(ServerError::Validation(format!(
                "harga/diskon item '{item_code}' tidak boleh negatif"
            )));
        }
        let (unit_rate, line_discount) = line_discount(
            qty.abs(),
            raw_rate,
            price_list_rate,
            disc_amt,
            disc_pct,
            trx_dp,
        );
        let received_link = nonempty(row.try_get("purchase_receipt")?).is_some()
            || nonempty(row.try_get("pr_detail")?).is_some();
        items.push(PurchaseItemRow {
            name: row.try_get("name")?,
            item_code,
            qty,
            unit_rate,
            line_discount,
            expense_account: nonempty(row.try_get("expense_account")?)
                .or_else(|| default_expense.clone()),
            warehouse: row.try_get("warehouse")?,
            from_warehouse: row.try_get("from_warehouse")?,
            received_link,
            cost_center: row.try_get("cost_center")?,
            project: row.try_get("project")?,
            serial_no: row.try_get("serial_no")?,
            batch_no: row.try_get("batch_no")?,
            serial_and_batch_bundle: row.try_get("serial_and_batch_bundle")?,
        });
    }
    let taxes =
        load_invoice_taxes(&mut *conn, "doc_purchase_taxes_and_charges", name, true).await?;

    let item_codes: Vec<String> = items.iter().map(|item| item.item_code.clone()).collect();
    let non_stock_items: Vec<String> = if update_stock {
        sqlx::query_scalar(
            "SELECT name FROM doc_item WHERE name = ANY($1) AND is_stock_item = FALSE",
        )
        .bind(&item_codes)
        .fetch_all(&mut *conn)
        .await?
    } else {
        Vec::new()
    };
    let is_stock = |code: &str| !non_stock_items.iter().any(|item| item == code);

    let mut lines = Vec::with_capacity(items.len());
    for item in &items {
        let stock_item = update_stock && is_stock(&item.item_code);
        let mut expense_account = item.expense_account.clone().unwrap_or_default();
        let mut received = item.received_link;
        if stock_item && ctx.perpetual_inventory {
            if is_return {
                expense_account = ctx.gl.inventory_account.clone();
                received = false;
            } else {
                received = true;
                if expense_account.is_empty() {
                    expense_account = ctx.gl.inventory_account.clone();
                }
            }
        }
        if !received && expense_account.is_empty() {
            return Err(ServerError::Validation(format!(
                "akun beban item '{}' wajib diisi",
                item.item_code
            )));
        }
        lines.push(PurchaseInvoiceLine {
            detail_no: Some(item.name.clone()),
            qty: item.qty,
            rate_trx: item.unit_rate,
            line_discount_trx: item.line_discount,
            expense_account,
            received_via_purchase_receipt: received,
            srnb_account: received.then(|| ctx.gl.srnb_account.clone()),
            cost_center: item.cost_center.clone(),
            project: item.project.clone(),
        });
    }

    let raw_lines: Vec<(Decimal, Decimal, Decimal)> = items
        .iter()
        .map(|item| (item.qty, item.unit_rate, item.line_discount))
        .collect();
    let line_subtotal: Decimal = raw_lines
        .iter()
        .map(|&(qty, rate, disc)| (qty.abs() * rate - disc).round_dp(trx_dp))
        .sum();
    let discount_amount: Decimal = header.try_get("discount_amount")?;
    let discount_percentage: Decimal = header.try_get("additional_discount_percentage")?;
    let effective_discount =
        global_discount(discount_amount, discount_percentage, line_subtotal, trx_dp)?;

    let voucher = PurchaseInvoiceVoucher {
        voucher_no: name.to_owned(),
        posting_date,
        transaction_date: None,
        due_date: header.try_get("due_date")?,
        supplier,
        credit_to_account: credit_to,
        currency: currency.clone(),
        conversion_rate,
        is_return,
        return_against: nonempty(header.try_get("return_against")?),
        update_stock,
        global_discount_trx: effective_discount,
        discount_account: None,
        lines,
        taxes: taxes.clone(),
        cost_center: nonempty(header.try_get("cost_center")?),
        project: nonempty(header.try_get("project")?),
        finance_book: None,
        is_opening: is_yes(header.try_get("is_opening")?),
        remarks: nonempty(header.try_get("remarks")?),
    };
    let ledger_plan = LedgerEngine
        .plan_submit(&LedgerVoucherInput::PurchaseInvoice(voucher), &ctx.ledger)
        .map_err(ledger_error)?;

    let mut counts = PostingCounts::default();
    if update_stock && items.iter().any(|item| is_stock(&item.item_code)) {
        let schedule = compute_invoice_schedule(
            &raw_lines,
            effective_discount,
            false,
            &taxes,
            is_return,
            trx_dp,
        )
        .map_err(ledger_error)?;
        let mut movements = Vec::new();
        for (index, item) in items.iter().enumerate() {
            if !is_stock(&item.item_code) {
                continue;
            }
            let qty_abs = item.qty.abs();
            if qty_abs.is_zero() {
                continue;
            }
            let mut line = StockMovementLine::new(&item.item_code, qty_abs);
            line.detail_no = Some(item.name.clone());
            line.cost_center = item.cost_center.clone();
            line.project = item.project.clone();
            line.serial_no = item.serial_no.clone();
            line.batch_no = item.batch_no.clone();
            line.serial_and_batch_bundle = item.serial_and_batch_bundle.clone();
            if is_return {
                let warehouse = nonempty(item.from_warehouse.clone())
                    .or_else(|| nonempty(item.warehouse.clone()))
                    .or_else(|| set_from_warehouse.clone())
                    .or_else(|| set_warehouse.clone())
                    .or_else(|| supplier_warehouse.clone())
                    .ok_or_else(|| {
                        ServerError::Validation(format!(
                            "item '{}' memerlukan gudang sumber retur",
                            item.item_code
                        ))
                    })?;
                line.source_warehouse = Some(warehouse);
            } else {
                let warehouse = nonempty(item.warehouse.clone())
                    .or_else(|| set_warehouse.clone())
                    .ok_or_else(|| {
                        ServerError::Validation(format!(
                            "item '{}' memerlukan gudang tujuan",
                            item.item_code
                        ))
                    })?;
                let unit_base =
                    (schedule.line_posting_trx[index] * conversion_rate / qty_abs).round_dp(9);
                line.target_warehouse = Some(warehouse);
                line.incoming_rate = Money::new(unit_base);
            }
            movements.push(line);
        }
        if !movements.is_empty() {
            let stock_voucher = if is_return {
                StockVoucherInput::DeliveryNote(DeliveryNoteVoucher {
                    voucher_no: name.to_owned(),
                    posting_date,
                    lines: movements,
                })
            } else {
                StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                    voucher_no: name.to_owned(),
                    posting_date,
                    lines: movements,
                })
            };
            // Debit Note with update_stock reverses inventory directly in the ledger
            // (`Cr Inventory`), so the Delivery Note's COGS-style GL is skipped.
            let persist_stock_gl = !is_return;
            counts.add(
                post_invoice_stock(
                    &mut *conn,
                    &ctx.company,
                    &stock_voucher,
                    ctx,
                    &format!("STK-{name}"),
                    persist_stock_gl,
                )
                .await?,
            );
        }
    }

    counts.gl_entries += persist_plan(&mut *conn, &format!("LGR-{name}"), &ledger_plan).await?;
    Ok(counts)
}

async fn post_invoice_stock(
    conn: &mut PgConnection,
    company: &str,
    voucher: &StockVoucherInput,
    ctx: &StockContext,
    gl_prefix: &str,
    persist_stock_gl: bool,
) -> Result<PostingCounts, ServerError> {
    let locks = StockEngine.lock_keys_for(std::slice::from_ref(voucher), company);
    if locks.is_empty() {
        return Err(ServerError::Validation(
            "faktur tidak menyentuh gudang mana pun".to_owned(),
        ));
    }
    acquire_locks(&mut *conn, &locks).await?;
    ensure_serials_available(&mut *conn, company, voucher).await?;
    let initial = load_bins(&mut *conn, company, &locks).await?;
    let plan = StockEngine
        .plan_submit(voucher, ctx, &initial)
        .map_err(stock_error)?;
    let backdated = is_backdated(&mut *conn, company, &locks, voucher.posting_date()).await?;

    for entry in &plan.stock_ledger_entries {
        insert_sle(&mut *conn, entry).await?;
    }
    apply_bins(&mut *conn, company, &locks, &plan.resulting_state).await?;

    let mut gl_entries = 0usize;
    if persist_stock_gl && let Some(gl) = &plan.ledger_posting_plan {
        for (index, entry) in gl.gl_entries.iter().enumerate() {
            insert_gl_entry(&mut *conn, gl_prefix, index, entry).await?;
            gl_entries += 1;
        }
    }
    let repost_queued = if backdated {
        enqueue_repost(&mut *conn, voucher, &locks).await?
    } else {
        0
    };
    Ok(PostingCounts {
        gl_entries,
        stock_ledger_entries: plan.stock_ledger_entries.len(),
        repost_queued,
    })
}

async fn submit_period_closing_voucher(
    conn: &mut PgConnection,
    name: &str,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT transaction_date, fiscal_year, period_start_date, period_end_date, \
                closing_account_head, remarks \
         FROM doc_period_closing_voucher WHERE name = $1",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let transaction_date: Option<NaiveDate> = header.try_get("transaction_date")?;
    let period_end_date: Option<NaiveDate> = header.try_get("period_end_date")?;
    let posting_date = transaction_date
        .or(period_end_date)
        .unwrap_or_else(|| chrono::Utc::now().date_naive());
    let fiscal_year = nonempty(header.try_get("fiscal_year")?)
        .or_else(|| ctx.ledger.fiscal_year.clone())
        .ok_or_else(|| {
            ServerError::Validation("fiscal_year Period Closing Voucher wajib diisi".to_owned())
        })?;
    let closing_account_head =
        nonempty(header.try_get("closing_account_head")?).ok_or_else(|| {
            ServerError::Validation(
                "closing_account_head Period Closing Voucher wajib diisi".to_owned(),
            )
        })?;
    let period_start_date: Option<NaiveDate> = header.try_get("period_start_date")?;
    let window_end = period_end_date.or(transaction_date);

    let pl_balances = period_pl_balances(conn, ctx, period_start_date, window_end).await?;
    let voucher = PeriodClosingVoucherInput {
        voucher_no: name.to_owned(),
        posting_date,
        fiscal_year,
        closing_account_head,
        cost_center: None,
        finance_book: None,
        pl_balances,
        remarks: nonempty(header.try_get("remarks")?),
    };
    let plan = LedgerEngine
        .plan_submit(
            &LedgerVoucherInput::PeriodClosingVoucher(voucher),
            &ctx.ledger,
        )
        .map_err(ledger_error)?;
    let gl_entries = persist_plan(conn, &format!("LGR-{name}"), &plan).await?;
    Ok(PostingCounts {
        gl_entries,
        ..PostingCounts::default()
    })
}

async fn period_pl_balances(
    conn: &mut PgConnection,
    ctx: &StockContext,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
) -> Result<Vec<PeriodAccountBalance>, ServerError> {
    let rows = sqlx::query(
        "SELECT account, cost_center, project, finance_book, debit, credit, \
                debit_in_account_currency, credit_in_account_currency \
         FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE AND posting_date IS NOT NULL \
           AND ($2::date IS NULL OR posting_date >= $2) \
           AND ($3::date IS NULL OR posting_date <= $3) \
         ORDER BY account, cost_center NULLS FIRST, project NULLS FIRST, \
                  finance_book NULLS FIRST",
    )
    .bind(&ctx.company)
    .bind(period_start)
    .bind(period_end)
    .fetch_all(&mut *conn)
    .await?;

    type BalanceKey = (String, Option<String>, Option<String>, Option<String>);
    let mut balances: BTreeMap<BalanceKey, (Decimal, Decimal)> = BTreeMap::new();
    for row in rows {
        let account = nonempty(row.try_get("account")?).unwrap_or_default();
        let Some(meta) = ctx.ledger.accounts.get(&account) else {
            continue;
        };
        if meta.report_type != AccountReportType::ProfitAndLoss {
            continue;
        }
        let debit: Decimal = row.try_get("debit")?;
        let credit: Decimal = row.try_get("credit")?;
        let debit_acct: Decimal = row.try_get("debit_in_account_currency")?;
        let credit_acct: Decimal = row.try_get("credit_in_account_currency")?;
        let base = debit - credit;
        let acct = debit_acct - credit_acct;
        if base.is_zero() && acct.is_zero() {
            continue;
        }
        let key = (
            account,
            nonempty(row.try_get("cost_center")?),
            nonempty(row.try_get("project")?),
            nonempty(row.try_get("finance_book")?),
        );
        let slot = balances
            .entry(key)
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        slot.0 += base;
        slot.1 += acct;
    }
    let mut out = Vec::new();
    for ((account, cost_center, project, finance_book), (base, acct)) in balances {
        if base.is_zero() && acct.is_zero() {
            continue;
        }
        out.push(PeriodAccountBalance {
            account,
            cost_center,
            project,
            finance_book,
            net_debit_minus_credit_base: base,
            net_debit_minus_credit_account_currency: acct,
        });
    }
    Ok(out)
}
