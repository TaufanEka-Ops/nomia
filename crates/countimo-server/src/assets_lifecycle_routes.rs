//! Fixed assets lifecycle and automated depreciation (`Tahap 3-A`).
//!
//! Contains the pure Decimal depreciation schedule calculator (Straight Line and
//! Double Declining Balance, optional calendar-day prorata) plus lifecycle
//! submit/cancel wiring for `asset`, `asset_movement`, `asset_value_adjustment`,
//! `asset_capitalization`, and `asset_repair`. The scheduled job handler
//! [`post_due_depreciation_entries`] posts due schedule rows to `doc_gl_entry`.

use std::collections::BTreeMap;
use std::str::FromStr;

use chrono::{Months, NaiveDate, Utc};
use countimo_ledger::{
    JournalEntryLine, JournalEntryVoucher, LedgerAccountKind, LedgerEngine, LedgerVoucherInput,
};
use countimo_stock::{
    StockContext, StockEngine, StockEntryVoucher, StockMovementLine, StockVoucherInput,
};
use countimo_types::{AiAccountPolicy, AuthPrincipal, CountimoError, StockEntryPurpose, UserTier};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{PgConnection, Row};

use crate::ServerError;
use crate::ledger_lifecycle_routes::{
    PostingCounts, cancel_posting_artifacts, load_ledger_context,
};
use crate::lifecycle::{
    CancelOutcome, SubmitOutcome, acquire_locks, apply_bins, enqueue_repost,
    ensure_company_allowed, ensure_serials_available, insert_sle, is_backdated, load_bins,
};
use crate::repost_worker::insert_gl_entry;

/// One row of a computed depreciation schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DepreciationScheduleLine {
    pub schedule_date: NaiveDate,
    pub depreciation_amount: Decimal,
    pub accumulated_depreciation_amount: Decimal,
}

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn ledger_error(err: countimo_ledger::LedgerError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn stock_error(err: countimo_stock::StockError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn add_months(date: NaiveDate, months: u32) -> Result<NaiveDate, ServerError> {
    date.checked_add_months(Months::new(months))
        .ok_or_else(|| validation("tanggal jadwal penyusutan meluap"))
}

/// Computes a deterministic depreciation schedule with exact `Decimal` arithmetic.
///
/// `cost` is the depreciable cost (after any opening accumulated depreciation),
/// `salvage_value` is the expected residual value, `frequency_months` is the
/// number of months between entries, and `total_periods` is the number of rows.
/// When `daily_prorata` is set, amounts are weighted by the calendar days in each
/// period interval so the final row clears the remaining depreciable base exactly.
pub fn compute_depreciation_schedule(
    cost: Decimal,
    salvage_value: Decimal,
    start_date: NaiveDate,
    total_periods: u32,
    frequency_months: u32,
    method: &str,
    daily_prorata: bool,
) -> Result<Vec<DepreciationScheduleLine>, ServerError> {
    if cost <= Decimal::ZERO {
        return Err(validation("nilai perolehan aset harus lebih besar dari 0"));
    }
    if salvage_value < Decimal::ZERO {
        return Err(validation("nilai residu aset tidak boleh negatif"));
    }
    if salvage_value >= cost {
        return Err(validation(
            "nilai residu aset harus lebih kecil dari nilai perolehan",
        ));
    }
    if total_periods == 0 {
        return Err(validation(
            "total_number_of_depreciations harus lebih besar dari 0",
        ));
    }
    if frequency_months == 0 {
        return Err(validation(
            "frequency_of_depreciation harus lebih besar dari 0",
        ));
    }
    let method = method.trim();
    if method != "Straight Line" && method != "Double Declining Balance" {
        return Err(validation(format!(
            "metode penyusutan '{method}' belum didukung"
        )));
    }
    let periods = usize::try_from(total_periods)
        .map_err(|_| validation("total_number_of_depreciations terlalu besar"))?;
    let base = cost - salvage_value;

    let mut dates = Vec::with_capacity(periods);
    for index in 1..=total_periods {
        let months = frequency_months
            .checked_mul(index)
            .ok_or_else(|| validation("frekuensi penyusutan meluap"))?;
        dates.push(add_months(start_date, months)?);
    }
    let mut day_weights = Vec::with_capacity(periods);
    let mut total_days: i64 = 0;
    let mut previous = start_date;
    for date in &dates {
        let days = (*date - previous).num_days().max(1);
        day_weights.push(days);
        total_days += days;
        previous = *date;
    }
    let total_days_dec = Decimal::from(total_days.max(1));
    let periods_dec = Decimal::from(total_periods);

    let mut rows = Vec::with_capacity(periods);
    let mut accumulated = Decimal::ZERO;
    for index in 0..periods {
        let remaining_base = base - accumulated;
        let is_last = index + 1 == periods;
        let amount = if method == "Straight Line" {
            if is_last {
                remaining_base
            } else if daily_prorata {
                (base * Decimal::from(day_weights[index]) / total_days_dec).round_dp(9)
            } else {
                (base / periods_dec).round_dp(9)
            }
        } else {
            // Double Declining Balance: double the straight-line rate on the opening book value.
            let opening_book = cost - accumulated;
            let raw = (opening_book * Decimal::from(2) / periods_dec).round_dp(9);
            let weighted = if daily_prorata {
                (raw * Decimal::from(day_weights[index]) * periods_dec / total_days_dec).round_dp(9)
            } else {
                raw
            };
            if is_last {
                remaining_base
            } else {
                weighted.min(remaining_base)
            }
        };
        let amount = amount.max(Decimal::ZERO).min(remaining_base);
        accumulated += amount;
        rows.push(DepreciationScheduleLine {
            schedule_date: dates[index],
            depreciation_amount: amount,
            accumulated_depreciation_amount: accumulated,
        });
    }
    Ok(rows)
}

/// Whether the generic lifecycle should dispatch `slug` to this module.
pub(crate) fn is_asset_voucher_slug(slug: &str) -> bool {
    matches!(
        slug,
        "asset"
            | "asset_movement"
            | "asset_value_adjustment"
            | "asset_capitalization"
            | "asset_repair"
    )
}

fn parent_table_for_slug(slug: &str) -> &'static str {
    match slug {
        "asset" => "doc_asset",
        "asset_movement" => "doc_asset_movement",
        "asset_value_adjustment" => "doc_asset_value_adjustment",
        "asset_capitalization" => "doc_asset_capitalization",
        "asset_repair" => "doc_asset_repair",
        other => panic!("slug aset tidak dikenal: {other}"),
    }
}

fn voucher_type_for_slug(slug: &str) -> &'static str {
    match slug {
        "asset" => "Asset",
        "asset_movement" => "Asset Movement",
        "asset_value_adjustment" => "Asset Value Adjustment",
        "asset_capitalization" => "Asset Capitalization",
        "asset_repair" => "Asset Repair",
        other => panic!("slug aset tidak dikenal: {other}"),
    }
}

fn date_expr_for_slug(slug: &str) -> &'static str {
    match slug {
        "asset" => "COALESCE(available_for_use_date, purchase_date)",
        "asset_movement" => "transaction_date::date",
        "asset_value_adjustment" => "date",
        "asset_capitalization" => "posting_date",
        "asset_repair" => "failure_date::date",
        other => panic!("slug aset tidak dikenal: {other}"),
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

pub(crate) fn system_principal(company: &str) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "system-assets".to_owned(),
        user_id: "Administrator".to_owned(),
        username: "Administrator".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "system".to_owned(),
        session_id: "system".to_owned(),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

struct AssetAccountSet {
    fixed_asset: Option<String>,
    accumulated_depreciation: Option<String>,
    depreciation_expense: Option<String>,
}

fn find_account_kind(ctx: &StockContext, kind: LedgerAccountKind) -> Option<String> {
    ctx.ledger
        .accounts
        .values()
        .find(|meta| meta.kind == kind && !meta.is_group && !meta.disabled)
        .map(|meta| meta.name.clone())
}

async fn resolve_asset_accounts(
    conn: &mut PgConnection,
    ctx: &StockContext,
    company: &str,
    asset_category: Option<&str>,
) -> Result<AssetAccountSet, ServerError> {
    let mut set = AssetAccountSet {
        fixed_asset: None,
        accumulated_depreciation: None,
        depreciation_expense: None,
    };
    if let Some(category) = asset_category.map(str::trim).filter(|c| !c.is_empty())
        && let Some(row) = sqlx::query(
            "SELECT fixed_asset_account, accumulated_depreciation_account, \
                    depreciation_expense_account \
             FROM doc_asset_category_account \
             WHERE parent = $1 \
               AND (company_name = $2 OR company_name IS NULL OR company_name = '') \
             ORDER BY CASE WHEN company_name = $2 THEN 0 ELSE 1 END, idx, name \
             LIMIT 1",
        )
        .bind(category)
        .bind(company)
        .fetch_optional(&mut *conn)
        .await?
    {
        set.fixed_asset = nonempty(row.try_get("fixed_asset_account")?);
        set.accumulated_depreciation = nonempty(row.try_get("accumulated_depreciation_account")?);
        set.depreciation_expense = nonempty(row.try_get("depreciation_expense_account")?);
    }
    if set.fixed_asset.is_none() {
        set.fixed_asset = find_account_kind(ctx, LedgerAccountKind::FixedAsset);
    }
    if set.accumulated_depreciation.is_none() {
        set.accumulated_depreciation =
            find_account_kind(ctx, LedgerAccountKind::AccumulatedDepreciation);
    }
    if set.depreciation_expense.is_none() {
        set.depreciation_expense = find_account_kind(ctx, LedgerAccountKind::Depreciation);
    }
    Ok(set)
}

fn je_line(
    account: String,
    debit: Decimal,
    credit: Decimal,
    detail_no: Option<String>,
    cost_center: Option<String>,
    project: Option<String>,
    remarks: Option<String>,
) -> JournalEntryLine {
    JournalEntryLine {
        detail_no,
        account,
        debit_in_account_currency: debit,
        credit_in_account_currency: credit,
        exchange_rate: Decimal::ONE,
        party_type: None,
        party: None,
        against_voucher_type: None,
        against_voucher_no: None,
        cost_center,
        project,
        is_advance: false,
        remarks,
    }
}

async fn post_journal_entry(
    conn: &mut PgConnection,
    ctx: &StockContext,
    voucher_no: &str,
    posting_date: NaiveDate,
    lines: Vec<JournalEntryLine>,
    remarks: Option<String>,
) -> Result<usize, ServerError> {
    let voucher = JournalEntryVoucher {
        voucher_no: voucher_no.to_owned(),
        voucher_subtype: None,
        posting_date,
        transaction_date: None,
        due_date: None,
        lines,
        finance_book: None,
        is_opening: false,
        remarks,
    };
    let plan = LedgerEngine
        .plan_submit(&LedgerVoucherInput::JournalEntry(voucher), &ctx.ledger)
        .map_err(ledger_error)?;
    let prefix = format!("AST-{voucher_no}");
    for (index, entry) in plan.gl_entries.iter().enumerate() {
        insert_gl_entry(&mut *conn, &prefix, index, entry).await?;
    }
    Ok(plan.gl_entries.len())
}

async fn consume_stock(
    conn: &mut PgConnection,
    company: &str,
    posting_date: NaiveDate,
    voucher_no: &str,
    lines: Vec<StockMovementLine>,
    ctx: &StockContext,
) -> Result<usize, ServerError> {
    if lines.is_empty() {
        return Ok(0);
    }
    let voucher = StockVoucherInput::StockEntry(StockEntryVoucher {
        voucher_no: voucher_no.to_owned(),
        posting_date,
        purpose: StockEntryPurpose::MaterialIssue,
        lines,
    });
    let locks = StockEngine.lock_keys_for(std::slice::from_ref(&voucher), company);
    if locks.is_empty() {
        return Err(validation("dokumen aset tidak menyentuh gudang mana pun"));
    }
    acquire_locks(&mut *conn, &locks).await?;
    ensure_serials_available(&mut *conn, company, &voucher).await?;
    let initial = load_bins(&mut *conn, company, &locks).await?;
    let backdated = is_backdated(&mut *conn, company, &locks, posting_date).await?;
    let plan = StockEngine
        .plan_submit(&voucher, ctx, &initial)
        .map_err(stock_error)?;
    for entry in &plan.stock_ledger_entries {
        insert_sle(&mut *conn, entry).await?;
    }
    apply_bins(&mut *conn, company, &locks, &plan.resulting_state).await?;
    if backdated {
        let _ = enqueue_repost(&mut *conn, &voucher, &locks).await?;
    }
    Ok(plan.stock_ledger_entries.len())
}

/// Submits a stored asset voucher inside the caller's transaction.
pub(crate) async fn submit_asset_voucher_in_tx(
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
        validation(format!(
            "tanggal dokumen {voucher_type} '{name}' wajib diisi"
        ))
    })?;
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;
    let counts = match slug {
        "asset" => submit_asset(&mut *conn, &company, name).await?,
        "asset_movement" => submit_asset_movement(&mut *conn, &company, name).await?,
        "asset_value_adjustment" => {
            submit_asset_value_adjustment(&mut *conn, &company, name, posting_date, &ctx).await?
        }
        "asset_capitalization" => {
            submit_asset_capitalization(&mut *conn, &company, name, posting_date, &ctx).await?
        }
        "asset_repair" => {
            submit_asset_repair(&mut *conn, &company, name, posting_date, &ctx).await?
        }
        _ => unreachable!("slug aset sudah disaring"),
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

/// Cancels a stored asset voucher inside the caller's transaction.
pub(crate) async fn cancel_asset_voucher_in_tx(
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
    let posting_date = doc_date.unwrap_or_else(|| Utc::now().date_naive());
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;
    let prefix = format!("CANCEL-AST-{name}");
    let artifacts = match slug {
        "asset" => {
            let artifacts = cancel_posting_artifacts(
                &mut *conn,
                &company,
                &ctx,
                &[],
                &[name.to_owned()],
                &[],
                &prefix,
                true,
            )
            .await?;
            sqlx::query(
                "UPDATE doc_asset_depreciation_schedule \
                 SET docstatus = 2, status = 'Cancelled', modified = NOW() \
                 WHERE asset = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
            sqlx::query(
                "UPDATE doc_asset SET status = 'Cancelled', modified = NOW() WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
            artifacts
        }
        "asset_movement" => {
            cancel_asset_movement_effects(&mut *conn, &company, name).await?;
            cancel_posting_artifacts(
                &mut *conn,
                &company,
                &ctx,
                &[],
                &[name.to_owned()],
                &[],
                &prefix,
                true,
            )
            .await?
        }
        "asset_value_adjustment" => {
            let artifacts = cancel_posting_artifacts(
                &mut *conn,
                &company,
                &ctx,
                &[],
                &[name.to_owned()],
                &[name.to_owned()],
                &prefix,
                false,
            )
            .await?;
            revert_value_adjustment(&mut *conn, name).await?;
            artifacts
        }
        "asset_capitalization" => {
            let artifacts = cancel_posting_artifacts(
                &mut *conn,
                &company,
                &ctx,
                &[name.to_owned()],
                &[name.to_owned()],
                &[name.to_owned()],
                &prefix,
                false,
            )
            .await?;
            revert_capitalization(&mut *conn, name).await?;
            artifacts
        }
        "asset_repair" => {
            let artifacts = cancel_posting_artifacts(
                &mut *conn,
                &company,
                &ctx,
                &[name.to_owned()],
                &[name.to_owned()],
                &[name.to_owned()],
                &prefix,
                false,
            )
            .await?;
            revert_repair(&mut *conn, name).await?;
            artifacts
        }
        _ => unreachable!("slug aset sudah disaring"),
    };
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

async fn submit_asset(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<PostingCounts, ServerError> {
    let row = sqlx::query(
        "SELECT asset_category, purchase_date, available_for_use_date, net_purchase_amount, \
                purchase_amount, additional_asset_cost, total_asset_cost, \
                opening_accumulated_depreciation, calculate_depreciation, depreciation_method, \
                frequency_of_depreciation, total_number_of_depreciations, \
                opening_number_of_booked_depreciations, default_finance_book, cost_center \
         FROM doc_asset WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Asset '{name}' tidak ditemukan")))?;
    let asset_category = nonempty(row.try_get("asset_category")?);
    let purchase_date: Option<NaiveDate> = row.try_get("purchase_date")?;
    let available_date: Option<NaiveDate> = row.try_get("available_for_use_date")?;
    let net_purchase: Decimal = row.try_get("net_purchase_amount")?;
    let purchase_amount: Decimal = row.try_get("purchase_amount")?;
    let additional_cost: Decimal = row.try_get("additional_asset_cost")?;
    let total_asset_cost: Decimal = row.try_get("total_asset_cost")?;
    let opening_accumulated: Decimal = row.try_get("opening_accumulated_depreciation")?;
    let calculate_depreciation: bool = row.try_get("calculate_depreciation")?;

    let cost = if total_asset_cost > Decimal::ZERO {
        total_asset_cost
    } else if net_purchase > Decimal::ZERO {
        net_purchase + additional_cost
    } else if purchase_amount > Decimal::ZERO {
        purchase_amount + additional_cost
    } else {
        Decimal::ZERO
    };
    if cost <= Decimal::ZERO {
        return Err(validation("nilai perolehan Asset harus lebih besar dari 0"));
    }

    let mut method = nonempty(row.try_get("depreciation_method")?);
    let mut frequency: i64 = row.try_get("frequency_of_depreciation")?;
    let mut periods: i64 = row.try_get("total_number_of_depreciations")?;
    let opening_booked: i64 = row.try_get("opening_number_of_booked_depreciations")?;
    let finance_book = nonempty(row.try_get("default_finance_book")?);

    let fb_row = sqlx::query(
        "SELECT finance_book, depreciation_method, frequency_of_depreciation, \
                total_number_of_depreciations, depreciation_start_date, \
                expected_value_after_useful_life, salvage_value_percentage, \
                daily_prorata_based \
         FROM doc_asset_finance_book \
         WHERE parent = $1 ORDER BY idx, name LIMIT 1",
    )
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?;
    let mut daily_prorata = false;
    let mut salvage_value = Decimal::ZERO;
    let mut start_date = available_date.or(purchase_date);
    if let Some(fb) = &fb_row {
        if method.is_none() {
            method = nonempty(fb.try_get("depreciation_method")?);
        }
        let fb_freq: Option<i64> = fb.try_get("frequency_of_depreciation")?;
        if frequency <= 0 {
            frequency = fb_freq.unwrap_or(0);
        }
        let fb_periods: Option<i64> = fb.try_get("total_number_of_depreciations")?;
        if periods <= 0 {
            periods = fb_periods.unwrap_or(0);
        }
        if start_date.is_none() {
            start_date = fb.try_get("depreciation_start_date")?;
        }
        daily_prorata = fb.try_get("daily_prorata_based")?;
        let expected: Option<Decimal> = fb.try_get("expected_value_after_useful_life")?;
        let salvage_pct: Option<Decimal> = fb.try_get("salvage_value_percentage")?;
        salvage_value = expected.unwrap_or(Decimal::ZERO);
        if salvage_value <= Decimal::ZERO && salvage_pct.unwrap_or(Decimal::ZERO) > Decimal::ZERO {
            salvage_value =
                (cost * salvage_pct.unwrap_or(Decimal::ZERO) / Decimal::from(100)).round_dp(2);
        }
    }
    let method = method.unwrap_or_else(|| "Straight Line".to_owned());
    if calculate_depreciation {
        if frequency <= 0 {
            frequency = 12;
        }
        if periods <= 0 {
            return Err(validation(
                "total_number_of_depreciations Asset wajib diisi",
            ));
        }
        let start = start_date.unwrap_or_else(|| Utc::now().date_naive());
        let depreciable_cost = cost - opening_accumulated;
        let schedule = compute_depreciation_schedule(
            depreciable_cost,
            salvage_value,
            start,
            u32::try_from(periods)
                .map_err(|_| validation("jumlah periode penyusutan tidak valid"))?,
            u32::try_from(frequency).map_err(|_| validation("frekuensi penyusutan tidak valid"))?,
            &method,
            daily_prorata,
        )?;
        let schedule_name: String = format!("ADS-{name}").chars().take(140).collect();
        sqlx::query(
            "INSERT INTO doc_asset_depreciation_schedule \
                (name, asset, naming_series, company, net_purchase_amount, \
                 opening_accumulated_depreciation, opening_number_of_booked_depreciations, \
                 finance_book, finance_book_id, depreciation_method, \
                 total_number_of_depreciations, rate_of_depreciation, daily_prorata_based, \
                 shift_based, frequency_of_depreciation, expected_value_after_useful_life, \
                 value_after_depreciation, status) \
             VALUES ($1, $2, 'ADS-.YYYY.-', $3, $4, $5, $6, $7, 1, $8, $9, $10, $11, FALSE, \
                     $12, $13, $14, 'Active') \
             ON CONFLICT (name) DO UPDATE SET \
                company = EXCLUDED.company, net_purchase_amount = EXCLUDED.net_purchase_amount, \
                depreciation_method = EXCLUDED.depreciation_method, \
                total_number_of_depreciations = EXCLUDED.total_number_of_depreciations, \
                frequency_of_depreciation = EXCLUDED.frequency_of_depreciation, \
                daily_prorata_based = EXCLUDED.daily_prorata_based, \
                expected_value_after_useful_life = EXCLUDED.expected_value_after_useful_life, \
                value_after_depreciation = EXCLUDED.value_after_depreciation, \
                status = 'Active', docstatus = 0, modified = NOW()",
        )
        .bind(&schedule_name)
        .bind(name)
        .bind(company)
        .bind(cost)
        .bind(opening_accumulated)
        .bind(opening_booked)
        .bind(&finance_book)
        .bind(&method)
        .bind(periods)
        .bind(Decimal::from(100) / Decimal::from(periods))
        .bind(daily_prorata)
        .bind(frequency)
        .bind(salvage_value)
        .bind(cost - opening_accumulated)
        .execute(&mut *conn)
        .await?;
        sqlx::query("DELETE FROM doc_depreciation_schedule WHERE parent = $1")
            .bind(&schedule_name)
            .execute(&mut *conn)
            .await?;
        for (index, line) in schedule.iter().enumerate() {
            sqlx::query(
                "INSERT INTO doc_depreciation_schedule \
                    (name, parent, parenttype, parentfield, idx, schedule_date, \
                     depreciation_amount, accumulated_depreciation_amount) \
                 VALUES ($1, $2, 'Asset Depreciation Schedule', 'depreciation_schedule', $3, \
                         $4, $5, $6)",
            )
            .bind(
                format!("{schedule_name}-{:03}", index + 1)
                    .chars()
                    .take(140)
                    .collect::<String>(),
            )
            .bind(&schedule_name)
            .bind(index as i32 + 1)
            .bind(line.schedule_date)
            .bind(line.depreciation_amount)
            .bind(line.accumulated_depreciation_amount + opening_accumulated)
            .execute(&mut *conn)
            .await?;
        }
        let first_date = schedule.first().map(|line| line.schedule_date);
        sqlx::query(
            "UPDATE doc_asset SET \
                total_asset_cost = $2, value_after_depreciation = $3, \
                next_depreciation_date = $4, depreciation_method = $5, \
                frequency_of_depreciation = $6, total_number_of_depreciations = $7, \
                is_fully_depreciated = FALSE, status = 'Submitted', modified = NOW() \
             WHERE name = $1",
        )
        .bind(name)
        .bind(cost)
        .bind(cost - opening_accumulated)
        .bind(first_date)
        .bind(&method)
        .bind(frequency)
        .bind(periods)
        .execute(&mut *conn)
        .await?;
        let _ = row.try_get::<Option<String>, _>("cost_center")?;
    } else {
        sqlx::query(
            "UPDATE doc_asset SET total_asset_cost = $2, value_after_depreciation = $3, \
                    status = 'Submitted', modified = NOW() WHERE name = $1",
        )
        .bind(name)
        .bind(cost)
        .bind(cost - opening_accumulated)
        .execute(&mut *conn)
        .await?;
    }
    let _ = asset_category;
    Ok(PostingCounts::default())
}

async fn submit_asset_movement(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<PostingCounts, ServerError> {
    let rows = sqlx::query(
        "SELECT name, asset, source_location, target_location, from_employee, to_employee \
         FROM doc_asset_movement_item \
         WHERE parent = $1 AND parentfield = 'assets' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if rows.is_empty() {
        return Err(validation(
            "Asset Movement harus memiliki minimal satu aset",
        ));
    }
    for row in rows {
        let asset = nonempty(row.try_get("asset")?)
            .ok_or_else(|| validation("baris Asset Movement wajib memiliki asset"))?;
        let target_location = nonempty(row.try_get("target_location")?);
        let to_employee = nonempty(row.try_get("to_employee")?);
        let updated = sqlx::query(
            "UPDATE doc_asset SET \
                location = COALESCE($2, location), \
                custodian = COALESCE($3, custodian), \
                modified = NOW() \
             WHERE name = $1 AND company = $4",
        )
        .bind(&asset)
        .bind(&target_location)
        .bind(&to_employee)
        .bind(company)
        .execute(&mut *conn)
        .await?;
        if updated.rows_affected() == 0 {
            return Err(ServerError::NotFound(format!(
                "Asset '{asset}' tidak ditemukan pada company '{company}'"
            )));
        }
    }
    Ok(PostingCounts::default())
}

async fn cancel_asset_movement_effects(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<(), ServerError> {
    let rows = sqlx::query(
        "SELECT asset, source_location, from_employee FROM doc_asset_movement_item \
         WHERE parent = $1 AND parentfield = 'assets' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    for row in rows {
        let asset = nonempty(row.try_get("asset")?).unwrap_or_default();
        let source_location = nonempty(row.try_get("source_location")?);
        let from_employee = nonempty(row.try_get("from_employee")?);
        sqlx::query(
            "UPDATE doc_asset SET location = COALESCE($2, location), \
                    custodian = COALESCE($3, custodian), modified = NOW() \
             WHERE name = $1 AND company = $4",
        )
        .bind(&asset)
        .bind(&source_location)
        .bind(&from_employee)
        .bind(company)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

async fn submit_asset_value_adjustment(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let row = sqlx::query(
        "SELECT asset, date, current_asset_value, new_asset_value, difference_account, \
                cost_center, finance_book \
         FROM doc_asset_value_adjustment WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| {
        ServerError::NotFound(format!("Asset Value Adjustment '{name}' tidak ditemukan"))
    })?;
    let asset = nonempty(row.try_get("asset")?)
        .ok_or_else(|| validation("asset Asset Value Adjustment wajib diisi"))?;
    let current_value: Decimal = row.try_get("current_asset_value")?;
    let new_value: Decimal = row.try_get("new_asset_value")?;
    let difference = new_value - current_value;
    if difference.is_zero() {
        return Err(validation("selisih nilai aset tidak boleh nol"));
    }
    let difference_account = nonempty(row.try_get("difference_account")?)
        .ok_or_else(|| validation("difference_account Asset Value Adjustment wajib diisi"))?;
    let cost_center = nonempty(row.try_get("cost_center")?);
    let asset_row = sqlx::query(
        "SELECT asset_category FROM doc_asset WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(&asset)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Asset '{asset}' tidak ditemukan")))?;
    let asset_category = nonempty(asset_row.try_get("asset_category")?);
    let accounts =
        resolve_asset_accounts(&mut *conn, ctx, company, asset_category.as_deref()).await?;
    let fixed_account = accounts.fixed_asset.ok_or_else(|| {
        validation(format!(
            "akun aset tetap belum dikonfigurasi untuk company '{company}'"
        ))
    })?;
    let lines = if difference > Decimal::ZERO {
        vec![
            je_line(
                fixed_account.clone(),
                difference,
                Decimal::ZERO,
                None,
                cost_center.clone(),
                None,
                Some(format!("Penyesuaian nilai aset {asset}")),
            ),
            je_line(
                difference_account,
                Decimal::ZERO,
                difference,
                None,
                cost_center,
                None,
                Some(format!("Penyesuaian nilai aset {asset}")),
            ),
        ]
    } else {
        let magnitude = -difference;
        vec![
            je_line(
                difference_account,
                magnitude,
                Decimal::ZERO,
                None,
                cost_center.clone(),
                None,
                Some(format!("Penyesuaian nilai aset {asset}")),
            ),
            je_line(
                fixed_account,
                Decimal::ZERO,
                magnitude,
                None,
                cost_center,
                None,
                Some(format!("Penyesuaian nilai aset {asset}")),
            ),
        ]
    };
    let gl_entries = post_journal_entry(
        conn,
        ctx,
        name,
        posting_date,
        lines,
        Some(format!("Asset Value Adjustment {name}")),
    )
    .await?;
    sqlx::query(
        "UPDATE doc_asset SET \
            total_asset_cost = GREATEST(0, COALESCE(total_asset_cost, 0) + $2), \
            value_after_depreciation = $3, \
            value_adjustment_amount = COALESCE(value_adjustment_amount, 0) + $2, \
            modified = NOW() \
         WHERE name = $1",
    )
    .bind(&asset)
    .bind(difference)
    .bind(new_value)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE doc_asset_value_adjustment \
         SET asset_category = $2, difference_amount = $3, asset = $4, modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .bind(&asset_category)
    .bind(difference)
    .bind(&asset)
    .execute(&mut *conn)
    .await?;
    Ok(PostingCounts {
        gl_entries,
        ..PostingCounts::default()
    })
}

async fn revert_value_adjustment(conn: &mut PgConnection, name: &str) -> Result<(), ServerError> {
    let row = sqlx::query(
        "SELECT asset, current_asset_value, new_asset_value \
         FROM doc_asset_value_adjustment WHERE name = $1",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let asset = nonempty(row.try_get("asset")?).unwrap_or_default();
    let current_value: Decimal = row.try_get("current_asset_value")?;
    let new_value: Decimal = row.try_get("new_asset_value")?;
    let difference = new_value - current_value;
    sqlx::query(
        "UPDATE doc_asset SET \
            total_asset_cost = GREATEST(0, COALESCE(total_asset_cost, 0) - $2), \
            value_after_depreciation = $3, \
            value_adjustment_amount = GREATEST(0, COALESCE(value_adjustment_amount, 0) - $2), \
            modified = NOW() \
         WHERE name = $1",
    )
    .bind(&asset)
    .bind(difference)
    .bind(current_value)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

async fn submit_asset_capitalization(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let row = sqlx::query(
        "SELECT target_asset, finance_book, cost_center, project, target_fixed_asset_account \
         FROM doc_asset_capitalization WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| {
        ServerError::NotFound(format!("Asset Capitalization '{name}' tidak ditemukan"))
    })?;
    let target_asset = nonempty(row.try_get("target_asset")?)
        .ok_or_else(|| validation("target_asset Asset Capitalization wajib diisi"))?;
    let header_cost_center = nonempty(row.try_get("cost_center")?);
    let header_project = nonempty(row.try_get("project")?);
    let target_asset_row = sqlx::query(
        "SELECT asset_category FROM doc_asset WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(&target_asset)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| {
        ServerError::NotFound(format!("Asset target '{target_asset}' tidak ditemukan"))
    })?;
    let target_category = nonempty(target_asset_row.try_get("asset_category")?);
    let accounts =
        resolve_asset_accounts(&mut *conn, ctx, company, target_category.as_deref()).await?;
    let fixed_account = nonempty(row.try_get("target_fixed_asset_account")?)
        .or(accounts.fixed_asset)
        .ok_or_else(|| {
            validation(format!(
                "akun aset tetap belum dikonfigurasi untuk company '{company}'"
            ))
        })?;

    let mut credits: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut stock_lines = Vec::new();
    let mut stock_total = Decimal::ZERO;
    let stock_rows = sqlx::query(
        "SELECT name, item_code, warehouse, stock_qty, actual_qty, valuation_rate, amount, \
                cost_center \
         FROM doc_asset_capitalization_stock_item \
         WHERE parent = $1 AND parentfield = 'stock_items' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    for child in stock_rows {
        let item_code = nonempty(child.try_get("item_code")?).ok_or_else(|| {
            validation("baris stock item Asset Capitalization wajib memiliki item_code")
        })?;
        let warehouse = nonempty(child.try_get("warehouse")?)
            .ok_or_else(|| validation(format!("item '{item_code}' memerlukan gudang")))?;
        let stock_qty: Decimal = child.try_get("stock_qty")?;
        let actual_qty: Decimal = child.try_get("actual_qty")?;
        let qty = if stock_qty > Decimal::ZERO {
            stock_qty
        } else {
            actual_qty
        };
        if qty <= Decimal::ZERO {
            return Err(validation(format!(
                "kuantitas item '{item_code}' harus > 0"
            )));
        }
        let valuation_rate: Decimal = child.try_get("valuation_rate")?;
        let amount: Decimal = child.try_get("amount")?;
        let line_amount = if amount > Decimal::ZERO {
            amount
        } else {
            qty * valuation_rate
        };
        if line_amount <= Decimal::ZERO {
            return Err(validation(format!("nilai item '{item_code}' harus > 0")));
        }
        stock_total += line_amount;
        *credits
            .entry(ctx.gl.inventory_account.clone())
            .or_insert(Decimal::ZERO) += line_amount;
        let mut movement = StockMovementLine::new(&item_code, qty);
        movement.detail_no = Some(child.try_get("name")?);
        movement.source_warehouse = Some(warehouse);
        movement.cost_center =
            nonempty(child.try_get("cost_center")?).or_else(|| header_cost_center.clone());
        movement.project = header_project.clone();
        stock_lines.push(movement);
    }

    let mut asset_total = Decimal::ZERO;
    let asset_rows = sqlx::query(
        "SELECT name, asset, asset_value, current_asset_value, fixed_asset_account, cost_center, \
                project \
         FROM doc_asset_capitalization_asset_item \
         WHERE parent = $1 AND parentfield = 'asset_items' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    for child in asset_rows {
        let amount_value: Decimal = child.try_get("asset_value")?;
        let amount = if amount_value > Decimal::ZERO {
            amount_value
        } else {
            child.try_get::<Decimal, _>("current_asset_value")?
        };
        if amount <= Decimal::ZERO {
            continue;
        }
        let account = nonempty(child.try_get("fixed_asset_account")?)
            .unwrap_or_else(|| fixed_account.clone());
        asset_total += amount;
        *credits.entry(account).or_insert(Decimal::ZERO) += amount;
        let _ = child.try_get::<Option<String>, _>("asset")?;
        let _ = child.try_get::<Option<String>, _>("name")?;
    }

    let mut service_total = Decimal::ZERO;
    let service_rows = sqlx::query(
        "SELECT name, item_code, expense_account, qty, rate, amount, cost_center \
         FROM doc_asset_capitalization_service_item \
         WHERE parent = $1 AND parentfield = 'service_items' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    for child in service_rows {
        let qty: Decimal = child.try_get("qty")?;
        let rate: Decimal = child.try_get("rate")?;
        let amount: Decimal = child.try_get("amount")?;
        let line_amount = if amount > Decimal::ZERO {
            amount
        } else {
            qty * rate
        };
        if line_amount <= Decimal::ZERO {
            continue;
        }
        let account = nonempty(child.try_get("expense_account")?).ok_or_else(|| {
            validation("akun beban service item Asset Capitalization wajib diisi")
        })?;
        service_total += line_amount;
        *credits.entry(account).or_insert(Decimal::ZERO) += line_amount;
        let _ = child.try_get::<Option<String>, _>("item_code")?;
        let _ = child.try_get::<Option<String>, _>("cost_center")?;
    }

    let total_value = stock_total + asset_total + service_total;
    if total_value <= Decimal::ZERO {
        return Err(validation(
            "total nilai Asset Capitalization harus lebih besar dari 0",
        ));
    }
    let mut lines = vec![je_line(
        fixed_account,
        total_value,
        Decimal::ZERO,
        None,
        header_cost_center.clone(),
        header_project.clone(),
        Some(format!("Kapitalisasi aset {target_asset}")),
    )];
    for (account, amount) in credits {
        if amount > Decimal::ZERO {
            lines.push(je_line(
                account,
                Decimal::ZERO,
                amount,
                None,
                header_cost_center.clone(),
                header_project.clone(),
                Some(format!("Kapitalisasi aset {target_asset}")),
            ));
        }
    }
    let gl_entries = post_journal_entry(
        conn,
        ctx,
        name,
        posting_date,
        lines,
        Some(format!("Asset Capitalization {name}")),
    )
    .await?;
    let stock_ledger_entries =
        consume_stock(conn, company, posting_date, name, stock_lines, ctx).await?;
    sqlx::query(
        "UPDATE doc_asset_capitalization \
         SET stock_items_total = $2, asset_items_total = $3, service_items_total = $4, \
             total_value = $5, target_incoming_rate = $5, modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .bind(stock_total)
    .bind(asset_total)
    .bind(service_total)
    .bind(total_value)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE doc_asset SET \
            total_asset_cost = COALESCE(total_asset_cost, 0) + $2, \
            value_after_depreciation = COALESCE(value_after_depreciation, 0) + $2, \
            modified = NOW() \
         WHERE name = $1",
    )
    .bind(&target_asset)
    .bind(total_value)
    .execute(&mut *conn)
    .await?;
    Ok(PostingCounts {
        gl_entries,
        stock_ledger_entries,
        repost_queued: 0,
    })
}

async fn revert_capitalization(conn: &mut PgConnection, name: &str) -> Result<(), ServerError> {
    let row = sqlx::query(
        "SELECT target_asset, total_value FROM doc_asset_capitalization WHERE name = $1",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let target_asset = nonempty(row.try_get("target_asset")?).unwrap_or_default();
    let total_value: Decimal = row.try_get("total_value")?;
    sqlx::query(
        "UPDATE doc_asset SET \
            total_asset_cost = GREATEST(0, COALESCE(total_asset_cost, 0) - $2), \
            value_after_depreciation = GREATEST(0, COALESCE(value_after_depreciation, 0) - $2), \
            modified = NOW() \
         WHERE name = $1",
    )
    .bind(&target_asset)
    .bind(total_value)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

async fn submit_asset_repair(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let row = sqlx::query(
        "SELECT asset, repair_cost, consumed_items_cost, capitalize_repair_cost, \
                total_repair_cost, cost_center, project \
         FROM doc_asset_repair WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Asset Repair '{name}' tidak ditemukan")))?;
    let asset = nonempty(row.try_get("asset")?)
        .ok_or_else(|| validation("asset Asset Repair wajib diisi"))?;
    let repair_cost: Decimal = row.try_get("repair_cost")?;
    let consumed_cost_field: Decimal = row.try_get("consumed_items_cost")?;
    let capitalize: bool = row.try_get("capitalize_repair_cost")?;
    let total_repair_cost: Decimal = row.try_get("total_repair_cost")?;
    let cost_center = nonempty(row.try_get("cost_center")?);
    let project = nonempty(row.try_get("project")?);

    let asset_row = sqlx::query(
        "SELECT asset_category FROM doc_asset WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(&asset)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Asset '{asset}' tidak ditemukan")))?;
    let asset_category = nonempty(asset_row.try_get("asset_category")?);
    let accounts =
        resolve_asset_accounts(&mut *conn, ctx, company, asset_category.as_deref()).await?;

    let mut stock_lines = Vec::new();
    let mut stock_total = Decimal::ZERO;
    let stock_rows = sqlx::query(
        "SELECT name, item_code, warehouse, valuation_rate, consumed_quantity, total_value \
         FROM doc_asset_repair_consumed_item \
         WHERE parent = $1 AND parentfield = 'stock_items' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    for child in stock_rows {
        let item_code = nonempty(child.try_get("item_code")?).ok_or_else(|| {
            validation("baris consumed item Asset Repair wajib memiliki item_code")
        })?;
        let warehouse = nonempty(child.try_get("warehouse")?)
            .ok_or_else(|| validation(format!("item '{item_code}' memerlukan gudang")))?;
        let qty_raw: Option<String> = child.try_get("consumed_quantity")?;
        let qty = match qty_raw.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            Some(text) => Decimal::from_str(text)
                .map_err(|_| validation(format!("consumed_quantity '{text}' tidak valid")))?,
            None => Decimal::ZERO,
        };
        if qty <= Decimal::ZERO {
            return Err(validation(format!(
                "kuantitas item '{item_code}' harus > 0"
            )));
        }
        let valuation_rate: Decimal = child.try_get("valuation_rate")?;
        let total_value: Decimal = child.try_get("total_value")?;
        let line_amount = if total_value > Decimal::ZERO {
            total_value
        } else {
            qty * valuation_rate
        };
        if line_amount <= Decimal::ZERO {
            return Err(validation(format!("nilai item '{item_code}' harus > 0")));
        }
        stock_total += line_amount;
        let mut movement = StockMovementLine::new(&item_code, qty);
        movement.detail_no = Some(child.try_get("name")?);
        movement.source_warehouse = Some(warehouse);
        movement.cost_center = cost_center.clone();
        movement.project = project.clone();
        stock_lines.push(movement);
    }

    let invoice_rows = sqlx::query(
        "SELECT expense_account, repair_cost FROM doc_asset_repair_purchase_invoice \
         WHERE parent = $1 AND parentfield = 'invoices' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let mut invoice_total = Decimal::ZERO;
    let mut first_invoice_expense: Option<String> = None;
    for child in invoice_rows {
        let cost: Decimal = child.try_get("repair_cost")?;
        if cost > Decimal::ZERO {
            invoice_total += cost;
            if first_invoice_expense.is_none() {
                first_invoice_expense = nonempty(child.try_get("expense_account")?);
            }
        }
    }
    let stock_portion = if stock_total > Decimal::ZERO {
        stock_total
    } else {
        consumed_cost_field.max(Decimal::ZERO)
    };
    let total = if total_repair_cost > Decimal::ZERO {
        total_repair_cost
    } else {
        repair_cost.max(Decimal::ZERO) + stock_portion + invoice_total
    };
    if total <= Decimal::ZERO {
        return Err(validation(
            "total biaya Asset Repair harus lebih besar dari 0",
        ));
    }
    let debit_account = if capitalize {
        accounts.fixed_asset.clone().ok_or_else(|| {
            validation(format!(
                "akun aset tetap belum dikonfigurasi untuk company '{company}'"
            ))
        })?
    } else if let Some(account) = first_invoice_expense {
        account
    } else {
        let default_expense: Option<String> =
            sqlx::query_scalar("SELECT default_expense_account FROM doc_company WHERE name = $1")
                .bind(company)
                .fetch_optional(&mut *conn)
                .await?
                .flatten()
                .and_then(|value: String| nonempty(Some(value)));
        default_expense
            .or_else(|| find_account_kind(ctx, LedgerAccountKind::Expense))
            .ok_or_else(|| {
                validation(format!(
                    "akun beban Asset Repair belum dikonfigurasi untuk company '{company}'"
                ))
            })?
    };
    let mut lines = vec![je_line(
        debit_account,
        total,
        Decimal::ZERO,
        None,
        cost_center.clone(),
        project.clone(),
        Some(format!("Perbaikan aset {asset}")),
    )];
    let mut remaining_credit = total;
    if stock_portion > Decimal::ZERO {
        let credit = stock_portion.min(remaining_credit);
        lines.push(je_line(
            ctx.gl.inventory_account.clone(),
            Decimal::ZERO,
            credit,
            None,
            cost_center.clone(),
            project.clone(),
            Some(format!("Konsumsi stok perbaikan aset {asset}")),
        ));
        remaining_credit -= credit;
    }
    if remaining_credit > Decimal::ZERO {
        let default_payable: Option<String> =
            sqlx::query_scalar("SELECT default_payable_account FROM doc_company WHERE name = $1")
                .bind(company)
                .fetch_optional(&mut *conn)
                .await?
                .flatten()
                .and_then(|value: String| nonempty(Some(value)));
        let payable = default_payable
            .or_else(|| find_account_kind(ctx, LedgerAccountKind::Payable))
            .ok_or_else(|| {
                validation(format!(
                    "akun hutang Asset Repair belum dikonfigurasi untuk company '{company}'"
                ))
            })?;
        let mut payable_line = je_line(
            payable,
            Decimal::ZERO,
            remaining_credit,
            None,
            cost_center,
            project,
            Some(format!("Biaya perbaikan aset {asset}")),
        );
        payable_line.party_type = Some("Supplier".to_owned());
        payable_line.party = Some("Supplier Umum".to_owned());
        lines.push(payable_line);
    }
    let gl_entries = post_journal_entry(
        conn,
        ctx,
        name,
        posting_date,
        lines,
        Some(format!("Asset Repair {name}")),
    )
    .await?;
    let stock_ledger_entries =
        consume_stock(conn, company, posting_date, name, stock_lines, ctx).await?;
    if capitalize {
        sqlx::query(
            "UPDATE doc_asset SET \
                total_asset_cost = COALESCE(total_asset_cost, 0) + $2, \
                value_after_depreciation = COALESCE(value_after_depreciation, 0) + $2, \
                modified = NOW() \
             WHERE name = $1",
        )
        .bind(&asset)
        .bind(total)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(
        "UPDATE doc_asset_repair SET \
            repair_cost = COALESCE(repair_cost, 0) + $2, \
            consumed_items_cost = $3, total_repair_cost = $4, \
            asset_value_updated = $5, modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .bind(invoice_total + repair_cost.max(Decimal::ZERO))
    .bind(stock_portion)
    .bind(total)
    .bind(capitalize)
    .execute(&mut *conn)
    .await?;
    Ok(PostingCounts {
        gl_entries,
        stock_ledger_entries,
        repost_queued: 0,
    })
}

async fn revert_repair(conn: &mut PgConnection, name: &str) -> Result<(), ServerError> {
    let row = sqlx::query(
        "SELECT asset, total_repair_cost, capitalize_repair_cost, asset_value_updated \
         FROM doc_asset_repair WHERE name = $1",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?;
    let asset = nonempty(row.try_get("asset")?).unwrap_or_default();
    let total: Decimal = row.try_get("total_repair_cost")?;
    let capitalize: bool = row.try_get("capitalize_repair_cost")?;
    let updated: bool = row.try_get("asset_value_updated")?;
    if capitalize && updated {
        sqlx::query(
            "UPDATE doc_asset SET \
                total_asset_cost = GREATEST(0, COALESCE(total_asset_cost, 0) - $2), \
                value_after_depreciation = GREATEST(0, COALESCE(value_after_depreciation, 0) - $2), \
                modified = NOW() \
             WHERE name = $1",
        )
        .bind(&asset)
        .bind(total)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(
        "UPDATE doc_asset_repair SET asset_value_updated = FALSE, modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Scheduled job handler: posts all due `doc_depreciation_schedule` rows to `doc_gl_entry`.
pub(crate) async fn post_due_depreciation_entries(
    conn: &mut PgConnection,
) -> Result<String, ServerError> {
    let today = Utc::now().date_naive();
    let assets = sqlx::query(
        "SELECT name, company, asset_category, value_after_depreciation \
         FROM doc_asset \
         WHERE docstatus = 1 AND COALESCE(calculate_depreciation, FALSE) = TRUE \
           AND COALESCE(is_fully_depreciated, FALSE) = FALSE \
           AND next_depreciation_date IS NOT NULL AND next_depreciation_date <= $1 \
         ORDER BY name FOR UPDATE",
    )
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;
    let mut posted_total = 0_u64;
    for asset in assets {
        let asset_name: String = asset.try_get("name")?;
        let company: Option<String> = asset.try_get("company")?;
        let Some(company) = company.filter(|c| !c.trim().is_empty()) else {
            continue;
        };
        let asset_category = nonempty(asset.try_get("asset_category")?);
        let ctx =
            load_ledger_context(&mut *conn, &company, today, &system_principal(&company)).await?;
        let accounts =
            resolve_asset_accounts(&mut *conn, &ctx, &company, asset_category.as_deref()).await?;
        let depreciation_account = accounts.depreciation_expense.ok_or_else(|| {
            validation(format!(
                "akun beban penyusutan belum dikonfigurasi untuk company '{company}'"
            ))
        })?;
        let accumulated_account = accounts.accumulated_depreciation.ok_or_else(|| {
            validation(format!(
                "akun akumulasi penyusutan belum dikonfigurasi untuk company '{company}'"
            ))
        })?;
        let schedule_rows = sqlx::query(
            "SELECT d.name, d.schedule_date, d.depreciation_amount \
             FROM doc_depreciation_schedule d \
             JOIN doc_asset_depreciation_schedule s ON s.name = d.parent \
             WHERE s.asset = $1 AND d.journal_entry IS NULL AND d.schedule_date <= $2 \
             ORDER BY d.schedule_date, d.idx, d.name \
             FOR UPDATE OF d",
        )
        .bind(&asset_name)
        .bind(today)
        .fetch_all(&mut *conn)
        .await?;
        let mut asset_value: Decimal = asset.try_get("value_after_depreciation")?;
        for schedule in schedule_rows {
            let row_name: String = schedule.try_get("name")?;
            let schedule_date: NaiveDate = schedule.try_get("schedule_date")?;
            let amount: Decimal = schedule.try_get("depreciation_amount")?;
            if amount <= Decimal::ZERO {
                sqlx::query(
                    "UPDATE doc_depreciation_schedule SET journal_entry = 'ZERO' WHERE name = $1",
                )
                .bind(&row_name)
                .execute(&mut *conn)
                .await?;
                continue;
            }
            let voucher_no: String = format!("DEP-{row_name}").chars().take(140).collect();
            let lines = vec![
                je_line(
                    depreciation_account.clone(),
                    amount,
                    Decimal::ZERO,
                    None,
                    None,
                    None,
                    Some(format!("Penyusutan aset {asset_name}")),
                ),
                je_line(
                    accumulated_account.clone(),
                    Decimal::ZERO,
                    amount,
                    None,
                    None,
                    None,
                    Some(format!("Penyusutan aset {asset_name}")),
                ),
            ];
            let voucher = JournalEntryVoucher {
                voucher_no: voucher_no.clone(),
                voucher_subtype: Some("Depreciation".to_owned()),
                posting_date: schedule_date.min(today),
                transaction_date: None,
                due_date: None,
                lines,
                finance_book: None,
                is_opening: false,
                remarks: Some(format!("Penyusutan aset {asset_name}")),
            };
            let plan = LedgerEngine
                .plan_submit(&LedgerVoucherInput::JournalEntry(voucher), &ctx.ledger)
                .map_err(ledger_error)?;
            let prefix: String = format!("DEP-{row_name}").chars().take(100).collect();
            for (index, entry) in plan.gl_entries.iter().enumerate() {
                insert_gl_entry(&mut *conn, &prefix, index, entry).await?;
            }
            sqlx::query(
                "UPDATE doc_depreciation_schedule SET journal_entry = $2, modified = NOW() \
                 WHERE name = $1",
            )
            .bind(&row_name)
            .bind(&voucher_no)
            .execute(&mut *conn)
            .await?;
            asset_value = (asset_value - amount).max(Decimal::ZERO);
            posted_total += 1;
        }
        let next_date: Option<NaiveDate> = sqlx::query_scalar(
            "SELECT MIN(d.schedule_date) \
             FROM doc_depreciation_schedule d \
             JOIN doc_asset_depreciation_schedule s ON s.name = d.parent \
             WHERE s.asset = $1 AND d.journal_entry IS NULL",
        )
        .bind(&asset_name)
        .fetch_one(&mut *conn)
        .await?;
        let fully_depreciated = next_date.is_none();
        let status = if fully_depreciated {
            "Fully Depreciated"
        } else {
            "Partially Depreciated"
        };
        sqlx::query(
            "UPDATE doc_asset SET \
                value_after_depreciation = $2, next_depreciation_date = $3, \
                is_fully_depreciated = $4, status = $5, modified = NOW() \
             WHERE name = $1",
        )
        .bind(&asset_name)
        .bind(asset_value)
        .bind(next_date)
        .bind(fully_depreciated)
        .bind(status)
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "UPDATE doc_asset_depreciation_schedule SET \
                value_after_depreciation = $2, modified = NOW() \
             WHERE asset = $1",
        )
        .bind(&asset_name)
        .bind(asset_value)
        .execute(&mut *conn)
        .await?;
    }
    Ok(format!("depreciation: {posted_total} jadwal diposting"))
}
