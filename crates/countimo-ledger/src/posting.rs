use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::error::LedgerError;
use crate::types::{
    AccountReportType, BankTransactionReconcileVoucher, EntrySide, ExistingGlEntry,
    ExistingPaymentLedgerEntry, InvoiceTaxChargeLine, JournalEntryVoucher, LedgerAccountMeta,
    LedgerCancelPlan, LedgerContext, LedgerPostingPlan, LedgerVoucherInput, PartyLedgerAccountType,
    PaymentEntryVoucher, PaymentReconciliationVoucher, PaymentType, PeriodClosingVoucherInput,
    PlannedGlEntry, PlannedPaymentLedgerEntry, PosInvoiceVoucher, PosPaymentModeLine,
    PurchaseInvoiceVoucher, RepostLedgerVoucher, RepostReference, SalesInvoiceLine, TaxAddDeduct,
    TaxChargeType, UnreconcilePaymentVoucher, YesNoFlag,
};

pub(crate) fn normalize_zero(value: Decimal) -> Decimal {
    if value.is_zero() {
        Decimal::ZERO
    } else {
        value
    }
}

pub(crate) fn quantize_dp(value: Decimal, dp: u32) -> Decimal {
    let clamped = dp.min(9);
    normalize_zero(value.round_dp_with_strategy(clamped, RoundingStrategy::MidpointAwayFromZero))
}

pub(crate) fn checked_add(a: Decimal, b: Decimal, ctx: &str) -> Result<Decimal, LedgerError> {
    a.checked_add(b)
        .map(normalize_zero)
        .ok_or_else(|| LedgerError::DecimalOverflow(format!("penjumlahan pada {ctx}")))
}

pub(crate) fn checked_sub(a: Decimal, b: Decimal, ctx: &str) -> Result<Decimal, LedgerError> {
    a.checked_sub(b)
        .map(normalize_zero)
        .ok_or_else(|| LedgerError::DecimalOverflow(format!("pengurangan pada {ctx}")))
}

pub(crate) fn checked_mul(a: Decimal, b: Decimal, ctx: &str) -> Result<Decimal, LedgerError> {
    a.checked_mul(b)
        .map(normalize_zero)
        .ok_or_else(|| LedgerError::DecimalOverflow(format!("perkalian pada {ctx}")))
}

pub(crate) fn checked_div(a: Decimal, b: Decimal, ctx: &str) -> Result<Decimal, LedgerError> {
    if b.is_zero() {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "pembagian dengan nol pada {ctx}"
        )));
    }
    a.checked_div(b)
        .map(normalize_zero)
        .ok_or_else(|| LedgerError::DecimalOverflow(format!("pembagian pada {ctx}")))
}

fn require_non_empty<'a>(raw: &'a str, field: &str) -> Result<&'a str, LedgerError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "{field} tidak boleh kosong"
        )));
    }
    Ok(trimmed)
}

fn validate_frozen_period(posting_date: NaiveDate, ctx: &LedgerContext) -> Result<(), LedgerError> {
    if let Some(frozen_till) = ctx.accounts_frozen_till_date
        && posting_date <= frozen_till
        && !ctx.frozen_accounts_modifier_allowed
    {
        return Err(LedgerError::FrozenPeriodViolation {
            posting_date,
            frozen_till_date: frozen_till,
        });
    }
    Ok(())
}

fn resolve_postable_account<'a>(
    account_name: &str,
    ctx: &'a LedgerContext,
) -> Result<&'a LedgerAccountMeta, LedgerError> {
    let key = account_name.trim();
    let meta = ctx
        .accounts
        .get(key)
        .ok_or_else(|| LedgerError::AccountNotFound {
            account: key.to_owned(),
        })?;

    if meta.company != ctx.company {
        return Err(LedgerError::CompanyMismatch {
            expected: ctx.company.clone(),
            found: meta.company.clone(),
            context: format!("akun '{}'", meta.name),
        });
    }
    if meta.is_group {
        return Err(LedgerError::GroupAccountPosting {
            account: meta.name.clone(),
        });
    }
    if meta.disabled {
        return Err(LedgerError::DisabledAccountPosting {
            account: meta.name.clone(),
        });
    }
    if meta.freeze_account && !ctx.frozen_accounts_modifier_allowed {
        return Err(LedgerError::FrozenAccountPosting {
            account: meta.name.clone(),
        });
    }
    Ok(meta)
}

struct GlRowDraft {
    posting_date: NaiveDate,
    transaction_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    account: String,
    against: Option<String>,
    party_type: Option<String>,
    party: Option<String>,
    voucher_type: String,
    voucher_no: String,
    voucher_subtype: Option<String>,
    voucher_detail_no: Option<String>,
    against_voucher_type: Option<String>,
    against_voucher: Option<String>,
    transaction_currency: String,
    transaction_exchange_rate: Decimal,
    debit_base: Decimal,
    credit_base: Decimal,
    debit_acct: Decimal,
    credit_acct: Decimal,
    debit_trx: Decimal,
    credit_trx: Decimal,
    cost_center: Option<String>,
    project: Option<String>,
    finance_book: Option<String>,
    is_opening: YesNoFlag,
    is_advance: YesNoFlag,
    remarks: Option<String>,
}

fn build_validated_gl_entry(
    draft: GlRowDraft,
    ctx: &LedgerContext,
) -> Result<Option<PlannedGlEntry>, LedgerError> {
    let meta = resolve_postable_account(&draft.account, ctx)?;

    if draft.debit_base < Decimal::ZERO
        || draft.credit_base < Decimal::ZERO
        || draft.debit_acct < Decimal::ZERO
        || draft.credit_acct < Decimal::ZERO
        || draft.debit_trx < Decimal::ZERO
        || draft.credit_trx < Decimal::ZERO
    {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "nilai debit/kredit pada akun '{}' tidak boleh negatif",
            meta.name
        )));
    }
    if draft.debit_base > Decimal::ZERO && draft.credit_base > Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "baris GL pada akun '{}' tidak boleh memiliki debit dan kredit sekaligus",
            meta.name
        )));
    }

    if draft.debit_base.is_zero()
        && draft.credit_base.is_zero()
        && draft.debit_acct.is_zero()
        && draft.credit_acct.is_zero()
        && draft.debit_trx.is_zero()
        && draft.credit_trx.is_zero()
    {
        return Ok(None);
    }

    let party_type_clean = draft
        .party_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let party_clean = draft
        .party
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    if let Some(party_ledger_kind) = meta.kind.party_ledger_type()
        && (party_type_clean.is_none() || party_clean.is_none())
    {
        return Err(LedgerError::MissingPartyForReceivablePayable {
            account: meta.name.clone(),
            account_type: party_ledger_kind.to_string(),
        });
    }

    Ok(Some(PlannedGlEntry {
        posting_date: draft.posting_date,
        transaction_date: draft.transaction_date,
        fiscal_year: ctx.fiscal_year.clone(),
        due_date: draft.due_date,
        company: ctx.company.clone(),
        account: meta.name.clone(),
        account_currency: meta.account_currency.clone(),
        against: draft.against,
        party_type: party_type_clean,
        party: party_clean,
        voucher_type: draft.voucher_type,
        voucher_no: draft.voucher_no,
        voucher_subtype: draft.voucher_subtype,
        voucher_detail_no: draft.voucher_detail_no,
        against_voucher_type: draft.against_voucher_type,
        against_voucher: draft.against_voucher,
        transaction_currency: draft.transaction_currency,
        transaction_exchange_rate: quantize_dp(draft.transaction_exchange_rate, 9),
        reporting_currency_exchange_rate: Decimal::ONE,
        debit: quantize_dp(draft.debit_base, 9),
        credit: quantize_dp(draft.credit_base, 9),
        debit_in_account_currency: quantize_dp(draft.debit_acct, 9),
        credit_in_account_currency: quantize_dp(draft.credit_acct, 9),
        debit_in_transaction_currency: quantize_dp(draft.debit_trx, 9),
        credit_in_transaction_currency: quantize_dp(draft.credit_trx, 9),
        debit_in_reporting_currency: quantize_dp(draft.debit_base, 9),
        credit_in_reporting_currency: quantize_dp(draft.credit_base, 9),
        cost_center: draft.cost_center,
        project: draft.project,
        finance_book: draft.finance_book,
        is_opening: draft.is_opening,
        is_advance: draft.is_advance,
        is_cancelled: false,
        remarks: draft.remarks,
    }))
}

fn account_currency_amount_for_trx(
    meta: &LedgerAccountMeta,
    amount_base: Decimal,
    amount_trx: Decimal,
    trx_currency: &str,
    ctx: &LedgerContext,
) -> Result<Decimal, LedgerError> {
    if meta
        .account_currency
        .eq_ignore_ascii_case(&ctx.base_currency)
    {
        Ok(amount_base)
    } else if meta.account_currency.eq_ignore_ascii_case(trx_currency) {
        Ok(amount_trx)
    } else {
        Err(LedgerError::InvalidVoucherInput(format!(
            "mata uang akun '{}' ({}) tidak cocok dengan mata uang dasar ({}) maupun transaksi ({})",
            meta.name, meta.account_currency, ctx.base_currency, trx_currency
        )))
    }
}

/// Recomputed tax amounts for one tax charge row in transaction currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComputedTaxRow {
    pub tax_amount_trx: Decimal,
    pub signed_tax_trx: Decimal,
}

/// Authoritative net lines, tax rows, and grand total derived from raw invoice items and taxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputedInvoiceSchedule {
    /// Post-discount (or pre-global-discount when `discount_account` is used) net per line in trx currency.
    pub line_posting_trx: Vec<Decimal>,
    /// Separate global discount amount to post to `discount_account` in trx currency (`0` when `discount_account.is_none()`).
    pub separate_discount_trx: Decimal,
    /// Computed tax amounts per tax row in trx currency.
    pub taxes: Vec<ComputedTaxRow>,
    /// Exact grand total in trx currency (`>= 0`).
    pub grand_total_trx: Decimal,
}

pub fn compute_invoice_schedule(
    raw_lines: &[(Decimal, Decimal, Decimal)], // (qty, rate_trx, line_discount_trx)
    global_discount_trx: Decimal,
    has_discount_account: bool,
    tax_lines: &[InvoiceTaxChargeLine],
    is_return: bool,
    dp: u32,
) -> Result<ComputedInvoiceSchedule, LedgerError> {
    if raw_lines.is_empty() {
        return Err(LedgerError::InvalidVoucherInput(
            "faktur wajib memiliki minimal satu baris item".to_owned(),
        ));
    }
    if global_discount_trx < Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(
            "diskon global tidak boleh negatif".to_owned(),
        ));
    }

    let mut after_line_disc = Vec::with_capacity(raw_lines.len());
    let mut subtotal_after_line_disc = Decimal::ZERO;

    for (idx, &(qty, rate_trx, line_disc_trx)) in raw_lines.iter().enumerate() {
        let qty_mag = if is_return {
            if qty.is_zero() {
                return Err(LedgerError::InvalidVoucherInput(format!(
                    "baris {}: kuantitas retur tidak boleh 0",
                    idx + 1
                )));
            }
            qty.abs()
        } else {
            if qty <= Decimal::ZERO {
                return Err(LedgerError::InvalidVoucherInput(format!(
                    "baris {}: kuantitas harus lebih besar dari 0",
                    idx + 1
                )));
            }
            qty
        };

        if rate_trx < Decimal::ZERO {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: harga satuan tidak boleh negatif",
                idx + 1
            )));
        }
        if line_disc_trx < Decimal::ZERO {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: diskon baris tidak boleh negatif",
                idx + 1
            )));
        }

        let gross = quantize_dp(checked_mul(qty_mag, rate_trx, "qty * rate")?, dp);
        if line_disc_trx > gross {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: diskon baris ({line_disc_trx}) melebihi nilai kotor ({gross})",
                idx + 1
            )));
        }
        let net_line = checked_sub(gross, quantize_dp(line_disc_trx, dp), "gross - line_disc")?;
        subtotal_after_line_disc = checked_add(
            subtotal_after_line_disc,
            net_line,
            "subtotal_after_line_disc",
        )?;
        after_line_disc.push(net_line);
    }

    let global_disc_q = quantize_dp(global_discount_trx, dp);
    if global_disc_q > subtotal_after_line_disc {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "diskon global ({global_disc_q}) melebihi subtotal item ({subtotal_after_line_disc})"
        )));
    }

    // Distribute global discount proportionally across lines to obtain effective print prices.
    let mut global_disc_alloc = vec![Decimal::ZERO; after_line_disc.len()];
    if global_disc_q > Decimal::ZERO && subtotal_after_line_disc > Decimal::ZERO {
        let mut allocated_sum = Decimal::ZERO;
        let mut largest_idx = 0usize;
        for (i, &amt) in after_line_disc.iter().enumerate() {
            if amt > after_line_disc[largest_idx] {
                largest_idx = i;
            }
            let share = quantize_dp(
                checked_div(
                    checked_mul(global_disc_q, amt, "global_disc * line")?,
                    subtotal_after_line_disc,
                    "global_disc / subtotal",
                )?,
                dp,
            );
            global_disc_alloc[i] = share;
            allocated_sum = checked_add(allocated_sum, share, "allocated_sum")?;
        }
        let diff = checked_sub(global_disc_q, allocated_sum, "global_disc residual")?;
        global_disc_alloc[largest_idx] = checked_add(
            global_disc_alloc[largest_idx],
            diff,
            "global_disc residual adjust",
        )?;
    }

    let mut effective_print_lines = Vec::with_capacity(after_line_disc.len());
    let mut total_effective_print = Decimal::ZERO;
    for (amt, disc) in after_line_disc.iter().zip(global_disc_alloc.iter()) {
        let eff = checked_sub(*amt, *disc, "effective_print_line")?;
        if eff < Decimal::ZERO {
            return Err(LedgerError::InvalidVoucherInput(
                "alokasi diskon menghasilkan nilai baris negatif".to_owned(),
            ));
        }
        effective_print_lines.push(eff);
        total_effective_print = checked_add(total_effective_print, eff, "total_effective_print")?;
    }

    // Step 1: Validate tax chain & compute inclusive multiplier factors relative to net base = 1.
    let hundred = Decimal::from(100);
    let mut is_inclusive_row = vec![false; tax_lines.len()];
    let mut incl_factors = vec![Decimal::ZERO; tax_lines.len()];

    for (idx, tax) in tax_lines.iter().enumerate() {
        let sign = match tax.add_deduct {
            TaxAddDeduct::Add => Decimal::ONE,
            TaxAddDeduct::Deduct => -Decimal::ONE,
        };
        match tax.charge_type {
            TaxChargeType::Actual { amount_trx } => {
                if amount_trx < Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "pajak baris {}: nominal Actual tidak boleh negatif",
                        idx + 1
                    )));
                }
            }
            TaxChargeType::OnNetTotal {
                rate_percent,
                included_in_print_rate,
            } => {
                if rate_percent < Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "pajak baris {}: tarif tidak boleh negatif",
                        idx + 1
                    )));
                }
                if included_in_print_rate {
                    is_inclusive_row[idx] = true;
                    let rate = checked_div(rate_percent, hundred, "rate / 100")?;
                    incl_factors[idx] = checked_mul(sign, rate, "sign * rate")?;
                }
            }
            TaxChargeType::OnPreviousRowAmount {
                row_index,
                rate_percent,
                included_in_print_rate,
            } => {
                if row_index >= idx {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "pajak baris {}: row_index ({row_index}) harus merujuk baris sebelumnya",
                        idx + 1
                    )));
                }
                if rate_percent < Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "pajak baris {}: tarif tidak boleh negatif",
                        idx + 1
                    )));
                }
                if included_in_print_rate {
                    if !is_inclusive_row[row_index] {
                        return Err(LedgerError::InvalidVoucherInput(format!(
                            "pajak inklusif baris {} tidak boleh merujuk pajak eksklusif baris {}",
                            idx + 1,
                            row_index + 1
                        )));
                    }
                    is_inclusive_row[idx] = true;
                    let rate = checked_div(rate_percent, hundred, "rate / 100")?;
                    let factor = checked_mul(rate, incl_factors[row_index].abs(), "chain amount")?;
                    incl_factors[idx] = checked_mul(sign, factor, "signed chain amount")?;
                }
            }
            TaxChargeType::OnPreviousRowTotal {
                row_index,
                rate_percent,
                included_in_print_rate,
            } => {
                if row_index >= idx {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "pajak baris {}: row_index ({row_index}) harus merujuk baris sebelumnya",
                        idx + 1
                    )));
                }
                if rate_percent < Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "pajak baris {}: tarif tidak boleh negatif",
                        idx + 1
                    )));
                }
                if included_in_print_rate {
                    if is_inclusive_row[..=row_index].iter().any(|&inc| !inc) {
                        return Err(LedgerError::InvalidVoucherInput(format!(
                            "pajak inklusif OnPreviousRowTotal baris {} tidak boleh didahului pajak eksklusif",
                            idx + 1
                        )));
                    }
                    is_inclusive_row[idx] = true;
                    let mut cum_factor = Decimal::ONE;
                    for &f in &incl_factors[..=row_index] {
                        cum_factor = checked_add(cum_factor, f, "cum_factor")?;
                    }
                    let rate = checked_div(rate_percent, hundred, "rate / 100")?;
                    let factor = checked_mul(rate, cum_factor, "chain total factor")?;
                    incl_factors[idx] = checked_mul(sign, factor, "signed chain total factor")?;
                }
            }
        }
    }

    let mut inclusive_divisor = Decimal::ONE;
    for &f in &incl_factors {
        inclusive_divisor = checked_add(inclusive_divisor, f, "inclusive_divisor")?;
    }
    if inclusive_divisor <= Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(
            "pembagi pajak inklusif tidak valid (<= 0)".to_owned(),
        ));
    }

    let has_any_inclusive = is_inclusive_row.iter().any(|&b| b);

    // Extract net per line from effective_print_lines.
    let mut net_lines = Vec::with_capacity(effective_print_lines.len());
    let mut net_total = Decimal::ZERO;
    for &eff in &effective_print_lines {
        let net = if has_any_inclusive {
            quantize_dp(checked_div(eff, inclusive_divisor, "eff / divisor")?, dp)
        } else {
            eff
        };
        net_lines.push(net);
        net_total = checked_add(net_total, net, "net_total")?;
    }

    // Compute inclusive taxes first against raw unrounded net base, then absorb any sub-penny
    // quantization difference onto the largest net line so `net_total + sum(incl_signed_tax) == total_effective_print`.
    let raw_net_total = if has_any_inclusive {
        checked_div(
            total_effective_print,
            inclusive_divisor,
            "total_eff / divisor",
        )?
    } else {
        net_total
    };

    let mut computed_taxes: Vec<ComputedTaxRow> = Vec::with_capacity(tax_lines.len());
    let mut sum_signed_inclusive_tax = Decimal::ZERO;

    // First pass for inclusive rows (if any), then adjust net_lines, then evaluate exclusive rows on exact net_total!
    if has_any_inclusive {
        let mut incl_amounts = vec![Decimal::ZERO; tax_lines.len()];
        for (idx, tax) in tax_lines.iter().enumerate() {
            if is_inclusive_row[idx] {
                let raw_signed = checked_mul(raw_net_total, incl_factors[idx], "raw_net * factor")?;
                let mag = quantize_dp(raw_signed.abs(), dp);
                let signed = match tax.add_deduct {
                    TaxAddDeduct::Add => mag,
                    TaxAddDeduct::Deduct => -mag,
                };
                incl_amounts[idx] = mag;
                sum_signed_inclusive_tax =
                    checked_add(sum_signed_inclusive_tax, signed, "sum_signed_incl_tax")?;
            }
        }
        let target_net_total = checked_sub(
            total_effective_print,
            sum_signed_inclusive_tax,
            "target_net_total",
        )?;
        let net_residual = checked_sub(target_net_total, net_total, "net_residual")?;
        if !net_residual.is_zero() {
            let mut largest_idx = 0usize;
            for (i, &val) in net_lines.iter().enumerate() {
                if val > net_lines[largest_idx] {
                    largest_idx = i;
                }
            }
            let adjusted = checked_add(net_lines[largest_idx], net_residual, "adjust net line")?;
            if adjusted < Decimal::ZERO {
                return Err(LedgerError::InvalidVoucherInput(
                    "penyesuaian pembulatan pajak inklusif menghasilkan nilai bersih negatif"
                        .to_owned(),
                ));
            }
            net_lines[largest_idx] = adjusted;
            net_total = target_net_total;
        }

        // Now evaluate all tax rows (reusing exact `incl_amounts` for inclusive rows and running cumulative totals for exclusive rows).
        let mut running_total = net_total;
        for (idx, tax) in tax_lines.iter().enumerate() {
            let mag = if is_inclusive_row[idx] {
                incl_amounts[idx]
            } else {
                compute_exclusive_tax_magnitude(
                    tax,
                    idx,
                    net_total,
                    &computed_taxes,
                    running_total,
                    hundred,
                    dp,
                )?
            };
            let signed = match tax.add_deduct {
                TaxAddDeduct::Add => mag,
                TaxAddDeduct::Deduct => -mag,
            };
            running_total = checked_add(running_total, signed, "running_total")?;
            computed_taxes.push(ComputedTaxRow {
                tax_amount_trx: mag,
                signed_tax_trx: signed,
            });
        }
    } else {
        let mut running_total = net_total;
        for (idx, tax) in tax_lines.iter().enumerate() {
            let mag = compute_exclusive_tax_magnitude(
                tax,
                idx,
                net_total,
                &computed_taxes,
                running_total,
                hundred,
                dp,
            )?;
            let signed = match tax.add_deduct {
                TaxAddDeduct::Add => mag,
                TaxAddDeduct::Deduct => -mag,
            };
            running_total = checked_add(running_total, signed, "running_total")?;
            computed_taxes.push(ComputedTaxRow {
                tax_amount_trx: mag,
                signed_tax_trx: signed,
            });
        }
    }

    let mut grand_total_trx = net_total;
    for row in &computed_taxes {
        grand_total_trx = checked_add(grand_total_trx, row.signed_tax_trx, "grand_total_trx")?;
    }
    if grand_total_trx < Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "grand total faktur tidak boleh negatif ({grand_total_trx})"
        )));
    }

    // If a separate discount_account is supplied, gross up line postings by the net-equivalent global discount
    // and emit `separate_discount_trx` so `sum(line_posting_trx) - separate_discount_trx == net_total` identically.
    let (line_posting_trx, separate_discount_trx) =
        if has_discount_account && global_disc_q > Decimal::ZERO {
            let mut grossed_lines = Vec::with_capacity(net_lines.len());
            let mut sum_disc_net = Decimal::ZERO;
            for (net, disc_alloc) in net_lines.iter().zip(global_disc_alloc.iter()) {
                let disc_net = if has_any_inclusive {
                    quantize_dp(
                        checked_div(*disc_alloc, inclusive_divisor, "disc_alloc / divisor")?,
                        dp,
                    )
                } else {
                    *disc_alloc
                };
                grossed_lines.push(checked_add(*net, disc_net, "grossed_line")?);
                sum_disc_net = checked_add(sum_disc_net, disc_net, "sum_disc_net")?;
            }
            (grossed_lines, sum_disc_net)
        } else {
            (net_lines, Decimal::ZERO)
        };

    Ok(ComputedInvoiceSchedule {
        line_posting_trx,
        separate_discount_trx,
        taxes: computed_taxes,
        grand_total_trx,
    })
}

/// Computes the authoritative grand total (transaction currency) for a sales/POS invoice from
/// its item lines and taxes. Callers that persist client-supplied totals (e.g. POS submit) use
/// this to derive the value the ledger will actually post.
pub fn invoice_grand_total(
    raw_lines: &[(Decimal, Decimal, Decimal)], // (qty, rate_trx, line_discount_trx)
    global_discount_trx: Decimal,
    has_discount_account: bool,
    tax_lines: &[InvoiceTaxChargeLine],
    is_return: bool,
    dp: u32,
) -> Result<Decimal, LedgerError> {
    compute_invoice_schedule(
        raw_lines,
        global_discount_trx,
        has_discount_account,
        tax_lines,
        is_return,
        dp,
    )
    .map(|schedule| schedule.grand_total_trx)
}

fn compute_exclusive_tax_magnitude(
    tax: &InvoiceTaxChargeLine,
    _idx: usize,
    net_total: Decimal,
    prior_taxes: &[ComputedTaxRow],
    running_total: Decimal,
    hundred: Decimal,
    dp: u32,
) -> Result<Decimal, LedgerError> {
    match tax.charge_type {
        TaxChargeType::Actual { amount_trx } => Ok(quantize_dp(amount_trx, dp)),
        TaxChargeType::OnNetTotal { rate_percent, .. } => {
            let rate = checked_div(rate_percent, hundred, "rate / 100")?;
            Ok(quantize_dp(checked_mul(net_total, rate, "net * rate")?, dp))
        }
        TaxChargeType::OnPreviousRowAmount {
            row_index,
            rate_percent,
            ..
        } => {
            let base = prior_taxes[row_index].tax_amount_trx;
            let rate = checked_div(rate_percent, hundred, "rate / 100")?;
            Ok(quantize_dp(
                checked_mul(base, rate, "prev_amount * rate")?,
                dp,
            ))
        }
        TaxChargeType::OnPreviousRowTotal {
            row_index,
            rate_percent,
            ..
        } => {
            let mut total_at_row = net_total;
            for prev in &prior_taxes[..=row_index] {
                total_at_row = checked_add(total_at_row, prev.signed_tax_trx, "total_at_row")?;
            }
            let _ = running_total;
            let base = total_at_row.max(Decimal::ZERO);
            let rate = checked_div(rate_percent, hundred, "rate / 100")?;
            Ok(quantize_dp(
                checked_mul(base, rate, "prev_total * rate")?,
                dp,
            ))
        }
    }
}

fn finalize_and_balance_plan(
    voucher_type: &str,
    voucher_no: &str,
    posting_date: NaiveDate,
    mut gl_entries: Vec<PlannedGlEntry>,
    payment_ledger_entries: Vec<PlannedPaymentLedgerEntry>,
    enforce_single_trx_currency: Option<&str>,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    if gl_entries.is_empty() && payment_ledger_entries.is_empty() {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "voucher {voucher_type} '{voucher_no}' tidak menghasilkan jurnal GL maupun Payment Ledger"
        )));
    }

    if let Some(trx_curr) = enforce_single_trx_currency {
        let mut sum_debit_trx = Decimal::ZERO;
        let mut sum_credit_trx = Decimal::ZERO;
        for row in &gl_entries {
            if row.transaction_currency.eq_ignore_ascii_case(trx_curr) {
                sum_debit_trx = checked_add(
                    sum_debit_trx,
                    row.debit_in_transaction_currency,
                    "sum_debit_trx",
                )?;
                sum_credit_trx = checked_add(
                    sum_credit_trx,
                    row.credit_in_transaction_currency,
                    "sum_credit_trx",
                )?;
            }
        }
        let diff_trx = checked_sub(sum_debit_trx, sum_credit_trx, "diff_trx")?;
        if !diff_trx.is_zero() {
            return Err(LedgerError::UnbalancedTransactionCurrency {
                voucher_type: voucher_type.to_owned(),
                voucher_no: voucher_no.to_owned(),
                currency: trx_curr.to_owned(),
                total_debit_trx: sum_debit_trx,
                total_credit_trx: sum_credit_trx,
                difference_trx: diff_trx,
            });
        }
    }

    let mut total_debit_base = Decimal::ZERO;
    let mut total_credit_base = Decimal::ZERO;
    for row in &gl_entries {
        total_debit_base = checked_add(total_debit_base, row.debit, "total_debit_base")?;
        total_credit_base = checked_add(total_credit_base, row.credit, "total_credit_base")?;
    }

    let diff_base = checked_sub(total_debit_base, total_credit_base, "diff_base")?;
    let tolerance = ctx.effective_round_off_tolerance();
    if tolerance < Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(
            "round_off_tolerance tidak boleh negatif".to_owned(),
        ));
    }

    let mut round_off_applied_base = Decimal::ZERO;
    if !diff_base.is_zero() {
        if diff_base.abs() > tolerance {
            return Err(LedgerError::UnbalancedVoucher {
                voucher_type: voucher_type.to_owned(),
                voucher_no: voucher_no.to_owned(),
                total_debit_base,
                total_credit_base,
                difference_base: diff_base,
                tolerance,
            });
        }

        let round_off_acc_name =
            ctx.round_off_account
                .as_deref()
                .ok_or(LedgerError::MissingRoundOffAccount {
                    residual_base: diff_base,
                    tolerance,
                })?;
        let round_meta = resolve_postable_account(round_off_acc_name, ctx)?;
        if !round_meta
            .account_currency
            .eq_ignore_ascii_case(&ctx.base_currency)
        {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "round_off_account '{}' harus bermata uang dasar ({})",
                round_meta.name, ctx.base_currency
            )));
        }

        let (ro_debit, ro_credit) = if diff_base < Decimal::ZERO {
            // Debit < Credit -> need extra Debit
            (diff_base.abs(), Decimal::ZERO)
        } else {
            // Debit > Credit -> need extra Credit
            (Decimal::ZERO, diff_base)
        };
        round_off_applied_base = checked_sub(ro_debit, ro_credit, "round_off_applied_base")?;

        let fallback_trx_currency = enforce_single_trx_currency
            .unwrap_or(&ctx.base_currency)
            .to_owned();
        let fallback_rate = gl_entries
            .first()
            .map(|g| g.transaction_exchange_rate)
            .unwrap_or(Decimal::ONE);
        let ro_trx_debit = if fallback_trx_currency.eq_ignore_ascii_case(&ctx.base_currency)
            && enforce_single_trx_currency.is_none()
        {
            ro_debit
        } else {
            Decimal::ZERO
        };
        let ro_trx_credit = if fallback_trx_currency.eq_ignore_ascii_case(&ctx.base_currency)
            && enforce_single_trx_currency.is_none()
        {
            ro_credit
        } else {
            Decimal::ZERO
        };

        if let Some(ro_entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date,
                transaction_date: gl_entries.first().and_then(|g| g.transaction_date),
                due_date: None,
                account: round_meta.name.clone(),
                against: None,
                party_type: None,
                party: None,
                voucher_type: voucher_type.to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: Some("Round Off".to_owned()),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: fallback_trx_currency,
                transaction_exchange_rate: fallback_rate,
                debit_base: ro_debit,
                credit_base: ro_credit,
                debit_acct: ro_debit,
                credit_acct: ro_credit,
                debit_trx: ro_trx_debit,
                credit_trx: ro_trx_credit,
                cost_center: ctx
                    .round_off_cost_center
                    .clone()
                    .or_else(|| gl_entries.first().and_then(|g| g.cost_center.clone())),
                project: None,
                finance_book: gl_entries.first().and_then(|g| g.finance_book.clone()),
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: Some("Pembulatan otomatis dalam batas toleransi".to_owned()),
            },
            ctx,
        )? {
            gl_entries.push(ro_entry);
        }
    }

    // Hard final invariant before returning `Ok`: `SUM(debit_base) == SUM(credit_base)` exact `Decimal::ZERO`.
    let mut final_debit = Decimal::ZERO;
    let mut final_credit = Decimal::ZERO;
    for row in &gl_entries {
        final_debit = checked_add(final_debit, row.debit, "final_debit")?;
        final_credit = checked_add(final_credit, row.credit, "final_credit")?;
    }
    let final_diff = checked_sub(final_debit, final_credit, "final_diff")?;
    if !final_diff.is_zero() {
        return Err(LedgerError::UnbalancedVoucher {
            voucher_type: voucher_type.to_owned(),
            voucher_no: voucher_no.to_owned(),
            total_debit_base: final_debit,
            total_credit_base: final_credit,
            difference_base: final_diff,
            tolerance,
        });
    }

    Ok(LedgerPostingPlan {
        voucher_type: voucher_type.to_owned(),
        voucher_no: voucher_no.to_owned(),
        posting_date,
        gl_entries,
        payment_ledger_entries,
        round_off_applied_base,
        total_debit_base: final_debit,
        total_credit_base: final_credit,
    })
}

#[allow(clippy::too_many_arguments)]
fn plan_sales_or_pos_invoice(
    voucher_type: &str,
    voucher_no: &str,
    posting_date: NaiveDate,
    transaction_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    customer: &str,
    debit_to_account: &str,
    currency: &str,
    conversion_rate: Decimal,
    is_return: bool,
    return_against: Option<&str>,
    is_pos: bool,
    pos_payments: &[PosPaymentModeLine],
    pos_change_amount_trx: Decimal,
    pos_change_account: Option<&str>,
    update_stock: bool,
    global_discount_trx: Decimal,
    discount_account: Option<&str>,
    lines: &[SalesInvoiceLine],
    taxes: &[InvoiceTaxChargeLine],
    cost_center: Option<&str>,
    project: Option<&str>,
    finance_book: Option<&str>,
    is_opening: bool,
    remarks: Option<&str>,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_no = require_non_empty(voucher_no, "voucher_no")?;
    let customer = require_non_empty(customer, "customer")?;
    let currency = require_non_empty(currency, "currency")?;
    if conversion_rate <= Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(
            "conversion_rate harus lebih besar dari 0".to_owned(),
        ));
    }
    if currency.eq_ignore_ascii_case(&ctx.base_currency) && conversion_rate != Decimal::ONE {
        return Err(LedgerError::InvalidVoucherInput(
            "conversion_rate untuk mata uang dasar harus bernilai 1".to_owned(),
        ));
    }

    let recv_meta = resolve_postable_account(debit_to_account, ctx)?;
    if recv_meta.kind.party_ledger_type() != Some(PartyLedgerAccountType::Receivable) {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "debit_to_account '{}' harus bertipe Receivable",
            recv_meta.name
        )));
    }

    let base_dp = ctx.clamped_base_precision();
    let trx_dp = if currency.eq_ignore_ascii_case(&ctx.base_currency) {
        base_dp
    } else {
        2
    };

    let raw_lines: Vec<(Decimal, Decimal, Decimal)> = lines
        .iter()
        .map(|l| (l.qty, l.rate_trx, l.line_discount_trx))
        .collect();
    let schedule = compute_invoice_schedule(
        &raw_lines,
        global_discount_trx,
        discount_account.is_some(),
        taxes,
        is_return,
        trx_dp,
    )?;

    let mut gl_entries = Vec::new();
    let mut ple_entries = Vec::new();
    let opening_flag = YesNoFlag::from_bool(is_opening);
    let subtype = if is_return {
        Some("Credit Note".to_owned())
    } else if is_pos {
        Some("POS".to_owned())
    } else {
        None
    };

    // 1. Receivable posting
    let recv_base = quantize_dp(
        checked_mul(
            schedule.grand_total_trx,
            conversion_rate,
            "grand_total * rate",
        )?,
        base_dp,
    );
    let recv_acct = account_currency_amount_for_trx(
        recv_meta,
        recv_base,
        schedule.grand_total_trx,
        currency,
        ctx,
    )?;
    let (recv_dr_base, recv_cr_base, recv_dr_acct, recv_cr_acct, recv_dr_trx, recv_cr_trx) =
        if !is_return {
            (
                recv_base,
                Decimal::ZERO,
                recv_acct,
                Decimal::ZERO,
                schedule.grand_total_trx,
                Decimal::ZERO,
            )
        } else {
            (
                Decimal::ZERO,
                recv_base,
                Decimal::ZERO,
                recv_acct,
                Decimal::ZERO,
                schedule.grand_total_trx,
            )
        };

    let target_against_no = if is_return {
        return_against
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(voucher_no)
    } else {
        voucher_no
    };

    if let Some(entry) = build_validated_gl_entry(
        GlRowDraft {
            posting_date,
            transaction_date,
            due_date,
            account: recv_meta.name.clone(),
            against: lines.first().map(|l| l.income_account.clone()),
            party_type: Some("Customer".to_owned()),
            party: Some(customer.to_owned()),
            voucher_type: voucher_type.to_owned(),
            voucher_no: voucher_no.to_owned(),
            voucher_subtype: subtype.clone(),
            voucher_detail_no: None,
            against_voucher_type: if is_return {
                Some(voucher_type.to_owned())
            } else {
                None
            },
            against_voucher: if is_return {
                Some(target_against_no.to_owned())
            } else {
                None
            },
            transaction_currency: currency.to_owned(),
            transaction_exchange_rate: conversion_rate,
            debit_base: recv_dr_base,
            credit_base: recv_cr_base,
            debit_acct: recv_dr_acct,
            credit_acct: recv_cr_acct,
            debit_trx: recv_dr_trx,
            credit_trx: recv_cr_trx,
            cost_center: cost_center.map(str::to_owned),
            project: project.map(str::to_owned),
            finance_book: finance_book.map(str::to_owned),
            is_opening: opening_flag,
            is_advance: YesNoFlag::No,
            remarks: remarks.map(str::to_owned),
        },
        ctx,
    )? {
        gl_entries.push(entry);
        let ple_amount = checked_sub(recv_dr_base, recv_cr_base, "recv ple amount")?;
        let ple_amount_acct = checked_sub(recv_dr_acct, recv_cr_acct, "recv ple acct")?;
        ple_entries.push(PlannedPaymentLedgerEntry {
            posting_date,
            company: ctx.company.clone(),
            account_type: PartyLedgerAccountType::Receivable,
            account: recv_meta.name.clone(),
            party_type: "Customer".to_owned(),
            party: customer.to_owned(),
            due_date,
            voucher_type: voucher_type.to_owned(),
            voucher_no: voucher_no.to_owned(),
            voucher_detail_no: None,
            against_voucher_type: voucher_type.to_owned(),
            against_voucher_no: target_against_no.to_owned(),
            amount: ple_amount,
            account_currency: recv_meta.account_currency.clone(),
            amount_in_account_currency: ple_amount_acct,
            cost_center: cost_center.map(str::to_owned),
            project: project.map(str::to_owned),
            finance_book: finance_book.map(str::to_owned),
            delinked: false,
            remarks: remarks.map(str::to_owned),
        });
    }

    // 2. Income lines
    for (line, &line_trx) in lines.iter().zip(schedule.line_posting_trx.iter()) {
        let inc_meta = resolve_postable_account(&line.income_account, ctx)?;
        let line_base = quantize_dp(
            checked_mul(line_trx, conversion_rate, "line_trx * rate")?,
            base_dp,
        );
        let line_acct =
            account_currency_amount_for_trx(inc_meta, line_base, line_trx, currency, ctx)?;
        let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if !is_return {
            (
                Decimal::ZERO,
                line_base,
                Decimal::ZERO,
                line_acct,
                Decimal::ZERO,
                line_trx,
            )
        } else {
            (
                line_base,
                Decimal::ZERO,
                line_acct,
                Decimal::ZERO,
                line_trx,
                Decimal::ZERO,
            )
        };
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date,
                transaction_date,
                due_date: None,
                account: inc_meta.name.clone(),
                against: Some(customer.to_owned()),
                party_type: None,
                party: None,
                voucher_type: voucher_type.to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: subtype.clone(),
                voucher_detail_no: line.detail_no.clone(),
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: currency.to_owned(),
                transaction_exchange_rate: conversion_rate,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_a,
                credit_acct: cr_a,
                debit_trx: dr_t,
                credit_trx: cr_t,
                cost_center: line
                    .cost_center
                    .clone()
                    .or_else(|| cost_center.map(str::to_owned)),
                project: line.project.clone().or_else(|| project.map(str::to_owned)),
                finance_book: finance_book.map(str::to_owned),
                is_opening: opening_flag,
                is_advance: YesNoFlag::No,
                remarks: remarks.map(str::to_owned),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    // 3. Optional separate global discount line
    if schedule.separate_discount_trx > Decimal::ZERO
        && let Some(disc_acc) = discount_account
    {
        let disc_meta = resolve_postable_account(disc_acc, ctx)?;
        let disc_base = quantize_dp(
            checked_mul(
                schedule.separate_discount_trx,
                conversion_rate,
                "disc * rate",
            )?,
            base_dp,
        );
        let disc_acct = account_currency_amount_for_trx(
            disc_meta,
            disc_base,
            schedule.separate_discount_trx,
            currency,
            ctx,
        )?;
        let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if !is_return {
            (
                disc_base,
                Decimal::ZERO,
                disc_acct,
                Decimal::ZERO,
                schedule.separate_discount_trx,
                Decimal::ZERO,
            )
        } else {
            (
                Decimal::ZERO,
                disc_base,
                Decimal::ZERO,
                disc_acct,
                Decimal::ZERO,
                schedule.separate_discount_trx,
            )
        };
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date,
                transaction_date,
                due_date: None,
                account: disc_meta.name.clone(),
                against: Some(customer.to_owned()),
                party_type: None,
                party: None,
                voucher_type: voucher_type.to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: subtype.clone(),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: currency.to_owned(),
                transaction_exchange_rate: conversion_rate,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_a,
                credit_acct: cr_a,
                debit_trx: dr_t,
                credit_trx: cr_t,
                cost_center: cost_center.map(str::to_owned),
                project: project.map(str::to_owned),
                finance_book: finance_book.map(str::to_owned),
                is_opening: opening_flag,
                is_advance: YesNoFlag::No,
                remarks: remarks.map(str::to_owned),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    // 4. Tax & charge lines
    for (tax_line, comp) in taxes.iter().zip(schedule.taxes.iter()) {
        if comp.tax_amount_trx.is_zero() {
            continue;
        }
        let tax_meta = resolve_postable_account(&tax_line.account_head, ctx)?;
        let tax_base = quantize_dp(
            checked_mul(comp.tax_amount_trx, conversion_rate, "tax_trx * rate")?,
            base_dp,
        );
        let tax_acct = account_currency_amount_for_trx(
            tax_meta,
            tax_base,
            comp.tax_amount_trx,
            currency,
            ctx,
        )?;
        // On normal Sales Invoice: Add -> Credit tax liability; Deduct -> Debit withheld tax asset.
        let is_credit_normal = matches!(tax_line.add_deduct, TaxAddDeduct::Add);
        let post_as_credit = if !is_return {
            is_credit_normal
        } else {
            !is_credit_normal
        };
        let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if post_as_credit {
            (
                Decimal::ZERO,
                tax_base,
                Decimal::ZERO,
                tax_acct,
                Decimal::ZERO,
                comp.tax_amount_trx,
            )
        } else {
            (
                tax_base,
                Decimal::ZERO,
                tax_acct,
                Decimal::ZERO,
                comp.tax_amount_trx,
                Decimal::ZERO,
            )
        };

        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date,
                transaction_date,
                due_date: None,
                account: tax_meta.name.clone(),
                against: Some(customer.to_owned()),
                party_type: None,
                party: None,
                voucher_type: voucher_type.to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: subtype.clone(),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: currency.to_owned(),
                transaction_exchange_rate: conversion_rate,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_a,
                credit_acct: cr_a,
                debit_trx: dr_t,
                credit_trx: cr_t,
                cost_center: tax_line
                    .cost_center
                    .clone()
                    .or_else(|| cost_center.map(str::to_owned)),
                project: tax_line
                    .project
                    .clone()
                    .or_else(|| project.map(str::to_owned)),
                finance_book: finance_book.map(str::to_owned),
                is_opening: opening_flag,
                is_advance: YesNoFlag::No,
                remarks: tax_line
                    .description
                    .clone()
                    .or_else(|| remarks.map(str::to_owned)),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    // 5. Immediate POS payments (when `is_pos == true` and `pos_payments` is non-empty)
    if is_pos && !pos_payments.is_empty() {
        if pos_change_amount_trx < Decimal::ZERO {
            return Err(LedgerError::InvalidVoucherInput(
                "uang kembalian POS tidak boleh negatif".to_owned(),
            ));
        }
        let change_q = quantize_dp(pos_change_amount_trx, trx_dp);
        let mut total_tender_trx = Decimal::ZERO;
        for p in pos_payments {
            if p.amount_trx <= Decimal::ZERO {
                return Err(LedgerError::InvalidVoucherInput(format!(
                    "pembayaran POS '{}' harus > 0",
                    p.mode_of_payment
                )));
            }
            total_tender_trx = checked_add(
                total_tender_trx,
                quantize_dp(p.amount_trx, trx_dp),
                "total_tender_trx",
            )?;
        }
        if change_q > total_tender_trx {
            return Err(LedgerError::InvalidVoucherInput(
                "uang kembalian POS melebihi total pembayaran yang diterima".to_owned(),
            ));
        }
        let net_paid_trx = checked_sub(total_tender_trx, change_q, "net_paid_trx")?;
        if net_paid_trx > schedule.grand_total_trx {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "pembayaran bersih POS ({net_paid_trx}) melebihi grand total ({}) — sertakan change_amount_trx",
                schedule.grand_total_trx
            )));
        }

        for p in pos_payments {
            let tender_trx = quantize_dp(p.amount_trx, trx_dp);
            let tender_base = quantize_dp(
                checked_mul(tender_trx, conversion_rate, "pos_tender * rate")?,
                base_dp,
            );
            let pay_meta = resolve_postable_account(&p.account, ctx)?;
            let tender_acct =
                account_currency_amount_for_trx(pay_meta, tender_base, tender_trx, currency, ctx)?;
            let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if !is_return {
                (
                    tender_base,
                    Decimal::ZERO,
                    tender_acct,
                    Decimal::ZERO,
                    tender_trx,
                    Decimal::ZERO,
                )
            } else {
                (
                    Decimal::ZERO,
                    tender_base,
                    Decimal::ZERO,
                    tender_acct,
                    Decimal::ZERO,
                    tender_trx,
                )
            };
            if let Some(entry) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date,
                    transaction_date,
                    due_date: None,
                    account: pay_meta.name.clone(),
                    against: Some(customer.to_owned()),
                    party_type: None,
                    party: None,
                    voucher_type: voucher_type.to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("POS Payment".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: None,
                    against_voucher: None,
                    transaction_currency: currency.to_owned(),
                    transaction_exchange_rate: conversion_rate,
                    debit_base: dr_b,
                    credit_base: cr_b,
                    debit_acct: dr_a,
                    credit_acct: cr_a,
                    debit_trx: dr_t,
                    credit_trx: cr_t,
                    cost_center: cost_center.map(str::to_owned),
                    project: project.map(str::to_owned),
                    finance_book: finance_book.map(str::to_owned),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: Some(format!("Pembayaran POS ({})", p.mode_of_payment)),
                },
                ctx,
            )? {
                gl_entries.push(entry);
            }
        }

        if change_q > Decimal::ZERO {
            let change_acc = pos_change_account
                .or_else(|| pos_payments.first().map(|p| p.account.as_str()))
                .ok_or_else(|| {
                    LedgerError::InvalidVoucherInput(
                        "akun kembalian POS tidak ditemukan".to_owned(),
                    )
                })?;
            let change_meta = resolve_postable_account(change_acc, ctx)?;
            let change_base = quantize_dp(
                checked_mul(change_q, conversion_rate, "change * rate")?,
                base_dp,
            );
            let change_acct =
                account_currency_amount_for_trx(change_meta, change_base, change_q, currency, ctx)?;
            let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if !is_return {
                (
                    Decimal::ZERO,
                    change_base,
                    Decimal::ZERO,
                    change_acct,
                    Decimal::ZERO,
                    change_q,
                )
            } else {
                (
                    change_base,
                    Decimal::ZERO,
                    change_acct,
                    Decimal::ZERO,
                    change_q,
                    Decimal::ZERO,
                )
            };
            if let Some(entry) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date,
                    transaction_date,
                    due_date: None,
                    account: change_meta.name.clone(),
                    against: Some(customer.to_owned()),
                    party_type: None,
                    party: None,
                    voucher_type: voucher_type.to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("POS Change".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: None,
                    against_voucher: None,
                    transaction_currency: currency.to_owned(),
                    transaction_exchange_rate: conversion_rate,
                    debit_base: dr_b,
                    credit_base: cr_b,
                    debit_acct: dr_a,
                    credit_acct: cr_a,
                    debit_trx: dr_t,
                    credit_trx: cr_t,
                    cost_center: cost_center.map(str::to_owned),
                    project: project.map(str::to_owned),
                    finance_book: finance_book.map(str::to_owned),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: Some("Kembalian kasir POS".to_owned()),
                },
                ctx,
            )? {
                gl_entries.push(entry);
            }
        }

        // Offset Receivable for `net_paid_trx`
        if net_paid_trx > Decimal::ZERO {
            let paid_base = quantize_dp(
                checked_mul(net_paid_trx, conversion_rate, "net_paid * rate")?,
                base_dp,
            );
            let paid_acct =
                account_currency_amount_for_trx(recv_meta, paid_base, net_paid_trx, currency, ctx)?;
            let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if !is_return {
                (
                    Decimal::ZERO,
                    paid_base,
                    Decimal::ZERO,
                    paid_acct,
                    Decimal::ZERO,
                    net_paid_trx,
                )
            } else {
                (
                    paid_base,
                    Decimal::ZERO,
                    paid_acct,
                    Decimal::ZERO,
                    net_paid_trx,
                    Decimal::ZERO,
                )
            };
            if let Some(entry) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date,
                    transaction_date,
                    due_date,
                    account: recv_meta.name.clone(),
                    against: pos_payments.first().map(|p| p.account.clone()),
                    party_type: Some("Customer".to_owned()),
                    party: Some(customer.to_owned()),
                    voucher_type: voucher_type.to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("POS Settlement".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: Some(voucher_type.to_owned()),
                    against_voucher: Some(target_against_no.to_owned()),
                    transaction_currency: currency.to_owned(),
                    transaction_exchange_rate: conversion_rate,
                    debit_base: dr_b,
                    credit_base: cr_b,
                    debit_acct: dr_a,
                    credit_acct: cr_a,
                    debit_trx: dr_t,
                    credit_trx: cr_t,
                    cost_center: cost_center.map(str::to_owned),
                    project: project.map(str::to_owned),
                    finance_book: finance_book.map(str::to_owned),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: Some("Pelunasan langsung POS".to_owned()),
                },
                ctx,
            )? {
                gl_entries.push(entry);
                let ple_amt = checked_sub(dr_b, cr_b, "pos ple amt")?;
                let ple_acct = checked_sub(dr_a, cr_a, "pos ple acct")?;
                ple_entries.push(PlannedPaymentLedgerEntry {
                    posting_date,
                    company: ctx.company.clone(),
                    account_type: PartyLedgerAccountType::Receivable,
                    account: recv_meta.name.clone(),
                    party_type: "Customer".to_owned(),
                    party: customer.to_owned(),
                    due_date,
                    voucher_type: voucher_type.to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_detail_no: None,
                    against_voucher_type: voucher_type.to_owned(),
                    against_voucher_no: target_against_no.to_owned(),
                    amount: ple_amt,
                    account_currency: recv_meta.account_currency.clone(),
                    amount_in_account_currency: ple_acct,
                    cost_center: cost_center.map(str::to_owned),
                    project: project.map(str::to_owned),
                    finance_book: finance_book.map(str::to_owned),
                    delinked: false,
                    remarks: Some("Pelunasan langsung POS".to_owned()),
                });
            }
        }
    }

    // 6. Perpetual inventory COGS posting (`update_stock == true`)
    if update_stock {
        for line in lines {
            if let Some(cogs) = &line.stock_cogs {
                if cogs.cost_amount_base < Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(
                        "cost_amount_base COGS tidak boleh negatif".to_owned(),
                    ));
                }
                let cost_base = quantize_dp(cogs.cost_amount_base, base_dp);
                if cost_base.is_zero() {
                    continue;
                }
                let inv_meta = resolve_postable_account(&cogs.inventory_account, ctx)?;
                let cogs_meta = resolve_postable_account(&cogs.cogs_account, ctx)?;
                if !inv_meta
                    .account_currency
                    .eq_ignore_ascii_case(&ctx.base_currency)
                    || !cogs_meta
                        .account_currency
                        .eq_ignore_ascii_case(&ctx.base_currency)
                {
                    return Err(LedgerError::InvalidVoucherInput(
                        "akun persediaan dan HPP/COGS wajib bermata uang dasar".to_owned(),
                    ));
                }

                // Normal sale: Dr COGS, Cr Inventory. Credit Note return: Dr Inventory, Cr COGS.
                let (cogs_dr, cogs_cr, inv_dr, inv_cr) = if !is_return {
                    (cost_base, Decimal::ZERO, Decimal::ZERO, cost_base)
                } else {
                    (Decimal::ZERO, cost_base, cost_base, Decimal::ZERO)
                };
                // Convert `cost_base` into `currency` only at identical magnitude on both sides so trx balance stays exact 0.
                let cogs_trx = if currency.eq_ignore_ascii_case(&ctx.base_currency) {
                    cost_base
                } else {
                    quantize_dp(
                        checked_div(cost_base, conversion_rate, "cogs_base / rate")?,
                        9,
                    )
                };
                let (cogs_dr_t, cogs_cr_t, inv_dr_t, inv_cr_t) = if !is_return {
                    (cogs_trx, Decimal::ZERO, Decimal::ZERO, cogs_trx)
                } else {
                    (Decimal::ZERO, cogs_trx, cogs_trx, Decimal::ZERO)
                };

                if let Some(e1) = build_validated_gl_entry(
                    GlRowDraft {
                        posting_date,
                        transaction_date,
                        due_date: None,
                        account: cogs_meta.name.clone(),
                        against: Some(inv_meta.name.clone()),
                        party_type: None,
                        party: None,
                        voucher_type: voucher_type.to_owned(),
                        voucher_no: voucher_no.to_owned(),
                        voucher_subtype: Some("Perpetual Inventory COGS".to_owned()),
                        voucher_detail_no: line.detail_no.clone(),
                        against_voucher_type: None,
                        against_voucher: None,
                        transaction_currency: currency.to_owned(),
                        transaction_exchange_rate: conversion_rate,
                        debit_base: cogs_dr,
                        credit_base: cogs_cr,
                        debit_acct: cogs_dr,
                        credit_acct: cogs_cr,
                        debit_trx: cogs_dr_t,
                        credit_trx: cogs_cr_t,
                        cost_center: line
                            .cost_center
                            .clone()
                            .or_else(|| cost_center.map(str::to_owned)),
                        project: line.project.clone().or_else(|| project.map(str::to_owned)),
                        finance_book: finance_book.map(str::to_owned),
                        is_opening: YesNoFlag::No,
                        is_advance: YesNoFlag::No,
                        remarks: Some("HPP Perpetual Inventory".to_owned()),
                    },
                    ctx,
                )? {
                    gl_entries.push(e1);
                }
                if let Some(e2) = build_validated_gl_entry(
                    GlRowDraft {
                        posting_date,
                        transaction_date,
                        due_date: None,
                        account: inv_meta.name.clone(),
                        against: Some(cogs_meta.name.clone()),
                        party_type: None,
                        party: None,
                        voucher_type: voucher_type.to_owned(),
                        voucher_no: voucher_no.to_owned(),
                        voucher_subtype: Some("Perpetual Inventory COGS".to_owned()),
                        voucher_detail_no: line.detail_no.clone(),
                        against_voucher_type: None,
                        against_voucher: None,
                        transaction_currency: currency.to_owned(),
                        transaction_exchange_rate: conversion_rate,
                        debit_base: inv_dr,
                        credit_base: inv_cr,
                        debit_acct: inv_dr,
                        credit_acct: inv_cr,
                        debit_trx: inv_dr_t,
                        credit_trx: inv_cr_t,
                        cost_center: line
                            .cost_center
                            .clone()
                            .or_else(|| cost_center.map(str::to_owned)),
                        project: line.project.clone().or_else(|| project.map(str::to_owned)),
                        finance_book: finance_book.map(str::to_owned),
                        is_opening: YesNoFlag::No,
                        is_advance: YesNoFlag::No,
                        remarks: Some("Pengurangan Persediaan Perpetual".to_owned()),
                    },
                    ctx,
                )? {
                    gl_entries.push(e2);
                }
            }
        }
    }

    finalize_and_balance_plan(
        voucher_type,
        voucher_no,
        posting_date,
        gl_entries,
        ple_entries,
        Some(currency),
        ctx,
    )
}

fn plan_purchase_invoice(
    v: &PurchaseInvoiceVoucher,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_no = require_non_empty(&v.voucher_no, "voucher_no")?;
    let supplier = require_non_empty(&v.supplier, "supplier")?;
    let currency = require_non_empty(&v.currency, "currency")?;
    if v.conversion_rate <= Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(
            "conversion_rate harus lebih besar dari 0".to_owned(),
        ));
    }
    if currency.eq_ignore_ascii_case(&ctx.base_currency) && v.conversion_rate != Decimal::ONE {
        return Err(LedgerError::InvalidVoucherInput(
            "conversion_rate untuk mata uang dasar harus bernilai 1".to_owned(),
        ));
    }

    let pay_meta = resolve_postable_account(&v.credit_to_account, ctx)?;
    if pay_meta.kind.party_ledger_type() != Some(PartyLedgerAccountType::Payable) {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "credit_to_account '{}' harus bertipe Payable",
            pay_meta.name
        )));
    }

    let base_dp = ctx.clamped_base_precision();
    let trx_dp = if currency.eq_ignore_ascii_case(&ctx.base_currency) {
        base_dp
    } else {
        2
    };

    let raw_lines: Vec<(Decimal, Decimal, Decimal)> = v
        .lines
        .iter()
        .map(|l| (l.qty, l.rate_trx, l.line_discount_trx))
        .collect();
    let schedule = compute_invoice_schedule(
        &raw_lines,
        v.global_discount_trx,
        v.discount_account.is_some(),
        &v.taxes,
        v.is_return,
        trx_dp,
    )?;

    let mut gl_entries = Vec::new();
    let mut ple_entries = Vec::new();
    let opening_flag = YesNoFlag::from_bool(v.is_opening);
    let subtype = if v.is_return {
        Some("Debit Note".to_owned())
    } else {
        None
    };

    let target_against_no = if v.is_return {
        v.return_against
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(voucher_no)
    } else {
        voucher_no
    };

    // 1. Expense / SRNB / Inventory lines (Debits on normal Purchase Invoice; Credits on Debit Note)
    for (idx, (line, &line_trx)) in v
        .lines
        .iter()
        .zip(schedule.line_posting_trx.iter())
        .enumerate()
    {
        let target_acc = if line.received_via_purchase_receipt {
            line.srnb_account.as_deref().ok_or_else(|| {
                LedgerError::InvalidVoucherInput(format!(
                    "baris {}: received_via_purchase_receipt = true wajib menyertakan srnb_account",
                    idx + 1
                ))
            })?
        } else {
            line.expense_account.as_str()
        };
        let exp_meta = resolve_postable_account(target_acc, ctx)?;
        let line_base = quantize_dp(
            checked_mul(line_trx, v.conversion_rate, "pi line * rate")?,
            base_dp,
        );
        let line_acct =
            account_currency_amount_for_trx(exp_meta, line_base, line_trx, currency, ctx)?;
        let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if !v.is_return {
            (
                line_base,
                Decimal::ZERO,
                line_acct,
                Decimal::ZERO,
                line_trx,
                Decimal::ZERO,
            )
        } else {
            (
                Decimal::ZERO,
                line_base,
                Decimal::ZERO,
                line_acct,
                Decimal::ZERO,
                line_trx,
            )
        };
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: v.transaction_date,
                due_date: None,
                account: exp_meta.name.clone(),
                against: Some(supplier.to_owned()),
                party_type: None,
                party: None,
                voucher_type: "Purchase Invoice".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: subtype.clone(),
                voucher_detail_no: line.detail_no.clone(),
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: currency.to_owned(),
                transaction_exchange_rate: v.conversion_rate,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_a,
                credit_acct: cr_a,
                debit_trx: dr_t,
                credit_trx: cr_t,
                cost_center: line.cost_center.clone().or_else(|| v.cost_center.clone()),
                project: line.project.clone().or_else(|| v.project.clone()),
                finance_book: v.finance_book.clone(),
                is_opening: opening_flag,
                is_advance: YesNoFlag::No,
                remarks: v.remarks.clone(),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    // 2. Optional separate discount received account (Credit on normal Purchase Invoice)
    if schedule.separate_discount_trx > Decimal::ZERO
        && let Some(disc_acc) = v.discount_account.as_deref()
    {
        let disc_meta = resolve_postable_account(disc_acc, ctx)?;
        let disc_base = quantize_dp(
            checked_mul(
                schedule.separate_discount_trx,
                v.conversion_rate,
                "pi disc * rate",
            )?,
            base_dp,
        );
        let disc_acct = account_currency_amount_for_trx(
            disc_meta,
            disc_base,
            schedule.separate_discount_trx,
            currency,
            ctx,
        )?;
        let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if !v.is_return {
            (
                Decimal::ZERO,
                disc_base,
                Decimal::ZERO,
                disc_acct,
                Decimal::ZERO,
                schedule.separate_discount_trx,
            )
        } else {
            (
                disc_base,
                Decimal::ZERO,
                disc_acct,
                Decimal::ZERO,
                schedule.separate_discount_trx,
                Decimal::ZERO,
            )
        };
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: v.transaction_date,
                due_date: None,
                account: disc_meta.name.clone(),
                against: Some(supplier.to_owned()),
                party_type: None,
                party: None,
                voucher_type: "Purchase Invoice".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: subtype.clone(),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: currency.to_owned(),
                transaction_exchange_rate: v.conversion_rate,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_a,
                credit_acct: cr_a,
                debit_trx: dr_t,
                credit_trx: cr_t,
                cost_center: v.cost_center.clone(),
                project: v.project.clone(),
                finance_book: v.finance_book.clone(),
                is_opening: opening_flag,
                is_advance: YesNoFlag::No,
                remarks: v.remarks.clone(),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    // 3. Taxes: `Add` (e.g. PPN Masukan) -> Debit on normal PI; `Deduct` (e.g. PPh 23 Hutang Pajak) -> Credit on normal PI
    for (tax_line, comp) in v.taxes.iter().zip(schedule.taxes.iter()) {
        if comp.tax_amount_trx.is_zero() {
            continue;
        }
        let tax_meta = resolve_postable_account(&tax_line.account_head, ctx)?;
        let tax_base = quantize_dp(
            checked_mul(comp.tax_amount_trx, v.conversion_rate, "pi tax * rate")?,
            base_dp,
        );
        let tax_acct = account_currency_amount_for_trx(
            tax_meta,
            tax_base,
            comp.tax_amount_trx,
            currency,
            ctx,
        )?;
        let is_debit_normal = matches!(tax_line.add_deduct, TaxAddDeduct::Add);
        let post_as_debit = if !v.is_return {
            is_debit_normal
        } else {
            !is_debit_normal
        };
        let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = if post_as_debit {
            (
                tax_base,
                Decimal::ZERO,
                tax_acct,
                Decimal::ZERO,
                comp.tax_amount_trx,
                Decimal::ZERO,
            )
        } else {
            (
                Decimal::ZERO,
                tax_base,
                Decimal::ZERO,
                tax_acct,
                Decimal::ZERO,
                comp.tax_amount_trx,
            )
        };
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: v.transaction_date,
                due_date: None,
                account: tax_meta.name.clone(),
                against: Some(supplier.to_owned()),
                party_type: None,
                party: None,
                voucher_type: "Purchase Invoice".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: subtype.clone(),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: currency.to_owned(),
                transaction_exchange_rate: v.conversion_rate,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_a,
                credit_acct: cr_a,
                debit_trx: dr_t,
                credit_trx: cr_t,
                cost_center: tax_line
                    .cost_center
                    .clone()
                    .or_else(|| v.cost_center.clone()),
                project: tax_line.project.clone().or_else(|| v.project.clone()),
                finance_book: v.finance_book.clone(),
                is_opening: opening_flag,
                is_advance: YesNoFlag::No,
                remarks: tax_line.description.clone().or_else(|| v.remarks.clone()),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    // 4. Payable posting (`Cr` on normal PI -> PLE `amount = credit - debit > 0`; `Dr` on Debit Note -> PLE `< 0`)
    let pay_base = quantize_dp(
        checked_mul(
            schedule.grand_total_trx,
            v.conversion_rate,
            "pi payable * rate",
        )?,
        base_dp,
    );
    let pay_acct = account_currency_amount_for_trx(
        pay_meta,
        pay_base,
        schedule.grand_total_trx,
        currency,
        ctx,
    )?;
    let (pay_dr_b, pay_cr_b, pay_dr_a, pay_cr_a, pay_dr_t, pay_cr_t) = if !v.is_return {
        (
            Decimal::ZERO,
            pay_base,
            Decimal::ZERO,
            pay_acct,
            Decimal::ZERO,
            schedule.grand_total_trx,
        )
    } else {
        (
            pay_base,
            Decimal::ZERO,
            pay_acct,
            Decimal::ZERO,
            schedule.grand_total_trx,
            Decimal::ZERO,
        )
    };

    if let Some(entry) = build_validated_gl_entry(
        GlRowDraft {
            posting_date: v.posting_date,
            transaction_date: v.transaction_date,
            due_date: v.due_date,
            account: pay_meta.name.clone(),
            against: v.lines.first().map(|l| l.expense_account.clone()),
            party_type: Some("Supplier".to_owned()),
            party: Some(supplier.to_owned()),
            voucher_type: "Purchase Invoice".to_owned(),
            voucher_no: voucher_no.to_owned(),
            voucher_subtype: subtype,
            voucher_detail_no: None,
            against_voucher_type: if v.is_return {
                Some("Purchase Invoice".to_owned())
            } else {
                None
            },
            against_voucher: if v.is_return {
                Some(target_against_no.to_owned())
            } else {
                None
            },
            transaction_currency: currency.to_owned(),
            transaction_exchange_rate: v.conversion_rate,
            debit_base: pay_dr_b,
            credit_base: pay_cr_b,
            debit_acct: pay_dr_a,
            credit_acct: pay_cr_a,
            debit_trx: pay_dr_t,
            credit_trx: pay_cr_t,
            cost_center: v.cost_center.clone(),
            project: v.project.clone(),
            finance_book: v.finance_book.clone(),
            is_opening: opening_flag,
            is_advance: YesNoFlag::No,
            remarks: v.remarks.clone(),
        },
        ctx,
    )? {
        gl_entries.push(entry);
        let ple_amount = checked_sub(pay_cr_b, pay_dr_b, "payable ple amount")?;
        let ple_amount_acct = checked_sub(pay_cr_a, pay_dr_a, "payable ple acct")?;
        ple_entries.push(PlannedPaymentLedgerEntry {
            posting_date: v.posting_date,
            company: ctx.company.clone(),
            account_type: PartyLedgerAccountType::Payable,
            account: pay_meta.name.clone(),
            party_type: "Supplier".to_owned(),
            party: supplier.to_owned(),
            due_date: v.due_date,
            voucher_type: "Purchase Invoice".to_owned(),
            voucher_no: voucher_no.to_owned(),
            voucher_detail_no: None,
            against_voucher_type: "Purchase Invoice".to_owned(),
            against_voucher_no: target_against_no.to_owned(),
            amount: ple_amount,
            account_currency: pay_meta.account_currency.clone(),
            amount_in_account_currency: ple_amount_acct,
            cost_center: v.cost_center.clone(),
            project: v.project.clone(),
            finance_book: v.finance_book.clone(),
            delinked: false,
            remarks: v.remarks.clone(),
        });
    }

    finalize_and_balance_plan(
        "Purchase Invoice",
        voucher_no,
        v.posting_date,
        gl_entries,
        ple_entries,
        Some(currency),
        ctx,
    )
}

fn plan_journal_entry(
    v: &JournalEntryVoucher,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_no = require_non_empty(&v.voucher_no, "voucher_no")?;
    if v.lines.len() < 2 {
        return Err(LedgerError::InvalidVoucherInput(
            "Journal Entry wajib memiliki minimal 2 baris akun".to_owned(),
        ));
    }

    let base_dp = ctx.clamped_base_precision();
    let opening_flag = YesNoFlag::from_bool(v.is_opening);
    let mut gl_entries = Vec::with_capacity(v.lines.len());
    let mut ple_entries = Vec::new();

    for (idx, line) in v.lines.iter().enumerate() {
        let meta = resolve_postable_account(&line.account, ctx)?;
        if line.exchange_rate <= Decimal::ZERO {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: exchange_rate harus > 0",
                idx + 1
            )));
        }
        if meta
            .account_currency
            .eq_ignore_ascii_case(&ctx.base_currency)
            && line.exchange_rate != Decimal::ONE
        {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: akun bermata uang dasar '{}' harus memakai exchange_rate = 1",
                idx + 1,
                meta.name
            )));
        }
        if line.debit_in_account_currency < Decimal::ZERO
            || line.credit_in_account_currency < Decimal::ZERO
        {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: nilai debit/kredit tidak boleh negatif",
                idx + 1
            )));
        }
        if line.debit_in_account_currency > Decimal::ZERO
            && line.credit_in_account_currency > Decimal::ZERO
        {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: tidak boleh mengisi debit dan kredit sekaligus",
                idx + 1
            )));
        }
        if line.debit_in_account_currency.is_zero() && line.credit_in_account_currency.is_zero() {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: debit dan kredit keduanya nol",
                idx + 1
            )));
        }

        let dr_acct = quantize_dp(line.debit_in_account_currency, 9);
        let cr_acct = quantize_dp(line.credit_in_account_currency, 9);
        let dr_base = quantize_dp(
            checked_mul(dr_acct, line.exchange_rate, "je debit * rate")?,
            base_dp,
        );
        let cr_base = quantize_dp(
            checked_mul(cr_acct, line.exchange_rate, "je credit * rate")?,
            base_dp,
        );

        let entry_opt = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: v.transaction_date,
                due_date: v.due_date,
                account: meta.name.clone(),
                against: None,
                party_type: line.party_type.clone(),
                party: line.party.clone(),
                voucher_type: "Journal Entry".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: v.voucher_subtype.clone(),
                voucher_detail_no: line.detail_no.clone(),
                against_voucher_type: line.against_voucher_type.clone(),
                against_voucher: line.against_voucher_no.clone(),
                transaction_currency: meta.account_currency.clone(),
                transaction_exchange_rate: line.exchange_rate,
                debit_base: dr_base,
                credit_base: cr_base,
                debit_acct: dr_acct,
                credit_acct: cr_acct,
                debit_trx: dr_acct,
                credit_trx: cr_acct,
                cost_center: line.cost_center.clone(),
                project: line.project.clone(),
                finance_book: v.finance_book.clone(),
                is_opening: opening_flag,
                is_advance: YesNoFlag::from_bool(line.is_advance),
                remarks: line.remarks.clone().or_else(|| v.remarks.clone()),
            },
            ctx,
        )?;

        if let Some(entry) = entry_opt {
            if let Some(ple_kind) = meta.kind.party_ledger_type() {
                let against_vtype = line
                    .against_voucher_type
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Journal Entry")
                    .to_owned();
                let against_vno = line
                    .against_voucher_no
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(voucher_no)
                    .to_owned();
                let (ple_amt, ple_acct) = match ple_kind {
                    PartyLedgerAccountType::Receivable => (
                        checked_sub(dr_base, cr_base, "je recv ple")?,
                        checked_sub(dr_acct, cr_acct, "je recv ple acct")?,
                    ),
                    PartyLedgerAccountType::Payable => (
                        checked_sub(cr_base, dr_base, "je pay ple")?,
                        checked_sub(cr_acct, dr_acct, "je pay ple acct")?,
                    ),
                };
                ple_entries.push(PlannedPaymentLedgerEntry {
                    posting_date: v.posting_date,
                    company: ctx.company.clone(),
                    account_type: ple_kind,
                    account: meta.name.clone(),
                    party_type: entry.party_type.clone().unwrap_or_default(),
                    party: entry.party.clone().unwrap_or_default(),
                    due_date: v.due_date,
                    voucher_type: "Journal Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_detail_no: line.detail_no.clone(),
                    against_voucher_type: against_vtype,
                    against_voucher_no: against_vno,
                    amount: ple_amt,
                    account_currency: meta.account_currency.clone(),
                    amount_in_account_currency: ple_acct,
                    cost_center: line.cost_center.clone(),
                    project: line.project.clone(),
                    finance_book: v.finance_book.clone(),
                    delinked: false,
                    remarks: entry.remarks.clone(),
                });
            }
            gl_entries.push(entry);
        }
    }

    finalize_and_balance_plan(
        "Journal Entry",
        voucher_no,
        v.posting_date,
        gl_entries,
        ple_entries,
        None,
        ctx,
    )
}

fn plan_payment_entry(
    v: &PaymentEntryVoucher,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_no = require_non_empty(&v.voucher_no, "voucher_no")?;
    if v.paid_from_amount <= Decimal::ZERO || v.paid_to_amount <= Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(
            "paid_from_amount dan paid_to_amount harus > 0".to_owned(),
        ));
    }
    if v.source_exchange_rate <= Decimal::ZERO || v.target_exchange_rate <= Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(
            "source_exchange_rate dan target_exchange_rate harus > 0".to_owned(),
        ));
    }

    let from_meta = resolve_postable_account(&v.paid_from_account, ctx)?;
    let to_meta = resolve_postable_account(&v.paid_to_account, ctx)?;
    if from_meta
        .account_currency
        .eq_ignore_ascii_case(&ctx.base_currency)
        && v.source_exchange_rate != Decimal::ONE
    {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "akun '{}' bermata uang dasar wajib memakai source_exchange_rate = 1",
            from_meta.name
        )));
    }
    if to_meta
        .account_currency
        .eq_ignore_ascii_case(&ctx.base_currency)
        && v.target_exchange_rate != Decimal::ONE
    {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "akun '{}' bermata uang dasar wajib memakai target_exchange_rate = 1",
            to_meta.name
        )));
    }

    let base_dp = ctx.clamped_base_precision();
    let mut gl_entries = Vec::new();
    let mut ple_entries = Vec::new();
    let mut fx_diff_base = Decimal::ZERO; // accumulated `(debit - credit)` from historical invoice FX differences

    match v.payment_type {
        PaymentType::Receive => {
            if from_meta.kind.party_ledger_type() != Some(PartyLedgerAccountType::Receivable) {
                return Err(LedgerError::InvalidVoucherInput(format!(
                    "PaymentType::Receive mewajibkan paid_from_account '{}' bertipe Receivable",
                    from_meta.name
                )));
            }
            let party_type = v
                .party_type
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| LedgerError::MissingPartyForReceivablePayable {
                    account: from_meta.name.clone(),
                    account_type: "Receivable".to_owned(),
                })?;
            let party = v
                .party
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| LedgerError::MissingPartyForReceivablePayable {
                    account: from_meta.name.clone(),
                    account_type: "Receivable".to_owned(),
                })?;

            // Debit Bank/Cash (`paid_to_account`)
            let to_acct = quantize_dp(v.paid_to_amount, 9);
            let to_base = quantize_dp(
                checked_mul(to_acct, v.target_exchange_rate, "paid_to * target_rate")?,
                base_dp,
            );
            if let Some(entry) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date: v.posting_date,
                    transaction_date: v.transaction_date,
                    due_date: None,
                    account: to_meta.name.clone(),
                    against: Some(party.to_owned()),
                    party_type: None,
                    party: None,
                    voucher_type: "Payment Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("Receive".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: None,
                    against_voucher: None,
                    transaction_currency: to_meta.account_currency.clone(),
                    transaction_exchange_rate: v.target_exchange_rate,
                    debit_base: to_base,
                    credit_base: Decimal::ZERO,
                    debit_acct: to_acct,
                    credit_acct: Decimal::ZERO,
                    debit_trx: to_acct,
                    credit_trx: Decimal::ZERO,
                    cost_center: v.cost_center.clone(),
                    project: v.project.clone(),
                    finance_book: v.finance_book.clone(),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: v.remarks.clone(),
                },
                ctx,
            )? {
                gl_entries.push(entry);
            }

            // Allocations & unallocated advance on Receivable (`paid_from_account`)
            let total_party_acct = quantize_dp(v.paid_from_amount, 9);
            let mut allocated_sum_acct = Decimal::ZERO;
            for (idx, alloc) in v.allocations.iter().enumerate() {
                if alloc.allocated_amount_in_party_currency <= Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "alokasi baris {}: nominal harus > 0",
                        idx + 1
                    )));
                }
                let ref_dt = require_non_empty(&alloc.reference_doctype, "reference_doctype")?;
                let ref_no = require_non_empty(&alloc.reference_name, "reference_name")?;
                let alloc_acct = quantize_dp(alloc.allocated_amount_in_party_currency, 9);
                allocated_sum_acct =
                    checked_add(allocated_sum_acct, alloc_acct, "allocated_sum_acct")?;

                let inv_rate = alloc
                    .invoice_exchange_rate
                    .unwrap_or(v.source_exchange_rate);
                if inv_rate <= Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "alokasi baris {}: invoice_exchange_rate harus > 0",
                        idx + 1
                    )));
                }
                let alloc_base_at_inv = quantize_dp(
                    checked_mul(alloc_acct, inv_rate, "alloc * inv_rate")?,
                    base_dp,
                );
                let alloc_base_at_pay = quantize_dp(
                    checked_mul(alloc_acct, v.source_exchange_rate, "alloc * pay_rate")?,
                    base_dp,
                );
                // On Receive: if pay_rate > inv_rate, cash received in base > AR credited at inv_rate -> FX Gain (need Credit).
                let row_fx = checked_sub(alloc_base_at_pay, alloc_base_at_inv, "receive row fx")?;
                fx_diff_base = checked_add(fx_diff_base, row_fx, "fx_diff_base")?;

                if let Some(entry) = build_validated_gl_entry(
                    GlRowDraft {
                        posting_date: v.posting_date,
                        transaction_date: v.transaction_date,
                        due_date: alloc.due_date,
                        account: from_meta.name.clone(),
                        against: Some(to_meta.name.clone()),
                        party_type: Some(party_type.to_owned()),
                        party: Some(party.to_owned()),
                        voucher_type: "Payment Entry".to_owned(),
                        voucher_no: voucher_no.to_owned(),
                        voucher_subtype: Some("Receive".to_owned()),
                        voucher_detail_no: alloc.detail_no.clone(),
                        against_voucher_type: Some(ref_dt.to_owned()),
                        against_voucher: Some(ref_no.to_owned()),
                        transaction_currency: from_meta.account_currency.clone(),
                        transaction_exchange_rate: inv_rate,
                        debit_base: Decimal::ZERO,
                        credit_base: alloc_base_at_inv,
                        debit_acct: Decimal::ZERO,
                        credit_acct: alloc_acct,
                        debit_trx: Decimal::ZERO,
                        credit_trx: alloc_acct,
                        cost_center: v.cost_center.clone(),
                        project: v.project.clone(),
                        finance_book: v.finance_book.clone(),
                        is_opening: YesNoFlag::No,
                        is_advance: YesNoFlag::No,
                        remarks: v.remarks.clone(),
                    },
                    ctx,
                )? {
                    gl_entries.push(entry);
                }

                ple_entries.push(PlannedPaymentLedgerEntry {
                    posting_date: v.posting_date,
                    company: ctx.company.clone(),
                    account_type: PartyLedgerAccountType::Receivable,
                    account: from_meta.name.clone(),
                    party_type: party_type.to_owned(),
                    party: party.to_owned(),
                    due_date: alloc.due_date,
                    voucher_type: "Payment Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_detail_no: alloc.detail_no.clone(),
                    against_voucher_type: ref_dt.to_owned(),
                    against_voucher_no: ref_no.to_owned(),
                    amount: -alloc_base_at_inv,
                    account_currency: from_meta.account_currency.clone(),
                    amount_in_account_currency: -alloc_acct,
                    cost_center: v.cost_center.clone(),
                    project: v.project.clone(),
                    finance_book: v.finance_book.clone(),
                    delinked: false,
                    remarks: v.remarks.clone(),
                });
            }

            if allocated_sum_acct > total_party_acct {
                return Err(LedgerError::InvalidVoucherInput(format!(
                    "total alokasi faktur ({allocated_sum_acct}) melebihi paid_from_amount ({total_party_acct})"
                )));
            }
            let unallocated_acct =
                checked_sub(total_party_acct, allocated_sum_acct, "unallocated_acct")?;
            if unallocated_acct > Decimal::ZERO {
                let unalloc_base = quantize_dp(
                    checked_mul(
                        unallocated_acct,
                        v.source_exchange_rate,
                        "unalloc * source_rate",
                    )?,
                    base_dp,
                );
                if let Some(entry) = build_validated_gl_entry(
                    GlRowDraft {
                        posting_date: v.posting_date,
                        transaction_date: v.transaction_date,
                        due_date: None,
                        account: from_meta.name.clone(),
                        against: Some(to_meta.name.clone()),
                        party_type: Some(party_type.to_owned()),
                        party: Some(party.to_owned()),
                        voucher_type: "Payment Entry".to_owned(),
                        voucher_no: voucher_no.to_owned(),
                        voucher_subtype: Some("Receive".to_owned()),
                        voucher_detail_no: None,
                        against_voucher_type: None,
                        against_voucher: None,
                        transaction_currency: from_meta.account_currency.clone(),
                        transaction_exchange_rate: v.source_exchange_rate,
                        debit_base: Decimal::ZERO,
                        credit_base: unalloc_base,
                        debit_acct: Decimal::ZERO,
                        credit_acct: unallocated_acct,
                        debit_trx: Decimal::ZERO,
                        credit_trx: unallocated_acct,
                        cost_center: v.cost_center.clone(),
                        project: v.project.clone(),
                        finance_book: v.finance_book.clone(),
                        is_opening: YesNoFlag::No,
                        is_advance: YesNoFlag::Yes,
                        remarks: v.remarks.clone(),
                    },
                    ctx,
                )? {
                    gl_entries.push(entry);
                }

                ple_entries.push(PlannedPaymentLedgerEntry {
                    posting_date: v.posting_date,
                    company: ctx.company.clone(),
                    account_type: PartyLedgerAccountType::Receivable,
                    account: from_meta.name.clone(),
                    party_type: party_type.to_owned(),
                    party: party.to_owned(),
                    due_date: None,
                    voucher_type: "Payment Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_detail_no: None,
                    against_voucher_type: "Payment Entry".to_owned(),
                    against_voucher_no: voucher_no.to_owned(),
                    amount: -unalloc_base,
                    account_currency: from_meta.account_currency.clone(),
                    amount_in_account_currency: -unallocated_acct,
                    cost_center: v.cost_center.clone(),
                    project: v.project.clone(),
                    finance_book: v.finance_book.clone(),
                    delinked: false,
                    remarks: v.remarks.clone(),
                });
            }
        }

        PaymentType::Pay => {
            if to_meta.kind.party_ledger_type() != Some(PartyLedgerAccountType::Payable) {
                return Err(LedgerError::InvalidVoucherInput(format!(
                    "PaymentType::Pay mewajibkan paid_to_account '{}' bertipe Payable",
                    to_meta.name
                )));
            }
            let party_type = v
                .party_type
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| LedgerError::MissingPartyForReceivablePayable {
                    account: to_meta.name.clone(),
                    account_type: "Payable".to_owned(),
                })?;
            let party = v
                .party
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| LedgerError::MissingPartyForReceivablePayable {
                    account: to_meta.name.clone(),
                    account_type: "Payable".to_owned(),
                })?;

            // Credit Bank/Cash (`paid_from_account`)
            let from_acct = quantize_dp(v.paid_from_amount, 9);
            let from_base = quantize_dp(
                checked_mul(from_acct, v.source_exchange_rate, "paid_from * source_rate")?,
                base_dp,
            );
            if let Some(entry) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date: v.posting_date,
                    transaction_date: v.transaction_date,
                    due_date: None,
                    account: from_meta.name.clone(),
                    against: Some(party.to_owned()),
                    party_type: None,
                    party: None,
                    voucher_type: "Payment Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("Pay".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: None,
                    against_voucher: None,
                    transaction_currency: from_meta.account_currency.clone(),
                    transaction_exchange_rate: v.source_exchange_rate,
                    debit_base: Decimal::ZERO,
                    credit_base: from_base,
                    debit_acct: Decimal::ZERO,
                    credit_acct: from_acct,
                    debit_trx: Decimal::ZERO,
                    credit_trx: from_acct,
                    cost_center: v.cost_center.clone(),
                    project: v.project.clone(),
                    finance_book: v.finance_book.clone(),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: v.remarks.clone(),
                },
                ctx,
            )? {
                gl_entries.push(entry);
            }

            // Allocations & unallocated advance on Payable (`paid_to_account`)
            let total_party_acct = quantize_dp(v.paid_to_amount, 9);
            let mut allocated_sum_acct = Decimal::ZERO;
            for (idx, alloc) in v.allocations.iter().enumerate() {
                if alloc.allocated_amount_in_party_currency <= Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "alokasi baris {}: nominal harus > 0",
                        idx + 1
                    )));
                }
                let ref_dt = require_non_empty(&alloc.reference_doctype, "reference_doctype")?;
                let ref_no = require_non_empty(&alloc.reference_name, "reference_name")?;
                let alloc_acct = quantize_dp(alloc.allocated_amount_in_party_currency, 9);
                allocated_sum_acct =
                    checked_add(allocated_sum_acct, alloc_acct, "allocated_sum_acct")?;

                let inv_rate = alloc
                    .invoice_exchange_rate
                    .unwrap_or(v.target_exchange_rate);
                if inv_rate <= Decimal::ZERO {
                    return Err(LedgerError::InvalidVoucherInput(format!(
                        "alokasi baris {}: invoice_exchange_rate harus > 0",
                        idx + 1
                    )));
                }
                let alloc_base_at_inv = quantize_dp(
                    checked_mul(alloc_acct, inv_rate, "alloc * inv_rate")?,
                    base_dp,
                );
                let alloc_base_at_pay = quantize_dp(
                    checked_mul(alloc_acct, v.target_exchange_rate, "alloc * pay_rate")?,
                    base_dp,
                );
                // On Pay: if pay_rate > inv_rate, cash paid out > AP debited at inv_rate -> FX Loss (need Debit, so negative fx_diff_base).
                let row_fx = checked_sub(alloc_base_at_inv, alloc_base_at_pay, "pay row fx")?;
                fx_diff_base = checked_add(fx_diff_base, row_fx, "fx_diff_base")?;

                if let Some(entry) = build_validated_gl_entry(
                    GlRowDraft {
                        posting_date: v.posting_date,
                        transaction_date: v.transaction_date,
                        due_date: alloc.due_date,
                        account: to_meta.name.clone(),
                        against: Some(from_meta.name.clone()),
                        party_type: Some(party_type.to_owned()),
                        party: Some(party.to_owned()),
                        voucher_type: "Payment Entry".to_owned(),
                        voucher_no: voucher_no.to_owned(),
                        voucher_subtype: Some("Pay".to_owned()),
                        voucher_detail_no: alloc.detail_no.clone(),
                        against_voucher_type: Some(ref_dt.to_owned()),
                        against_voucher: Some(ref_no.to_owned()),
                        transaction_currency: to_meta.account_currency.clone(),
                        transaction_exchange_rate: inv_rate,
                        debit_base: alloc_base_at_inv,
                        credit_base: Decimal::ZERO,
                        debit_acct: alloc_acct,
                        credit_acct: Decimal::ZERO,
                        debit_trx: alloc_acct,
                        credit_trx: Decimal::ZERO,
                        cost_center: v.cost_center.clone(),
                        project: v.project.clone(),
                        finance_book: v.finance_book.clone(),
                        is_opening: YesNoFlag::No,
                        is_advance: YesNoFlag::No,
                        remarks: v.remarks.clone(),
                    },
                    ctx,
                )? {
                    gl_entries.push(entry);
                }

                // Payable PLE: `credit - debit = -alloc_base_at_inv` (reduces Payable obligation).
                ple_entries.push(PlannedPaymentLedgerEntry {
                    posting_date: v.posting_date,
                    company: ctx.company.clone(),
                    account_type: PartyLedgerAccountType::Payable,
                    account: to_meta.name.clone(),
                    party_type: party_type.to_owned(),
                    party: party.to_owned(),
                    due_date: alloc.due_date,
                    voucher_type: "Payment Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_detail_no: alloc.detail_no.clone(),
                    against_voucher_type: ref_dt.to_owned(),
                    against_voucher_no: ref_no.to_owned(),
                    amount: -alloc_base_at_inv,
                    account_currency: to_meta.account_currency.clone(),
                    amount_in_account_currency: -alloc_acct,
                    cost_center: v.cost_center.clone(),
                    project: v.project.clone(),
                    finance_book: v.finance_book.clone(),
                    delinked: false,
                    remarks: v.remarks.clone(),
                });
            }

            if allocated_sum_acct > total_party_acct {
                return Err(LedgerError::InvalidVoucherInput(format!(
                    "total alokasi faktur ({allocated_sum_acct}) melebihi paid_to_amount ({total_party_acct})"
                )));
            }
            let unallocated_acct =
                checked_sub(total_party_acct, allocated_sum_acct, "unallocated_acct")?;
            if unallocated_acct > Decimal::ZERO {
                let unalloc_base = quantize_dp(
                    checked_mul(
                        unallocated_acct,
                        v.target_exchange_rate,
                        "unalloc * target_rate",
                    )?,
                    base_dp,
                );
                if let Some(entry) = build_validated_gl_entry(
                    GlRowDraft {
                        posting_date: v.posting_date,
                        transaction_date: v.transaction_date,
                        due_date: None,
                        account: to_meta.name.clone(),
                        against: Some(from_meta.name.clone()),
                        party_type: Some(party_type.to_owned()),
                        party: Some(party.to_owned()),
                        voucher_type: "Payment Entry".to_owned(),
                        voucher_no: voucher_no.to_owned(),
                        voucher_subtype: Some("Pay".to_owned()),
                        voucher_detail_no: None,
                        against_voucher_type: None,
                        against_voucher: None,
                        transaction_currency: to_meta.account_currency.clone(),
                        transaction_exchange_rate: v.target_exchange_rate,
                        debit_base: unalloc_base,
                        credit_base: Decimal::ZERO,
                        debit_acct: unallocated_acct,
                        credit_acct: Decimal::ZERO,
                        debit_trx: unallocated_acct,
                        credit_trx: Decimal::ZERO,
                        cost_center: v.cost_center.clone(),
                        project: v.project.clone(),
                        finance_book: v.finance_book.clone(),
                        is_opening: YesNoFlag::No,
                        is_advance: YesNoFlag::Yes,
                        remarks: v.remarks.clone(),
                    },
                    ctx,
                )? {
                    gl_entries.push(entry);
                }

                ple_entries.push(PlannedPaymentLedgerEntry {
                    posting_date: v.posting_date,
                    company: ctx.company.clone(),
                    account_type: PartyLedgerAccountType::Payable,
                    account: to_meta.name.clone(),
                    party_type: party_type.to_owned(),
                    party: party.to_owned(),
                    due_date: None,
                    voucher_type: "Payment Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_detail_no: None,
                    against_voucher_type: "Payment Entry".to_owned(),
                    against_voucher_no: voucher_no.to_owned(),
                    amount: -unalloc_base,
                    account_currency: to_meta.account_currency.clone(),
                    amount_in_account_currency: -unallocated_acct,
                    cost_center: v.cost_center.clone(),
                    project: v.project.clone(),
                    finance_book: v.finance_book.clone(),
                    delinked: false,
                    remarks: v.remarks.clone(),
                });
            }
        }

        PaymentType::InternalTransfer => {
            if !v.allocations.is_empty() {
                return Err(LedgerError::InvalidVoucherInput(
                    "InternalTransfer tidak boleh memiliki alokasi faktur party".to_owned(),
                ));
            }
            if from_meta.kind.party_ledger_type().is_some()
                || to_meta.kind.party_ledger_type().is_some()
            {
                return Err(LedgerError::InvalidVoucherInput(
                    "InternalTransfer hanya boleh melibatkan akun Kas/Bank non-party".to_owned(),
                ));
            }
            let from_acct = quantize_dp(v.paid_from_amount, 9);
            let from_base = quantize_dp(
                checked_mul(from_acct, v.source_exchange_rate, "transfer from * rate")?,
                base_dp,
            );
            let to_acct = quantize_dp(v.paid_to_amount, 9);
            let to_base = quantize_dp(
                checked_mul(to_acct, v.target_exchange_rate, "transfer to * rate")?,
                base_dp,
            );

            if let Some(e_from) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date: v.posting_date,
                    transaction_date: v.transaction_date,
                    due_date: None,
                    account: from_meta.name.clone(),
                    against: Some(to_meta.name.clone()),
                    party_type: None,
                    party: None,
                    voucher_type: "Payment Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("Internal Transfer".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: None,
                    against_voucher: None,
                    transaction_currency: from_meta.account_currency.clone(),
                    transaction_exchange_rate: v.source_exchange_rate,
                    debit_base: Decimal::ZERO,
                    credit_base: from_base,
                    debit_acct: Decimal::ZERO,
                    credit_acct: from_acct,
                    debit_trx: Decimal::ZERO,
                    credit_trx: from_acct,
                    cost_center: v.cost_center.clone(),
                    project: v.project.clone(),
                    finance_book: v.finance_book.clone(),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: v.remarks.clone(),
                },
                ctx,
            )? {
                gl_entries.push(e_from);
            }

            if let Some(e_to) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date: v.posting_date,
                    transaction_date: v.transaction_date,
                    due_date: None,
                    account: to_meta.name.clone(),
                    against: Some(from_meta.name.clone()),
                    party_type: None,
                    party: None,
                    voucher_type: "Payment Entry".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("Internal Transfer".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: None,
                    against_voucher: None,
                    transaction_currency: to_meta.account_currency.clone(),
                    transaction_exchange_rate: v.target_exchange_rate,
                    debit_base: to_base,
                    credit_base: Decimal::ZERO,
                    debit_acct: to_acct,
                    credit_acct: Decimal::ZERO,
                    debit_trx: to_acct,
                    credit_trx: Decimal::ZERO,
                    cost_center: v.cost_center.clone(),
                    project: v.project.clone(),
                    finance_book: v.finance_book.clone(),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: v.remarks.clone(),
                },
                ctx,
            )? {
                gl_entries.push(e_to);
            }

            // Cross-currency internal transfer FX difference (if explicitly backed by `exchange_gain_loss_account` and no manual deduction covers it)
            if v.deductions.is_empty() && v.exchange_gain_loss_account.is_some() {
                fx_diff_base = checked_sub(to_base, from_base, "transfer fx diff")?;
            }
        }
    }

    // Deductions / write-offs (`> 0` -> Debit; `< 0` -> Credit)
    for ded in &v.deductions {
        let amt = quantize_dp(ded.amount_base, base_dp);
        if amt.is_zero() {
            continue;
        }
        let ded_meta = resolve_postable_account(&ded.account, ctx)?;
        if !ded_meta
            .account_currency
            .eq_ignore_ascii_case(&ctx.base_currency)
        {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "akun potongan/write-off '{}' harus bermata uang dasar ({})",
                ded_meta.name, ctx.base_currency
            )));
        }
        let (dr_b, cr_b) = if amt > Decimal::ZERO {
            (amt, Decimal::ZERO)
        } else {
            (Decimal::ZERO, amt.abs())
        };
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: v.transaction_date,
                due_date: None,
                account: ded_meta.name.clone(),
                against: v.party.clone(),
                party_type: None,
                party: None,
                voucher_type: "Payment Entry".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: Some("Deduction".to_owned()),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: ctx.base_currency.clone(),
                transaction_exchange_rate: Decimal::ONE,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_b,
                credit_acct: cr_b,
                debit_trx: dr_b,
                credit_trx: cr_b,
                cost_center: ded.cost_center.clone().or_else(|| v.cost_center.clone()),
                project: ded.project.clone().or_else(|| v.project.clone()),
                finance_book: v.finance_book.clone(),
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: ded.description.clone().or_else(|| v.remarks.clone()),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    // Realized FX Gain/Loss (`fx_diff_base > 0` means net Debit > Credit so post Credit Gain; `< 0` post Debit Loss)
    if !fx_diff_base.is_zero() {
        let fx_acc_name = v.exchange_gain_loss_account.as_deref().ok_or_else(|| {
            LedgerError::InvalidVoucherInput(format!(
                "terdapat selisih kurs realisasi ({fx_diff_base}) tetapi exchange_gain_loss_account belum diatur"
            ))
        })?;
        let fx_meta = resolve_postable_account(fx_acc_name, ctx)?;
        if !fx_meta
            .account_currency
            .eq_ignore_ascii_case(&ctx.base_currency)
        {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "exchange_gain_loss_account '{}' harus bermata uang dasar ({})",
                fx_meta.name, ctx.base_currency
            )));
        }
        let (dr_b, cr_b) = if fx_diff_base > Decimal::ZERO {
            (Decimal::ZERO, fx_diff_base)
        } else {
            (fx_diff_base.abs(), Decimal::ZERO)
        };
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: v.transaction_date,
                due_date: None,
                account: fx_meta.name.clone(),
                against: v.party.clone(),
                party_type: None,
                party: None,
                voucher_type: "Payment Entry".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: Some("Exchange Gain/Loss".to_owned()),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: ctx.base_currency.clone(),
                transaction_exchange_rate: Decimal::ONE,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_b,
                credit_acct: cr_b,
                debit_trx: dr_b,
                credit_trx: cr_b,
                cost_center: v.cost_center.clone(),
                project: v.project.clone(),
                finance_book: v.finance_book.clone(),
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: Some("Laba/Rugi selisih kurs realisasi".to_owned()),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    finalize_and_balance_plan(
        "Payment Entry",
        voucher_no,
        v.posting_date,
        gl_entries,
        ple_entries,
        None,
        ctx,
    )
}

fn plan_bank_transaction_reconcile(
    v: &BankTransactionReconcileVoucher,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_no = require_non_empty(&v.voucher_no, "voucher_no")?;
    if v.counterpart_lines.is_empty() {
        return Err(LedgerError::InvalidVoucherInput(
            "rekonsiliasi Bank Transaction wajib memiliki minimal satu baris lawan".to_owned(),
        ));
    }
    if v.bank_exchange_rate <= Decimal::ZERO {
        return Err(LedgerError::InvalidVoucherInput(
            "bank_exchange_rate harus > 0".to_owned(),
        ));
    }
    let bank_meta = resolve_postable_account(&v.bank_account, ctx)?;
    if !bank_meta.kind.is_cash_or_bank() {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "bank_account '{}' harus bertipe Bank atau Cash",
            bank_meta.name
        )));
    }
    if bank_meta
        .account_currency
        .eq_ignore_ascii_case(&ctx.base_currency)
        && v.bank_exchange_rate != Decimal::ONE
    {
        return Err(LedgerError::InvalidVoucherInput(
            "bank_exchange_rate untuk akun bermata uang dasar harus 1".to_owned(),
        ));
    }

    let base_dp = ctx.clamped_base_precision();
    let mut gl_entries = Vec::new();
    let mut ple_entries = Vec::new();
    let mut net_bank_dr_minus_cr_acct = Decimal::ZERO;
    let mut net_bank_dr_minus_cr_base = Decimal::ZERO;

    for (idx, line) in v.counterpart_lines.iter().enumerate() {
        if line.amount_in_bank_currency <= Decimal::ZERO {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris {}: amount_in_bank_currency harus > 0",
                idx + 1
            )));
        }
        let cp_meta = resolve_postable_account(&line.account, ctx)?;
        let amt_bank_curr = quantize_dp(line.amount_in_bank_currency, 9);
        let amt_base = quantize_dp(
            checked_mul(amt_bank_curr, v.bank_exchange_rate, "bank reconcile * rate")?,
            base_dp,
        );
        let amt_cp_acct = account_currency_amount_for_trx(
            cp_meta,
            amt_base,
            amt_bank_curr,
            &bank_meta.account_currency,
            ctx,
        )?;

        let (dr_b, cr_b, dr_a, cr_a, dr_t, cr_t) = match line.side {
            EntrySide::Debit => {
                // Counterpart is Debited -> Bank is Credited
                net_bank_dr_minus_cr_acct =
                    checked_sub(net_bank_dr_minus_cr_acct, amt_bank_curr, "net_bank_acct")?;
                net_bank_dr_minus_cr_base =
                    checked_sub(net_bank_dr_minus_cr_base, amt_base, "net_bank_base")?;
                (
                    amt_base,
                    Decimal::ZERO,
                    amt_cp_acct,
                    Decimal::ZERO,
                    amt_bank_curr,
                    Decimal::ZERO,
                )
            }
            EntrySide::Credit => {
                // Counterpart is Credited -> Bank is Debited
                net_bank_dr_minus_cr_acct =
                    checked_add(net_bank_dr_minus_cr_acct, amt_bank_curr, "net_bank_acct")?;
                net_bank_dr_minus_cr_base =
                    checked_add(net_bank_dr_minus_cr_base, amt_base, "net_bank_base")?;
                (
                    Decimal::ZERO,
                    amt_base,
                    Decimal::ZERO,
                    amt_cp_acct,
                    Decimal::ZERO,
                    amt_bank_curr,
                )
            }
        };

        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: Some(v.posting_date),
                due_date: None,
                account: cp_meta.name.clone(),
                against: Some(bank_meta.name.clone()),
                party_type: line.party_type.clone(),
                party: line.party.clone(),
                voucher_type: "Bank Transaction".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: Some("Bank Reconciliation".to_owned()),
                voucher_detail_no: line.detail_no.clone(),
                against_voucher_type: line.against_voucher_type.clone(),
                against_voucher: line.against_voucher_no.clone(),
                transaction_currency: bank_meta.account_currency.clone(),
                transaction_exchange_rate: v.bank_exchange_rate,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_a,
                credit_acct: cr_a,
                debit_trx: dr_t,
                credit_trx: cr_t,
                cost_center: line.cost_center.clone(),
                project: line.project.clone(),
                finance_book: v.finance_book.clone(),
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: line.remarks.clone().or_else(|| v.remarks.clone()),
            },
            ctx,
        )? {
            if let Some(ple_kind) = cp_meta.kind.party_ledger_type() {
                let against_vtype = line
                    .against_voucher_type
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Bank Transaction")
                    .to_owned();
                let against_vno = line
                    .against_voucher_no
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(voucher_no)
                    .to_owned();
                let (ple_amt, ple_acct) = match ple_kind {
                    PartyLedgerAccountType::Receivable => (
                        checked_sub(dr_b, cr_b, "bt recv ple")?,
                        checked_sub(dr_a, cr_a, "bt recv ple acct")?,
                    ),
                    PartyLedgerAccountType::Payable => (
                        checked_sub(cr_b, dr_b, "bt pay ple")?,
                        checked_sub(cr_a, dr_a, "bt pay ple acct")?,
                    ),
                };
                ple_entries.push(PlannedPaymentLedgerEntry {
                    posting_date: v.posting_date,
                    company: ctx.company.clone(),
                    account_type: ple_kind,
                    account: cp_meta.name.clone(),
                    party_type: entry.party_type.clone().unwrap_or_default(),
                    party: entry.party.clone().unwrap_or_default(),
                    due_date: None,
                    voucher_type: "Bank Transaction".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_detail_no: line.detail_no.clone(),
                    against_voucher_type: against_vtype,
                    against_voucher_no: against_vno,
                    amount: ple_amt,
                    account_currency: cp_meta.account_currency.clone(),
                    amount_in_account_currency: ple_acct,
                    cost_center: line.cost_center.clone(),
                    project: line.project.clone(),
                    finance_book: v.finance_book.clone(),
                    delinked: false,
                    remarks: entry.remarks.clone(),
                });
            }
            gl_entries.push(entry);
        }
    }

    if !net_bank_dr_minus_cr_base.is_zero() || !net_bank_dr_minus_cr_acct.is_zero() {
        let (b_dr_b, b_cr_b, b_dr_a, b_cr_a) = if net_bank_dr_minus_cr_base >= Decimal::ZERO {
            (
                net_bank_dr_minus_cr_base,
                Decimal::ZERO,
                net_bank_dr_minus_cr_acct.max(Decimal::ZERO),
                Decimal::ZERO,
            )
        } else {
            (
                Decimal::ZERO,
                net_bank_dr_minus_cr_base.abs(),
                Decimal::ZERO,
                net_bank_dr_minus_cr_acct.abs(),
            )
        };
        if let Some(bank_entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: Some(v.posting_date),
                due_date: None,
                account: bank_meta.name.clone(),
                against: v.counterpart_lines.first().map(|l| l.account.clone()),
                party_type: None,
                party: None,
                voucher_type: "Bank Transaction".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: Some("Bank Reconciliation".to_owned()),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: bank_meta.account_currency.clone(),
                transaction_exchange_rate: v.bank_exchange_rate,
                debit_base: b_dr_b,
                credit_base: b_cr_b,
                debit_acct: b_dr_a,
                credit_acct: b_cr_a,
                debit_trx: b_dr_a,
                credit_trx: b_cr_a,
                cost_center: v
                    .counterpart_lines
                    .first()
                    .and_then(|l| l.cost_center.clone()),
                project: None,
                finance_book: v.finance_book.clone(),
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: v.remarks.clone(),
            },
            ctx,
        )? {
            gl_entries.push(bank_entry);
        }
    }

    finalize_and_balance_plan(
        "Bank Transaction",
        voucher_no,
        v.posting_date,
        gl_entries,
        ple_entries,
        Some(&bank_meta.account_currency),
        ctx,
    )
}

fn plan_period_closing_voucher(
    v: &PeriodClosingVoucherInput,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_no = require_non_empty(&v.voucher_no, "voucher_no")?;
    let _fiscal_year = require_non_empty(&v.fiscal_year, "fiscal_year")?;
    let closing_meta = resolve_postable_account(&v.closing_account_head, ctx)?;
    if closing_meta.report_type != AccountReportType::BalanceSheet {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "closing_account_head '{}' harus merupakan akun Neraca (Liability/Equity), bukan Laba Rugi",
            closing_meta.name
        )));
    }
    if !closing_meta
        .account_currency
        .eq_ignore_ascii_case(&ctx.base_currency)
    {
        return Err(LedgerError::InvalidVoucherInput(format!(
            "closing_account_head '{}' harus bermata uang dasar ({})",
            closing_meta.name, ctx.base_currency
        )));
    }

    let mut gl_entries = Vec::new();
    // Net sum of `(closing_debit - closing_credit)` posted across P&L rows; closing_account_head takes the opposite!
    let mut sum_pl_closing_dr_minus_cr = Decimal::ZERO;

    for row in &v.pl_balances {
        if row.net_debit_minus_credit_base.is_zero() {
            continue;
        }
        let pl_meta = resolve_postable_account(&row.account, ctx)?;
        if pl_meta.report_type != AccountReportType::ProfitAndLoss {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "Period Closing Voucher hanya boleh menutup akun Laba Rugi, ditemukan '{}' ({})",
                pl_meta.name, pl_meta.report_type
            )));
        }

        // If the P&L account currently has net Debit (`> 0`, e.g. Expense), we CREDIT it to zero it out.
        // If it has net Credit (`< 0`, e.g. Income), we DEBIT it to zero it out.
        let (dr_b, cr_b) = if row.net_debit_minus_credit_base > Decimal::ZERO {
            (
                Decimal::ZERO,
                quantize_dp(row.net_debit_minus_credit_base, 9),
            )
        } else {
            (
                quantize_dp(row.net_debit_minus_credit_base.abs(), 9),
                Decimal::ZERO,
            )
        };
        let acct_mag = if pl_meta
            .account_currency
            .eq_ignore_ascii_case(&ctx.base_currency)
        {
            row.net_debit_minus_credit_base.abs()
        } else {
            row.net_debit_minus_credit_account_currency.abs()
        };
        let (dr_a, cr_a) = if dr_b > Decimal::ZERO {
            (quantize_dp(acct_mag, 9), Decimal::ZERO)
        } else {
            (Decimal::ZERO, quantize_dp(acct_mag, 9))
        };

        sum_pl_closing_dr_minus_cr = checked_add(
            sum_pl_closing_dr_minus_cr,
            checked_sub(dr_b, cr_b, "pl dr - cr")?,
            "sum_pl_closing_dr_minus_cr",
        )?;

        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: Some(v.posting_date),
                due_date: None,
                account: pl_meta.name.clone(),
                against: Some(closing_meta.name.clone()),
                party_type: None,
                party: None,
                voucher_type: "Period Closing Voucher".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: Some("Period Closing".to_owned()),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: ctx.base_currency.clone(),
                transaction_exchange_rate: Decimal::ONE,
                debit_base: dr_b,
                credit_base: cr_b,
                debit_acct: dr_a,
                credit_acct: cr_a,
                debit_trx: dr_b,
                credit_trx: cr_b,
                cost_center: row.cost_center.clone().or_else(|| v.cost_center.clone()),
                project: row.project.clone(),
                finance_book: row.finance_book.clone().or_else(|| v.finance_book.clone()),
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: v
                    .remarks
                    .clone()
                    .or_else(|| Some(format!("Tutup buku tahun fiskal {}", v.fiscal_year))),
            },
            ctx,
        )? {
            gl_entries.push(entry);
        }
    }

    if gl_entries.is_empty() {
        return Err(LedgerError::InvalidVoucherInput(
            "tidak ada saldo akun Laba Rugi non-nol untuk ditutup".to_owned(),
        ));
    }

    // Counterpart on `closing_account_head`: if P&L closing entries had net Debit > Credit (i.e. Net Profit!),
    // we CREDIT `closing_account_head` (Retained Earnings increases!). If Net Loss, we DEBIT `closing_account_head`.
    if !sum_pl_closing_dr_minus_cr.is_zero() {
        let (c_dr, c_cr) = if sum_pl_closing_dr_minus_cr > Decimal::ZERO {
            (Decimal::ZERO, sum_pl_closing_dr_minus_cr)
        } else {
            (sum_pl_closing_dr_minus_cr.abs(), Decimal::ZERO)
        };
        if let Some(mut closing_entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: Some(v.posting_date),
                due_date: None,
                account: closing_meta.name.clone(),
                against: Some("Ikhtisar Laba Rugi".to_owned()),
                party_type: None,
                party: None,
                voucher_type: "Period Closing Voucher".to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: Some("Period Closing".to_owned()),
                voucher_detail_no: None,
                against_voucher_type: None,
                against_voucher: None,
                transaction_currency: ctx.base_currency.clone(),
                transaction_exchange_rate: Decimal::ONE,
                debit_base: c_dr,
                credit_base: c_cr,
                debit_acct: c_dr,
                credit_acct: c_cr,
                debit_trx: c_dr,
                credit_trx: c_cr,
                cost_center: v.cost_center.clone(),
                project: None,
                finance_book: v.finance_book.clone(),
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: v
                    .remarks
                    .clone()
                    .or_else(|| Some(format!("Tutup buku tahun fiskal {}", v.fiscal_year))),
            },
            ctx,
        )? {
            closing_entry.fiscal_year = Some(v.fiscal_year.clone());
            gl_entries.push(closing_entry);
        }
    }
    for row in &mut gl_entries {
        row.fiscal_year = Some(v.fiscal_year.clone());
    }

    finalize_and_balance_plan(
        "Period Closing Voucher",
        voucher_no,
        v.posting_date,
        gl_entries,
        Vec::new(),
        Some(&ctx.base_currency),
        ctx,
    )
}

fn plan_payment_reconciliation(
    v: &PaymentReconciliationVoucher,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_no = require_non_empty(&v.voucher_no, "voucher_no")?;
    let party_type = require_non_empty(&v.party_type, "party_type")?;
    let party = require_non_empty(&v.party, "party")?;
    if v.allocations.is_empty() {
        return Err(LedgerError::InvalidVoucherInput(
            "Payment Reconciliation wajib memiliki minimal satu alokasi".to_owned(),
        ));
    }

    let party_meta = resolve_postable_account(&v.party_account, ctx)?;
    let ple_kind = party_meta.kind.party_ledger_type().ok_or_else(|| {
        LedgerError::InvalidVoucherInput(format!(
            "party_account '{}' harus bertipe Receivable atau Payable",
            party_meta.name
        ))
    })?;

    let base_dp = ctx.clamped_base_precision();
    let mut gl_entries = Vec::new();
    let mut ple_entries = Vec::new();

    for (idx, alloc) in v.allocations.iter().enumerate() {
        if alloc.allocated_amount_in_account_currency <= Decimal::ZERO
            || alloc.payment_amount_base <= Decimal::ZERO
            || alloc.invoice_amount_base <= Decimal::ZERO
        {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "alokasi rekonsiliasi baris {}: nominal harus > 0",
                idx + 1
            )));
        }
        let pay_vtype = require_non_empty(&alloc.payment_voucher_type, "payment_voucher_type")?;
        let pay_vno = require_non_empty(&alloc.payment_voucher_no, "payment_voucher_no")?;
        let inv_vtype = require_non_empty(&alloc.invoice_voucher_type, "invoice_voucher_type")?;
        let inv_vno = require_non_empty(&alloc.invoice_voucher_no, "invoice_voucher_no")?;

        let amt_acct = quantize_dp(alloc.allocated_amount_in_account_currency, 9);
        let pay_base = quantize_dp(alloc.payment_amount_base, base_dp);
        let inv_base = quantize_dp(alloc.invoice_amount_base, base_dp);

        // 1. Reduce unallocated advance credit on `payment_voucher` (`+pay_base` offsets original `-pay_base`).
        ple_entries.push(PlannedPaymentLedgerEntry {
            posting_date: v.posting_date,
            company: ctx.company.clone(),
            account_type: ple_kind,
            account: party_meta.name.clone(),
            party_type: party_type.to_owned(),
            party: party.to_owned(),
            due_date: None,
            voucher_type: "Process Payment Reconciliation".to_owned(),
            voucher_no: voucher_no.to_owned(),
            voucher_detail_no: None,
            against_voucher_type: pay_vtype.to_owned(),
            against_voucher_no: pay_vno.to_owned(),
            amount: pay_base,
            account_currency: party_meta.account_currency.clone(),
            amount_in_account_currency: amt_acct,
            cost_center: alloc.cost_center.clone().or_else(|| v.cost_center.clone()),
            project: None,
            finance_book: v.finance_book.clone(),
            delinked: false,
            remarks: v.remarks.clone(),
        });

        // 2. Apply settlement against open `invoice_voucher` (`-inv_base` offsets invoice `+inv_base`).
        ple_entries.push(PlannedPaymentLedgerEntry {
            posting_date: v.posting_date,
            company: ctx.company.clone(),
            account_type: ple_kind,
            account: party_meta.name.clone(),
            party_type: party_type.to_owned(),
            party: party.to_owned(),
            due_date: alloc.due_date,
            voucher_type: "Process Payment Reconciliation".to_owned(),
            voucher_no: voucher_no.to_owned(),
            voucher_detail_no: None,
            against_voucher_type: inv_vtype.to_owned(),
            against_voucher_no: inv_vno.to_owned(),
            amount: -inv_base,
            account_currency: party_meta.account_currency.clone(),
            amount_in_account_currency: -amt_acct,
            cost_center: alloc.cost_center.clone().or_else(|| v.cost_center.clone()),
            project: None,
            finance_book: v.finance_book.clone(),
            delinked: false,
            remarks: v.remarks.clone(),
        });

        // 3. If `inv_base != pay_base`, post realized FX Gain/Loss in base currency (`acct = 0`) so party GL matches PLE net change!
        let fx_delta = checked_sub(inv_base, pay_base, "reconcile fx delta")?;
        if !fx_delta.is_zero() {
            let fx_acc_name = v.exchange_gain_loss_account.as_deref().ok_or_else(|| {
                LedgerError::InvalidVoucherInput(
                    "rekonsiliasi pembayaran lintas kurs membutuhkan exchange_gain_loss_account"
                        .to_owned(),
                )
            })?;
            let fx_meta = resolve_postable_account(fx_acc_name, ctx)?;
            // For Receivable: net PLE change is `pay_base - inv_base = -fx_delta`.
            // Since Receivable PLE = `Dr - Cr`, if `inv_base > pay_base` (`fx_delta > 0`), Receivable needs `Cr fx_delta` and FX Loss `Dr fx_delta`!
            // For Payable: net PLE change is `pay_base - inv_base = -fx_delta`, and Payable PLE = `Cr - Dr`, so if `inv_base > pay_base`, Payable needs `Dr fx_delta` and FX Gain `Cr fx_delta`!
            let party_needs_credit = match ple_kind {
                PartyLedgerAccountType::Receivable => fx_delta > Decimal::ZERO,
                PartyLedgerAccountType::Payable => fx_delta < Decimal::ZERO,
            };
            let mag = fx_delta.abs();
            let (p_dr, p_cr, fx_dr, fx_cr) = if party_needs_credit {
                (Decimal::ZERO, mag, mag, Decimal::ZERO)
            } else {
                (mag, Decimal::ZERO, Decimal::ZERO, mag)
            };

            if let Some(e_party) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date: v.posting_date,
                    transaction_date: Some(v.posting_date),
                    due_date: alloc.due_date,
                    account: party_meta.name.clone(),
                    against: Some(fx_meta.name.clone()),
                    party_type: Some(party_type.to_owned()),
                    party: Some(party.to_owned()),
                    voucher_type: "Process Payment Reconciliation".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("Exchange Gain/Loss".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: Some(inv_vtype.to_owned()),
                    against_voucher: Some(inv_vno.to_owned()),
                    transaction_currency: ctx.base_currency.clone(),
                    transaction_exchange_rate: Decimal::ONE,
                    debit_base: p_dr,
                    credit_base: p_cr,
                    debit_acct: Decimal::ZERO,
                    credit_acct: Decimal::ZERO,
                    debit_trx: p_dr,
                    credit_trx: p_cr,
                    cost_center: alloc.cost_center.clone().or_else(|| v.cost_center.clone()),
                    project: None,
                    finance_book: v.finance_book.clone(),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: Some("Selisih kurs rekonsiliasi uang muka".to_owned()),
                },
                ctx,
            )? {
                gl_entries.push(e_party);
            }
            if let Some(e_fx) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date: v.posting_date,
                    transaction_date: Some(v.posting_date),
                    due_date: None,
                    account: fx_meta.name.clone(),
                    against: Some(party.to_owned()),
                    party_type: None,
                    party: None,
                    voucher_type: "Process Payment Reconciliation".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("Exchange Gain/Loss".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: None,
                    against_voucher: None,
                    transaction_currency: ctx.base_currency.clone(),
                    transaction_exchange_rate: Decimal::ONE,
                    debit_base: fx_dr,
                    credit_base: fx_cr,
                    debit_acct: fx_dr,
                    credit_acct: fx_cr,
                    debit_trx: fx_dr,
                    credit_trx: fx_cr,
                    cost_center: alloc.cost_center.clone().or_else(|| v.cost_center.clone()),
                    project: None,
                    finance_book: v.finance_book.clone(),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: Some("Selisih kurs rekonsiliasi uang muka".to_owned()),
                },
                ctx,
            )? {
                gl_entries.push(e_fx);
            }
        }
    }

    finalize_and_balance_plan(
        "Process Payment Reconciliation",
        voucher_no,
        v.posting_date,
        gl_entries,
        ple_entries,
        None,
        ctx,
    )
}

fn plan_unreconcile_payment(
    v: &UnreconcilePaymentVoucher,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_no = require_non_empty(&v.voucher_no, "voucher_no")?;
    let party_type = require_non_empty(&v.party_type, "party_type")?;
    let party = require_non_empty(&v.party, "party")?;
    if v.lines.is_empty() {
        return Err(LedgerError::InvalidVoucherInput(
            "Unreconcile Payment wajib memiliki minimal satu baris pelepasan alokasi".to_owned(),
        ));
    }

    let party_meta = resolve_postable_account(&v.party_account, ctx)?;
    let ple_kind = party_meta.kind.party_ledger_type().ok_or_else(|| {
        LedgerError::InvalidVoucherInput(format!(
            "party_account '{}' harus bertipe Receivable atau Payable",
            party_meta.name
        ))
    })?;

    let base_dp = ctx.clamped_base_precision();
    let mut gl_entries = Vec::new();
    let mut ple_entries = Vec::new();

    for (idx, line) in v.lines.iter().enumerate() {
        if line.amount_in_account_currency <= Decimal::ZERO
            || line.payment_amount_base <= Decimal::ZERO
            || line.invoice_amount_base <= Decimal::ZERO
        {
            return Err(LedgerError::InvalidVoucherInput(format!(
                "baris unreconcile {}: nominal harus > 0",
                idx + 1
            )));
        }
        let pay_vtype = require_non_empty(&line.payment_voucher_type, "payment_voucher_type")?;
        let pay_vno = require_non_empty(&line.payment_voucher_no, "payment_voucher_no")?;
        let inv_vtype = require_non_empty(&line.invoice_voucher_type, "invoice_voucher_type")?;
        let inv_vno = require_non_empty(&line.invoice_voucher_no, "invoice_voucher_no")?;

        let amt_acct = quantize_dp(line.amount_in_account_currency, 9);
        let pay_base = quantize_dp(line.payment_amount_base, base_dp);
        let inv_base = quantize_dp(line.invoice_amount_base, base_dp);

        // 1. Re-open invoice outstanding (`+inv_base`).
        ple_entries.push(PlannedPaymentLedgerEntry {
            posting_date: v.posting_date,
            company: ctx.company.clone(),
            account_type: ple_kind,
            account: party_meta.name.clone(),
            party_type: party_type.to_owned(),
            party: party.to_owned(),
            due_date: line.due_date,
            voucher_type: "Unreconcile Payment".to_owned(),
            voucher_no: voucher_no.to_owned(),
            voucher_detail_no: None,
            against_voucher_type: inv_vtype.to_owned(),
            against_voucher_no: inv_vno.to_owned(),
            amount: inv_base,
            account_currency: party_meta.account_currency.clone(),
            amount_in_account_currency: amt_acct,
            cost_center: line.cost_center.clone().or_else(|| v.cost_center.clone()),
            project: None,
            finance_book: v.finance_book.clone(),
            delinked: false,
            remarks: v.remarks.clone(),
        });

        // 2. Restore unallocated advance on payment voucher (`-pay_base`).
        ple_entries.push(PlannedPaymentLedgerEntry {
            posting_date: v.posting_date,
            company: ctx.company.clone(),
            account_type: ple_kind,
            account: party_meta.name.clone(),
            party_type: party_type.to_owned(),
            party: party.to_owned(),
            due_date: None,
            voucher_type: "Unreconcile Payment".to_owned(),
            voucher_no: voucher_no.to_owned(),
            voucher_detail_no: None,
            against_voucher_type: pay_vtype.to_owned(),
            against_voucher_no: pay_vno.to_owned(),
            amount: -pay_base,
            account_currency: party_meta.account_currency.clone(),
            amount_in_account_currency: -amt_acct,
            cost_center: line.cost_center.clone().or_else(|| v.cost_center.clone()),
            project: None,
            finance_book: v.finance_book.clone(),
            delinked: false,
            remarks: v.remarks.clone(),
        });

        // 3. Reverse prior FX Gain/Loss if `inv_base != pay_base`.
        let fx_delta = checked_sub(inv_base, pay_base, "unreconcile fx delta")?;
        if !fx_delta.is_zero() {
            let fx_acc_name = v.exchange_gain_loss_account.as_deref().ok_or_else(|| {
                LedgerError::InvalidVoucherInput(
                    "unreconcile pembayaran lintas kurs membutuhkan exchange_gain_loss_account"
                        .to_owned(),
                )
            })?;
            let fx_meta = resolve_postable_account(fx_acc_name, ctx)?;
            let party_needs_debit = match ple_kind {
                PartyLedgerAccountType::Receivable => fx_delta > Decimal::ZERO,
                PartyLedgerAccountType::Payable => fx_delta < Decimal::ZERO,
            };
            let mag = fx_delta.abs();
            let (p_dr, p_cr, fx_dr, fx_cr) = if party_needs_debit {
                (mag, Decimal::ZERO, Decimal::ZERO, mag)
            } else {
                (Decimal::ZERO, mag, mag, Decimal::ZERO)
            };

            if let Some(e_party) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date: v.posting_date,
                    transaction_date: Some(v.posting_date),
                    due_date: line.due_date,
                    account: party_meta.name.clone(),
                    against: Some(fx_meta.name.clone()),
                    party_type: Some(party_type.to_owned()),
                    party: Some(party.to_owned()),
                    voucher_type: "Unreconcile Payment".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("Unreconcile FX Reversal".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: Some(inv_vtype.to_owned()),
                    against_voucher: Some(inv_vno.to_owned()),
                    transaction_currency: ctx.base_currency.clone(),
                    transaction_exchange_rate: Decimal::ONE,
                    debit_base: p_dr,
                    credit_base: p_cr,
                    debit_acct: Decimal::ZERO,
                    credit_acct: Decimal::ZERO,
                    debit_trx: p_dr,
                    credit_trx: p_cr,
                    cost_center: line.cost_center.clone().or_else(|| v.cost_center.clone()),
                    project: None,
                    finance_book: v.finance_book.clone(),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: Some("Pembalikan selisih kurs pelepasan alokasi".to_owned()),
                },
                ctx,
            )? {
                gl_entries.push(e_party);
            }
            if let Some(e_fx) = build_validated_gl_entry(
                GlRowDraft {
                    posting_date: v.posting_date,
                    transaction_date: Some(v.posting_date),
                    due_date: None,
                    account: fx_meta.name.clone(),
                    against: Some(party.to_owned()),
                    party_type: None,
                    party: None,
                    voucher_type: "Unreconcile Payment".to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_subtype: Some("Unreconcile FX Reversal".to_owned()),
                    voucher_detail_no: None,
                    against_voucher_type: None,
                    against_voucher: None,
                    transaction_currency: ctx.base_currency.clone(),
                    transaction_exchange_rate: Decimal::ONE,
                    debit_base: fx_dr,
                    credit_base: fx_cr,
                    debit_acct: fx_dr,
                    credit_acct: fx_cr,
                    debit_trx: fx_dr,
                    credit_trx: fx_cr,
                    cost_center: line.cost_center.clone().or_else(|| v.cost_center.clone()),
                    project: None,
                    finance_book: v.finance_book.clone(),
                    is_opening: YesNoFlag::No,
                    is_advance: YesNoFlag::No,
                    remarks: Some("Pembalikan selisih kurs pelepasan alokasi".to_owned()),
                },
                ctx,
            )? {
                gl_entries.push(e_fx);
            }
        }
    }

    finalize_and_balance_plan(
        "Unreconcile Payment",
        voucher_no,
        v.posting_date,
        gl_entries,
        ple_entries,
        None,
        ctx,
    )
}

fn plan_repost_ledger(
    v: &RepostLedgerVoucher,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    let voucher_type = require_non_empty(&v.voucher_type, "voucher_type")?;
    let voucher_no = require_non_empty(&v.voucher_no, "voucher_no")?;
    if v.lines.is_empty() {
        return Err(LedgerError::InvalidVoucherInput(
            "RepostLedger wajib memiliki minimal satu baris jurnal".to_owned(),
        ));
    }

    let mut gl_entries = Vec::with_capacity(v.lines.len());
    let mut ple_entries = Vec::new();

    for line in &v.lines {
        let meta = resolve_postable_account(&line.account, ctx)?;
        let dr = quantize_dp(line.debit_base, 9);
        let cr = quantize_dp(line.credit_base, 9);
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: v.posting_date,
                transaction_date: Some(v.posting_date),
                due_date: None,
                account: meta.name.clone(),
                against: line.against.clone(),
                party_type: line.party_type.clone(),
                party: line.party.clone(),
                voucher_type: voucher_type.to_owned(),
                voucher_no: voucher_no.to_owned(),
                voucher_subtype: Some("Repost Adjustment".to_owned()),
                voucher_detail_no: None,
                against_voucher_type: line.against_voucher_type.clone(),
                against_voucher: line.against_voucher_no.clone(),
                transaction_currency: ctx.base_currency.clone(),
                transaction_exchange_rate: Decimal::ONE,
                debit_base: dr,
                credit_base: cr,
                debit_acct: dr,
                credit_acct: cr,
                debit_trx: dr,
                credit_trx: cr,
                cost_center: line.cost_center.clone(),
                project: line.project.clone(),
                finance_book: v.finance_book.clone(),
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: line.remarks.clone().or_else(|| v.remarks.clone()),
            },
            ctx,
        )? {
            if let Some(ple_kind) = meta.kind.party_ledger_type() {
                let against_vtype = line
                    .against_voucher_type
                    .as_deref()
                    .unwrap_or(voucher_type)
                    .to_owned();
                let against_vno = line
                    .against_voucher_no
                    .as_deref()
                    .unwrap_or(voucher_no)
                    .to_owned();
                let ple_amt = match ple_kind {
                    PartyLedgerAccountType::Receivable => checked_sub(dr, cr, "repost recv ple")?,
                    PartyLedgerAccountType::Payable => checked_sub(cr, dr, "repost pay ple")?,
                };
                ple_entries.push(PlannedPaymentLedgerEntry {
                    posting_date: v.posting_date,
                    company: ctx.company.clone(),
                    account_type: ple_kind,
                    account: meta.name.clone(),
                    party_type: entry.party_type.clone().unwrap_or_default(),
                    party: entry.party.clone().unwrap_or_default(),
                    due_date: None,
                    voucher_type: voucher_type.to_owned(),
                    voucher_no: voucher_no.to_owned(),
                    voucher_detail_no: None,
                    against_voucher_type: against_vtype,
                    against_voucher_no: against_vno,
                    amount: ple_amt,
                    account_currency: meta.account_currency.clone(),
                    amount_in_account_currency: ple_amt,
                    cost_center: line.cost_center.clone(),
                    project: line.project.clone(),
                    finance_book: v.finance_book.clone(),
                    delinked: false,
                    remarks: entry.remarks.clone(),
                });
            }
            gl_entries.push(entry);
        }
    }

    finalize_and_balance_plan(
        voucher_type,
        voucher_no,
        v.posting_date,
        gl_entries,
        ple_entries,
        Some(&ctx.base_currency),
        ctx,
    )
}

pub(crate) fn plan_submit_impl(
    input: &LedgerVoucherInput,
    ctx: &LedgerContext,
) -> Result<LedgerPostingPlan, LedgerError> {
    validate_frozen_period(input.posting_date(), ctx)?;

    match input {
        LedgerVoucherInput::SalesInvoice(v) => plan_sales_or_pos_invoice(
            "Sales Invoice",
            &v.voucher_no,
            v.posting_date,
            v.transaction_date,
            v.due_date,
            &v.customer,
            &v.debit_to_account,
            &v.currency,
            v.conversion_rate,
            v.is_return,
            v.return_against.as_deref(),
            v.is_pos,
            &v.pos_payments,
            v.pos_change_amount_trx,
            v.pos_change_account.as_deref(),
            v.update_stock,
            v.global_discount_trx,
            v.discount_account.as_deref(),
            &v.lines,
            &v.taxes,
            v.cost_center.as_deref(),
            v.project.as_deref(),
            v.finance_book.as_deref(),
            v.is_opening,
            v.remarks.as_deref(),
            ctx,
        ),
        LedgerVoucherInput::PosInvoice(PosInvoiceVoucher {
            voucher_no,
            posting_date,
            transaction_date,
            due_date,
            customer,
            debit_to_account,
            currency,
            conversion_rate,
            is_return,
            return_against,
            payments,
            change_amount_trx,
            change_account,
            update_stock,
            global_discount_trx,
            discount_account,
            lines,
            taxes,
            cost_center,
            project,
            finance_book,
            remarks,
        }) => plan_sales_or_pos_invoice(
            "POS Invoice",
            voucher_no,
            *posting_date,
            *transaction_date,
            *due_date,
            customer,
            debit_to_account,
            currency,
            *conversion_rate,
            *is_return,
            return_against.as_deref(),
            true,
            payments,
            *change_amount_trx,
            change_account.as_deref(),
            *update_stock,
            *global_discount_trx,
            discount_account.as_deref(),
            lines,
            taxes,
            cost_center.as_deref(),
            project.as_deref(),
            finance_book.as_deref(),
            false,
            remarks.as_deref(),
            ctx,
        ),
        LedgerVoucherInput::PurchaseInvoice(v) => plan_purchase_invoice(v, ctx),
        LedgerVoucherInput::JournalEntry(v) => plan_journal_entry(v, ctx),
        LedgerVoucherInput::PaymentEntry(v) => plan_payment_entry(v, ctx),
        LedgerVoucherInput::BankTransactionReconcile(v) => plan_bank_transaction_reconcile(v, ctx),
        LedgerVoucherInput::PeriodClosingVoucher(v) => plan_period_closing_voucher(v, ctx),
        LedgerVoucherInput::PaymentReconciliation(v) => plan_payment_reconciliation(v, ctx),
        LedgerVoucherInput::UnreconcilePayment(v) => plan_unreconcile_payment(v, ctx),
        LedgerVoucherInput::RepostLedger(v) => plan_repost_ledger(v, ctx),
    }
}

pub(crate) fn plan_cancel_impl(
    existing_gl: &[ExistingGlEntry],
    existing_ple: &[ExistingPaymentLedgerEntry],
    ctx: &LedgerContext,
) -> Result<LedgerCancelPlan, LedgerError> {
    if existing_gl.is_empty() && existing_ple.is_empty() {
        return Err(LedgerError::InvalidCancelInput(
            "tidak ada baris GL maupun Payment Ledger untuk dibatalkan".to_owned(),
        ));
    }

    let mut mark_cancelled_gl_ids = Vec::with_capacity(existing_gl.len());
    let mut reverse_gl_entries = Vec::with_capacity(existing_gl.len());

    let mut sum_orig_dr = Decimal::ZERO;
    let mut sum_orig_cr = Decimal::ZERO;

    for row in existing_gl {
        if row.id.trim().is_empty() {
            return Err(LedgerError::InvalidCancelInput(
                "ID baris GL yang akan dibatalkan tidak boleh kosong".to_owned(),
            ));
        }
        if row.entry.is_cancelled {
            return Err(LedgerError::InvalidCancelInput(format!(
                "baris GL '{}' sudah berstatus is_cancelled = true",
                row.id
            )));
        }
        if row.entry.company != ctx.company {
            return Err(LedgerError::CompanyMismatch {
                expected: ctx.company.clone(),
                found: row.entry.company.clone(),
                context: format!("GL Entry '{}'", row.id),
            });
        }
        validate_frozen_period(row.entry.posting_date, ctx)?;
        if let Some(meta) = ctx.accounts.get(&row.entry.account)
            && meta.freeze_account
            && !ctx.frozen_accounts_modifier_allowed
        {
            return Err(LedgerError::FrozenAccountPosting {
                account: meta.name.clone(),
            });
        }

        sum_orig_dr = checked_add(sum_orig_dr, row.entry.debit, "cancel orig dr")?;
        sum_orig_cr = checked_add(sum_orig_cr, row.entry.credit, "cancel orig cr")?;

        mark_cancelled_gl_ids.push(row.id.clone());
        let orig = &row.entry;
        let cancel_remark = match &orig.remarks {
            Some(r) if !r.trim().is_empty() => Some(format!(
                "Pembatalan {} {}: {r}",
                orig.voucher_type, orig.voucher_no
            )),
            _ => Some(format!(
                "Pembatalan {} {}",
                orig.voucher_type, orig.voucher_no
            )),
        };

        reverse_gl_entries.push(PlannedGlEntry {
            posting_date: orig.posting_date,
            transaction_date: orig.transaction_date,
            fiscal_year: orig.fiscal_year.clone(),
            due_date: orig.due_date,
            company: orig.company.clone(),
            account: orig.account.clone(),
            account_currency: orig.account_currency.clone(),
            against: orig.against.clone(),
            party_type: orig.party_type.clone(),
            party: orig.party.clone(),
            voucher_type: orig.voucher_type.clone(),
            voucher_no: orig.voucher_no.clone(),
            voucher_subtype: orig.voucher_subtype.clone(),
            voucher_detail_no: orig.voucher_detail_no.clone(),
            against_voucher_type: orig.against_voucher_type.clone(),
            against_voucher: orig.against_voucher.clone(),
            transaction_currency: orig.transaction_currency.clone(),
            transaction_exchange_rate: orig.transaction_exchange_rate,
            reporting_currency_exchange_rate: orig.reporting_currency_exchange_rate,
            debit: orig.credit,
            credit: orig.debit,
            debit_in_account_currency: orig.credit_in_account_currency,
            credit_in_account_currency: orig.debit_in_account_currency,
            debit_in_transaction_currency: orig.credit_in_transaction_currency,
            credit_in_transaction_currency: orig.debit_in_transaction_currency,
            debit_in_reporting_currency: orig.credit_in_reporting_currency,
            credit_in_reporting_currency: orig.debit_in_reporting_currency,
            cost_center: orig.cost_center.clone(),
            project: orig.project.clone(),
            finance_book: orig.finance_book.clone(),
            is_opening: orig.is_opening,
            is_advance: orig.is_advance,
            is_cancelled: true,
            remarks: cancel_remark,
        });
    }

    if sum_orig_dr != sum_orig_cr {
        return Err(LedgerError::InvalidCancelInput(format!(
            "jurnal asli yang akan dibatalkan tidak seimbang (debit={sum_orig_dr}, kredit={sum_orig_cr})"
        )));
    }

    let mut mark_delinked_ple_ids = Vec::with_capacity(existing_ple.len());
    let mut reverse_ple_entries = Vec::with_capacity(existing_ple.len());

    for row in existing_ple {
        if row.id.trim().is_empty() {
            return Err(LedgerError::InvalidCancelInput(
                "ID baris Payment Ledger yang akan dibatalkan tidak boleh kosong".to_owned(),
            ));
        }
        if row.entry.delinked {
            return Err(LedgerError::InvalidCancelInput(format!(
                "baris Payment Ledger '{}' sudah berstatus delinked = true",
                row.id
            )));
        }
        if row.entry.company != ctx.company {
            return Err(LedgerError::CompanyMismatch {
                expected: ctx.company.clone(),
                found: row.entry.company.clone(),
                context: format!("Payment Ledger Entry '{}'", row.id),
            });
        }
        validate_frozen_period(row.entry.posting_date, ctx)?;

        mark_delinked_ple_ids.push(row.id.clone());
        let orig = &row.entry;
        reverse_ple_entries.push(PlannedPaymentLedgerEntry {
            posting_date: orig.posting_date,
            company: orig.company.clone(),
            account_type: orig.account_type,
            account: orig.account.clone(),
            party_type: orig.party_type.clone(),
            party: orig.party.clone(),
            due_date: orig.due_date,
            voucher_type: orig.voucher_type.clone(),
            voucher_no: orig.voucher_no.clone(),
            voucher_detail_no: orig.voucher_detail_no.clone(),
            against_voucher_type: orig.against_voucher_type.clone(),
            against_voucher_no: orig.against_voucher_no.clone(),
            amount: normalize_zero(-orig.amount),
            account_currency: orig.account_currency.clone(),
            amount_in_account_currency: normalize_zero(-orig.amount_in_account_currency),
            cost_center: orig.cost_center.clone(),
            project: orig.project.clone(),
            finance_book: orig.finance_book.clone(),
            delinked: true,
            remarks: Some(format!(
                "Pembatalan {} {}",
                orig.voucher_type, orig.voucher_no
            )),
        });
    }

    Ok(LedgerCancelPlan {
        mark_cancelled_gl_ids,
        reverse_gl_entries,
        mark_delinked_ple_ids,
        reverse_ple_entries,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct DeltaBucketKey {
    account: String,
    party_type: Option<String>,
    party: Option<String>,
    cost_center: Option<String>,
    project: Option<String>,
    finance_book: Option<String>,
    against_voucher_type: Option<String>,
    against_voucher: Option<String>,
}

pub(crate) fn plan_delta_gl_impl(
    old_gl: &[PlannedGlEntry],
    new_gl: &[PlannedGlEntry],
    repost_ref: &RepostReference,
    ctx: &LedgerContext,
) -> Result<Vec<PlannedGlEntry>, LedgerError> {
    if repost_ref.company != ctx.company {
        return Err(LedgerError::CompanyMismatch {
            expected: ctx.company.clone(),
            found: repost_ref.company.clone(),
            context: "RepostReference".to_owned(),
        });
    }
    let vtype = repost_ref.voucher_type.trim();
    let vno = repost_ref.voucher_no.trim();
    if vtype.is_empty() || vno.is_empty() {
        return Err(LedgerError::InvalidDeltaInput(
            "RepostReference voucher_type dan voucher_no tidak boleh kosong".to_owned(),
        ));
    }
    validate_frozen_period(repost_ref.posting_date, ctx)?;

    let mut old_dr = Decimal::ZERO;
    let mut old_cr = Decimal::ZERO;
    let mut buckets: BTreeMap<DeltaBucketKey, Decimal> = BTreeMap::new();

    for row in old_gl {
        if row.is_cancelled {
            continue;
        }
        if row.company != ctx.company {
            return Err(LedgerError::CompanyMismatch {
                expected: ctx.company.clone(),
                found: row.company.clone(),
                context: "old_gl".to_owned(),
            });
        }
        old_dr = checked_add(old_dr, row.debit, "old_dr")?;
        old_cr = checked_add(old_cr, row.credit, "old_cr")?;
        let net = checked_sub(row.debit, row.credit, "old row net")?;
        let key = DeltaBucketKey {
            account: row.account.clone(),
            party_type: row.party_type.clone(),
            party: row.party.clone(),
            cost_center: row.cost_center.clone(),
            project: row.project.clone(),
            finance_book: row
                .finance_book
                .clone()
                .or_else(|| repost_ref.finance_book.clone()),
            against_voucher_type: row
                .against_voucher_type
                .clone()
                .or_else(|| Some(row.voucher_type.clone())),
            against_voucher: row
                .against_voucher
                .clone()
                .or_else(|| Some(row.voucher_no.clone())),
        };
        let entry = buckets.entry(key).or_insert(Decimal::ZERO);
        *entry = checked_sub(*entry, net, "bucket - old")?;
    }
    if old_dr != old_cr {
        return Err(LedgerError::InvalidDeltaInput(format!(
            "old_gl tidak seimbang: debit={old_dr}, kredit={old_cr}"
        )));
    }

    let mut new_dr = Decimal::ZERO;
    let mut new_cr = Decimal::ZERO;
    for row in new_gl {
        if row.is_cancelled {
            continue;
        }
        if row.company != ctx.company {
            return Err(LedgerError::CompanyMismatch {
                expected: ctx.company.clone(),
                found: row.company.clone(),
                context: "new_gl".to_owned(),
            });
        }
        new_dr = checked_add(new_dr, row.debit, "new_dr")?;
        new_cr = checked_add(new_cr, row.credit, "new_cr")?;
        let net = checked_sub(row.debit, row.credit, "new row net")?;
        let key = DeltaBucketKey {
            account: row.account.clone(),
            party_type: row.party_type.clone(),
            party: row.party.clone(),
            cost_center: row.cost_center.clone(),
            project: row.project.clone(),
            finance_book: row
                .finance_book
                .clone()
                .or_else(|| repost_ref.finance_book.clone()),
            against_voucher_type: row
                .against_voucher_type
                .clone()
                .or_else(|| Some(row.voucher_type.clone())),
            against_voucher: row
                .against_voucher
                .clone()
                .or_else(|| Some(row.voucher_no.clone())),
        };
        let entry = buckets.entry(key).or_insert(Decimal::ZERO);
        *entry = checked_add(*entry, net, "bucket + new")?;
    }
    if new_dr != new_cr {
        return Err(LedgerError::InvalidDeltaInput(format!(
            "new_gl tidak seimbang: debit={new_dr}, kredit={new_cr}"
        )));
    }

    let mut out = Vec::new();
    let mut sum_delta_dr = Decimal::ZERO;
    let mut sum_delta_cr = Decimal::ZERO;

    for (key, delta) in buckets {
        let delta = quantize_dp(delta, 9);
        if delta.is_zero() {
            continue;
        }
        let (dr, cr) = if delta > Decimal::ZERO {
            (delta, Decimal::ZERO)
        } else {
            (Decimal::ZERO, delta.abs())
        };
        if let Some(entry) = build_validated_gl_entry(
            GlRowDraft {
                posting_date: repost_ref.posting_date,
                transaction_date: Some(repost_ref.posting_date),
                due_date: None,
                account: key.account,
                against: None,
                party_type: key.party_type,
                party: key.party,
                voucher_type: vtype.to_owned(),
                voucher_no: vno.to_owned(),
                voucher_subtype: Some("Delta Adjustment GL".to_owned()),
                voucher_detail_no: None,
                against_voucher_type: key.against_voucher_type,
                against_voucher: key.against_voucher,
                transaction_currency: ctx.base_currency.clone(),
                transaction_exchange_rate: Decimal::ONE,
                debit_base: dr,
                credit_base: cr,
                debit_acct: dr,
                credit_acct: cr,
                debit_trx: dr,
                credit_trx: cr,
                cost_center: key.cost_center,
                project: key.project,
                finance_book: key.finance_book,
                is_opening: YesNoFlag::No,
                is_advance: YesNoFlag::No,
                remarks: repost_ref
                    .remarks
                    .clone()
                    .or_else(|| Some(format!("Delta Adjustment GL via {vtype} {vno}"))),
            },
            ctx,
        )? {
            sum_delta_dr = checked_add(sum_delta_dr, entry.debit, "sum_delta_dr")?;
            sum_delta_cr = checked_add(sum_delta_cr, entry.credit, "sum_delta_cr")?;
            out.push(entry);
        }
    }

    if sum_delta_dr != sum_delta_cr {
        return Err(LedgerError::InvalidDeltaInput(format!(
            "delta jurnal tidak seimbang: debit={sum_delta_dr}, kredit={sum_delta_cr}"
        )));
    }

    Ok(out)
}
