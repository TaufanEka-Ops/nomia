//! Voucher → Stock Ledger Entry → balanced GL posting plan projection.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use countimo_ledger::{
    ExistingGlEntry, JournalEntryLine, JournalEntryVoucher, LedgerEngine, LedgerPostingPlan,
    LedgerVoucherInput, PlannedGlEntry, RepostReference,
};
use countimo_types::StockEntryPurpose;
use rust_decimal::Decimal;

use crate::error::StockError;
use crate::types::{
    LandedCostVoucher, StockCancelPlan, StockContext, StockEntryVoucher, StockLedgerEntry,
    StockLockKey, StockMovementLine, StockPostingPlan, StockRepostPlan, StockState,
    StockVoucherInput,
};
use crate::valuation::{
    apply_delta, apply_value_adjustment, delta_gl_lines, recompute_valuation_chain,
};

#[allow(clippy::too_many_arguments)]
fn movement(
    state: &mut StockState,
    ctx: &StockContext,
    item_code: &str,
    warehouse: &str,
    delta: Decimal,
    rate: Decimal,
    additional_cost: Decimal,
    voucher_type: &str,
    voucher_no: &str,
    detail: Option<String>,
    purpose: Option<StockEntryPurpose>,
    posting_date: NaiveDate,
    seq: u64,
) -> Result<StockLedgerEntry, StockError> {
    apply_delta(
        state,
        ctx,
        item_code,
        warehouse,
        delta,
        rate,
        additional_cost,
        voucher_type,
        voucher_no,
        detail,
        purpose,
        posting_date,
        seq,
    )
}

fn require_warehouse<'a>(
    line: &'a StockMovementLine,
    source: bool,
    context: &str,
) -> Result<&'a str, StockError> {
    let warehouse = if source {
        line.source_warehouse.as_deref()
    } else {
        line.target_warehouse.as_deref()
    };
    warehouse
        .filter(|warehouse| !warehouse.is_empty())
        .ok_or_else(|| StockError::MissingWarehouse {
            purpose: context.to_owned(),
        })
}

fn detail_or_index(detail: Option<&String>, idx: usize) -> Option<String> {
    detail
        .filter(|value| !value.is_empty())
        .cloned()
        .or_else(|| Some(idx.to_string()))
}

/// One physical movement derived from a voucher line. A line with serials
/// expands into one slice per serial so each tracked unit gets its own SLE.
#[derive(Debug, Clone, Copy)]
struct MovementSlice<'a> {
    qty: Decimal,
    serial_no: Option<&'a str>,
    batch_no: Option<&'a str>,
    bundle: Option<&'a str>,
    offset: u64,
}

fn trimmed(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

fn parsed_serials(line: &StockMovementLine) -> Vec<&str> {
    line.serial_no
        .as_deref()
        .map(|raw| {
            raw.split([',', '\n', '\r'])
                .map(str::trim)
                .filter(|serial| !serial.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn split_line<'a>(
    line: &'a StockMovementLine,
    idx: usize,
) -> Result<Vec<MovementSlice<'a>>, StockError> {
    let batch_no = trimmed(line.batch_no.as_deref());
    let bundle = trimmed(line.serial_and_batch_bundle.as_deref());
    let serials = parsed_serials(line);
    if serials.is_empty() {
        return Ok(vec![MovementSlice {
            qty: line.qty.as_decimal(),
            serial_no: None,
            batch_no,
            bundle,
            offset: 0,
        }]);
    }

    let mut seen = BTreeSet::new();
    for serial in &serials {
        if !seen.insert(*serial) {
            return Err(StockError::InvalidVoucherInput(format!(
                "serial '{serial}' duplikat pada baris {idx}"
            )));
        }
    }
    let qty = line.qty.as_decimal();
    if !qty.is_sign_positive() || qty != Decimal::from(serials.len()) {
        return Err(StockError::InvalidVoucherInput(format!(
            "jumlah serial ({}) harus sama dengan quantity ({qty}) pada baris {idx}",
            serials.len()
        )));
    }
    Ok(serials
        .into_iter()
        .enumerate()
        .map(|(index, serial)| MovementSlice {
            qty: Decimal::ONE,
            serial_no: Some(serial),
            batch_no,
            bundle,
            offset: index as u64 * 2,
        })
        .collect())
}

fn line_seq(idx: usize, slice: &MovementSlice<'_>) -> u64 {
    // High 32 bits identify the voucher line, low 32 bits the slice (offset is
    // even so the paired movement can safely use `seq + 1`).
    ((idx as u64) << 32) | slice.offset
}

fn pro_rata_additional_cost(
    line: &StockMovementLine,
    slice: &MovementSlice<'_>,
    total_slices: usize,
) -> Result<Decimal, StockError> {
    let total = line.additional_cost.as_decimal();
    let line_qty = line.qty.as_decimal();
    if total.is_zero() || line_qty.is_zero() {
        return Ok(Decimal::ZERO);
    }
    if total_slices <= 1 {
        return Ok(total);
    }
    let overflow = || StockError::DecimalOverflow("alokasi biaya tambahan per serial".to_owned());
    let share = total
        .checked_mul(slice.qty)
        .and_then(|value| value.checked_div(line_qty))
        .ok_or_else(overflow)?;
    let slice_index = (slice.offset / 2) as usize;
    if slice_index + 1 < total_slices {
        return Ok(share);
    }
    // The last slice absorbs the division remainder so all slices sum to `total`.
    let prior = share
        .checked_mul(Decimal::from(slice_index as u64))
        .ok_or_else(overflow)?;
    total.checked_sub(prior).ok_or_else(overflow)
}

fn validate_line(line: &StockMovementLine, idx: usize) -> Result<(), StockError> {
    if line.item_code.trim().is_empty() {
        return Err(StockError::MissingItemCode {
            detail_no: detail_or_index(line.detail_no.as_ref(), idx)
                .unwrap_or_else(|| idx.to_string()),
        });
    }
    if line.qty.as_decimal().is_sign_negative() {
        return Err(StockError::InvalidVoucherInput(format!(
            "baris {idx} memiliki quantity negatif; gunakan gudang sumber untuk pengeluaran"
        )));
    }
    Ok(())
}

fn with_trace(
    mut entry: StockLedgerEntry,
    line: &StockMovementLine,
    slice: &MovementSlice<'_>,
) -> StockLedgerEntry {
    entry.cost_center = line.cost_center.clone();
    entry.project = line.project.clone();
    entry.serial_no = slice.serial_no.map(str::to_owned);
    entry.batch_no = slice.batch_no.map(str::to_owned);
    entry.serial_and_batch_bundle = slice.bundle.map(str::to_owned);
    entry
}

/// Chooses the balanced `(debit_account, credit_account, amount)` effect of one SLE.
fn gl_effect(entry: &StockLedgerEntry, ctx: &StockContext) -> Option<(String, String, Decimal)> {
    let amount = entry.stock_value_difference.as_decimal().abs();
    if amount.is_zero() {
        return None;
    }
    let qty = entry.actual_qty.as_decimal();
    let cfg = &ctx.gl;

    if entry.voucher_type == "Landed Cost Voucher" {
        return Some((
            cfg.inventory_account.clone(),
            cfg.srnb_account.clone(),
            amount,
        ));
    }
    if entry.voucher_type == "Stock Reconciliation" {
        return Some(if qty.is_sign_negative() {
            (
                cfg.inventory_adjustment_account.clone(),
                cfg.inventory_account.clone(),
                amount,
            )
        } else {
            (
                cfg.inventory_account.clone(),
                cfg.inventory_adjustment_account.clone(),
                amount,
            )
        });
    }

    match entry.purpose {
        Some(StockEntryPurpose::MaterialTransfer) => None,
        Some(StockEntryPurpose::MaterialTransferForManufacture)
        | Some(StockEntryPurpose::MaterialConsumptionForManufacture) => {
            qty.is_sign_negative().then(|| {
                (
                    cfg.wip_account.clone(),
                    cfg.inventory_account.clone(),
                    amount,
                )
            })
        }
        Some(StockEntryPurpose::Manufacture) => {
            // Consumption lines move value out of WIP internally; the offsetting WIP debit is
            // posted by the manufacturing absorption journal. Only the output increases inventory.
            qty.is_sign_positive().then(|| {
                (
                    cfg.inventory_account.clone(),
                    cfg.wip_account.clone(),
                    amount,
                )
            })
        }
        _ => {
            if qty.is_sign_positive() {
                Some((
                    cfg.inventory_account.clone(),
                    cfg.srnb_account.clone(),
                    amount,
                ))
            } else {
                Some((
                    cfg.cogs_account.clone(),
                    cfg.inventory_account.clone(),
                    amount,
                ))
            }
        }
    }
}

/// Builds a balanced `Journal Entry` plan from SLEs and hands it to `LedgerEngine::plan_submit`.
pub fn gl_plan_from_entries(
    entries: &[StockLedgerEntry],
    voucher_no: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<Option<LedgerPostingPlan>, StockError> {
    if !ctx.perpetual_inventory {
        return Ok(None);
    }

    let mut lines = Vec::new();
    for entry in entries {
        if let Some((debit_account, credit_account, amount)) = gl_effect(entry, ctx) {
            let detail_no = entry
                .voucher_detail_no
                .clone()
                .or_else(|| Some(entry.name.clone()));
            let remarks = Some(format!("{} / {}", entry.item_code, entry.warehouse));
            lines.push(JournalEntryLine {
                detail_no: detail_no.clone(),
                account: debit_account,
                debit_in_account_currency: amount,
                credit_in_account_currency: Decimal::ZERO,
                exchange_rate: Decimal::ONE,
                party_type: None,
                party: None,
                against_voucher_type: Some(entry.voucher_type.clone()),
                against_voucher_no: Some(entry.voucher_no.clone()),
                cost_center: entry.cost_center.clone(),
                project: entry.project.clone(),
                is_advance: false,
                remarks: remarks.clone(),
            });
            lines.push(JournalEntryLine {
                detail_no,
                account: credit_account,
                debit_in_account_currency: Decimal::ZERO,
                credit_in_account_currency: amount,
                exchange_rate: Decimal::ONE,
                party_type: None,
                party: None,
                against_voucher_type: Some(entry.voucher_type.clone()),
                against_voucher_no: Some(entry.voucher_no.clone()),
                cost_center: entry.cost_center.clone(),
                project: entry.project.clone(),
                is_advance: false,
                remarks,
            });
        }
    }

    if lines.is_empty() {
        return Ok(None);
    }

    let journal = JournalEntryVoucher {
        voucher_no: format!("STK-{voucher_no}"),
        voucher_subtype: Some("Stock Ledger".to_owned()),
        posting_date,
        transaction_date: None,
        due_date: None,
        lines,
        finance_book: None,
        is_opening: false,
        remarks: Some("Perpetual inventory dari Stock Ledger Entry".to_owned()),
    };
    let plan = LedgerEngine.plan_submit(&LedgerVoucherInput::JournalEntry(journal), &ctx.ledger)?;
    Ok(Some(plan))
}

pub fn plan_submit_impl(
    input: &StockVoucherInput,
    ctx: &StockContext,
    initial: &StockState,
) -> Result<StockPostingPlan, StockError> {
    let mut state = initial.clone();
    let mut entries = Vec::new();
    let posting_date = input.posting_date();
    let voucher_type = input.voucher_type();
    let voucher_no = input.voucher_no().to_owned();

    match input {
        StockVoucherInput::StockEntry(voucher) => {
            plan_stock_entry(voucher, ctx, &mut state, &mut entries, posting_date)?;
        }
        StockVoucherInput::DeliveryNote(voucher) => {
            for (idx, line) in voucher.lines.iter().enumerate() {
                validate_line(line, idx)?;
                let warehouse = require_warehouse(line, true, voucher_type)?;
                for slice in split_line(line, idx)? {
                    let entry = movement(
                        &mut state,
                        ctx,
                        &line.item_code,
                        warehouse,
                        -slice.qty,
                        Decimal::ZERO,
                        Decimal::ZERO,
                        voucher_type,
                        &voucher.voucher_no,
                        detail_or_index(line.detail_no.as_ref(), idx),
                        None,
                        posting_date,
                        line_seq(idx, &slice),
                    )?;
                    entries.push(with_trace(entry, line, &slice));
                }
            }
        }
        StockVoucherInput::PurchaseReceipt(voucher) => {
            for (idx, line) in voucher.lines.iter().enumerate() {
                validate_line(line, idx)?;
                let warehouse = require_warehouse(line, false, voucher_type)?;
                let slices = split_line(line, idx)?;
                for slice in &slices {
                    let entry = movement(
                        &mut state,
                        ctx,
                        &line.item_code,
                        warehouse,
                        slice.qty,
                        line.incoming_rate.as_decimal(),
                        pro_rata_additional_cost(line, slice, slices.len())?,
                        voucher_type,
                        &voucher.voucher_no,
                        detail_or_index(line.detail_no.as_ref(), idx),
                        None,
                        posting_date,
                        line_seq(idx, slice),
                    )?;
                    entries.push(with_trace(entry, line, slice));
                }
            }
        }
        StockVoucherInput::StockReconciliation(voucher) => {
            for (idx, line) in voucher.lines.iter().enumerate() {
                if line.item_code.trim().is_empty() {
                    return Err(StockError::MissingItemCode {
                        detail_no: detail_or_index(line.detail_no.as_ref(), idx)
                            .unwrap_or_else(|| idx.to_string()),
                    });
                }
                let key = (line.item_code.clone(), line.warehouse.clone());
                let current = state
                    .get(&key)
                    .map(|bin| bin.qty.as_decimal())
                    .unwrap_or(Decimal::ZERO);
                let delta = line.target_qty.as_decimal() - current;
                if delta.is_zero() {
                    continue;
                }
                let rate = if delta.is_sign_positive() {
                    line.valuation_rate.as_decimal()
                } else {
                    Decimal::ZERO
                };
                let entry = movement(
                    &mut state,
                    ctx,
                    &line.item_code,
                    &line.warehouse,
                    delta,
                    rate,
                    Decimal::ZERO,
                    voucher_type,
                    &voucher.voucher_no,
                    detail_or_index(line.detail_no.as_ref(), idx),
                    None,
                    posting_date,
                    idx as u64,
                )?;
                entries.push(entry);
            }
        }
        StockVoucherInput::LandedCostVoucher(voucher) => {
            plan_landed_cost(voucher, ctx, &mut state, &mut entries, posting_date)?;
        }
    }

    let ledger_posting_plan = gl_plan_from_entries(&entries, &voucher_no, posting_date, ctx)?;
    Ok(StockPostingPlan {
        voucher_type: voucher_type.to_owned(),
        voucher_no,
        posting_date,
        stock_ledger_entries: entries,
        ledger_posting_plan,
        resulting_state: state,
    })
}

fn plan_stock_entry(
    voucher: &StockEntryVoucher,
    ctx: &StockContext,
    state: &mut StockState,
    entries: &mut Vec<StockLedgerEntry>,
    posting_date: NaiveDate,
) -> Result<(), StockError> {
    let voucher_type = "Stock Entry";
    for (idx, line) in voucher.lines.iter().enumerate() {
        validate_line(line, idx)?;
        let detail = detail_or_index(line.detail_no.as_ref(), idx);
        let slices = split_line(line, idx)?;

        match voucher.purpose {
            StockEntryPurpose::MaterialIssue => {
                let source = require_warehouse(line, true, voucher_type)?;
                for slice in &slices {
                    let entry = movement(
                        state,
                        ctx,
                        &line.item_code,
                        source,
                        -slice.qty,
                        Decimal::ZERO,
                        Decimal::ZERO,
                        voucher_type,
                        &voucher.voucher_no,
                        detail.clone(),
                        Some(voucher.purpose),
                        posting_date,
                        line_seq(idx, slice),
                    )?;
                    entries.push(with_trace(entry, line, slice));
                }
            }
            StockEntryPurpose::MaterialReceipt => {
                let target = require_warehouse(line, false, voucher_type)?;
                for slice in &slices {
                    let entry = movement(
                        state,
                        ctx,
                        &line.item_code,
                        target,
                        slice.qty,
                        line.incoming_rate.as_decimal(),
                        pro_rata_additional_cost(line, slice, slices.len())?,
                        voucher_type,
                        &voucher.voucher_no,
                        detail.clone(),
                        Some(voucher.purpose),
                        posting_date,
                        line_seq(idx, slice),
                    )?;
                    entries.push(with_trace(entry, line, slice));
                }
            }
            StockEntryPurpose::MaterialTransfer
            | StockEntryPurpose::MaterialTransferForManufacture => {
                let source = require_warehouse(line, true, voucher_type)?;
                let target = require_warehouse(line, false, voucher_type)?;
                for slice in &slices {
                    let outgoing = movement(
                        state,
                        ctx,
                        &line.item_code,
                        source,
                        -slice.qty,
                        Decimal::ZERO,
                        Decimal::ZERO,
                        voucher_type,
                        &voucher.voucher_no,
                        detail.clone(),
                        Some(voucher.purpose),
                        posting_date,
                        line_seq(idx, slice),
                    )?;
                    let carry = outgoing.outgoing_rate.as_decimal();
                    entries.push(with_trace(outgoing, line, slice));
                    let incoming = movement(
                        state,
                        ctx,
                        &line.item_code,
                        target,
                        slice.qty,
                        carry,
                        Decimal::ZERO,
                        voucher_type,
                        &voucher.voucher_no,
                        detail.clone(),
                        Some(voucher.purpose),
                        posting_date,
                        line_seq(idx, slice) + 1,
                    )?;
                    entries.push(with_trace(incoming, line, slice));
                }
            }
            StockEntryPurpose::Manufacture => {
                if line.is_finished_item {
                    let target = require_warehouse(line, false, voucher_type)?;
                    for slice in &slices {
                        let entry = movement(
                            state,
                            ctx,
                            &line.item_code,
                            target,
                            slice.qty,
                            line.incoming_rate.as_decimal(),
                            pro_rata_additional_cost(line, slice, slices.len())?,
                            voucher_type,
                            &voucher.voucher_no,
                            detail.clone(),
                            Some(voucher.purpose),
                            posting_date,
                            line_seq(idx, slice),
                        )?;
                        entries.push(with_trace(entry, line, slice));
                    }
                } else {
                    let source = require_warehouse(line, true, voucher_type)?;
                    for slice in &slices {
                        let entry = movement(
                            state,
                            ctx,
                            &line.item_code,
                            source,
                            -slice.qty,
                            Decimal::ZERO,
                            Decimal::ZERO,
                            voucher_type,
                            &voucher.voucher_no,
                            detail.clone(),
                            Some(voucher.purpose),
                            posting_date,
                            line_seq(idx, slice),
                        )?;
                        entries.push(with_trace(entry, line, slice));
                    }
                }
            }
            _ => {
                let source = line.source_warehouse.as_deref().filter(|w| !w.is_empty());
                let target = line.target_warehouse.as_deref().filter(|w| !w.is_empty());
                match (source, target) {
                    (Some(source), Some(target)) => {
                        for slice in &slices {
                            let outgoing = movement(
                                state,
                                ctx,
                                &line.item_code,
                                source,
                                -slice.qty,
                                Decimal::ZERO,
                                Decimal::ZERO,
                                voucher_type,
                                &voucher.voucher_no,
                                detail.clone(),
                                Some(voucher.purpose),
                                posting_date,
                                line_seq(idx, slice),
                            )?;
                            let carry = outgoing.outgoing_rate.as_decimal();
                            entries.push(with_trace(outgoing, line, slice));
                            let incoming = movement(
                                state,
                                ctx,
                                &line.item_code,
                                target,
                                slice.qty,
                                carry,
                                Decimal::ZERO,
                                voucher_type,
                                &voucher.voucher_no,
                                detail.clone(),
                                Some(voucher.purpose),
                                posting_date,
                                line_seq(idx, slice) + 1,
                            )?;
                            entries.push(with_trace(incoming, line, slice));
                        }
                    }
                    (Some(source), None) => {
                        for slice in &slices {
                            let entry = movement(
                                state,
                                ctx,
                                &line.item_code,
                                source,
                                -slice.qty,
                                Decimal::ZERO,
                                Decimal::ZERO,
                                voucher_type,
                                &voucher.voucher_no,
                                detail.clone(),
                                Some(voucher.purpose),
                                posting_date,
                                line_seq(idx, slice),
                            )?;
                            entries.push(with_trace(entry, line, slice));
                        }
                    }
                    (None, Some(target)) => {
                        for slice in &slices {
                            let entry = movement(
                                state,
                                ctx,
                                &line.item_code,
                                target,
                                slice.qty,
                                line.incoming_rate.as_decimal(),
                                pro_rata_additional_cost(line, slice, slices.len())?,
                                voucher_type,
                                &voucher.voucher_no,
                                detail.clone(),
                                Some(voucher.purpose),
                                posting_date,
                                line_seq(idx, slice),
                            )?;
                            entries.push(with_trace(entry, line, slice));
                        }
                    }
                    (None, None) => {
                        return Err(StockError::MissingWarehouse {
                            purpose: voucher.purpose.as_str().to_owned(),
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

fn plan_landed_cost(
    voucher: &LandedCostVoucher,
    ctx: &StockContext,
    state: &mut StockState,
    entries: &mut Vec<StockLedgerEntry>,
    posting_date: NaiveDate,
) -> Result<(), StockError> {
    for (idx, line) in voucher.lines.iter().enumerate() {
        if line.item_code.trim().is_empty() {
            return Err(StockError::MissingItemCode {
                detail_no: detail_or_index(line.detail_no.as_ref(), idx)
                    .unwrap_or_else(|| idx.to_string()),
            });
        }
        let entry = apply_value_adjustment(
            state,
            ctx,
            &line.item_code,
            &line.warehouse,
            line.amount.as_decimal(),
            "Landed Cost Voucher",
            &voucher.voucher_no,
            detail_or_index(line.detail_no.as_ref(), idx),
            None,
            posting_date,
            idx as u64,
        )?;
        entries.push(entry);
    }
    Ok(())
}

pub fn plan_cancel_impl(
    existing_sle: &[StockLedgerEntry],
    existing_gl: &[ExistingGlEntry],
    ctx: &StockContext,
) -> Result<StockCancelPlan, StockError> {
    let cancelled_sle_names = existing_sle
        .iter()
        .map(|entry| entry.name.clone())
        .collect::<Vec<_>>();
    let ledger_cancel_plan = if ctx.perpetual_inventory {
        Some(LedgerEngine.plan_cancel(existing_gl, &[], &ctx.ledger)?)
    } else {
        None
    };
    Ok(StockCancelPlan {
        cancelled_sle_names,
        ledger_cancel_plan,
    })
}

pub fn plan_repost_impl(
    events: &[crate::types::StockEvent],
    initial: &StockState,
    old_gl: &[PlannedGlEntry],
    repost_ref: &RepostReference,
    ctx: &StockContext,
) -> Result<StockRepostPlan, StockError> {
    let chain = recompute_valuation_chain(events, initial, ctx)?;
    let new_plan = gl_plan_from_entries(
        &chain.entries,
        &repost_ref.voucher_no,
        repost_ref.posting_date,
        ctx,
    )?;
    let new_gl = new_plan.map(|plan| plan.gl_entries).unwrap_or_default();
    let delta_gl = delta_gl_lines(old_gl, &new_gl, repost_ref, ctx)?;
    Ok(StockRepostPlan {
        recomputed_entries: chain.entries,
        delta_gl,
    })
}

/// Sorted lock keys for every bin touched by the supplied vouchers (ADR-0005).
pub fn lock_keys_for(vouchers: &[StockVoucherInput], company: &str) -> BTreeSet<StockLockKey> {
    let mut keys = BTreeSet::new();
    let mut push = |item_code: &str, warehouse: &str| {
        if !item_code.is_empty() && !warehouse.is_empty() {
            keys.insert(StockLockKey {
                company: company.to_owned(),
                item_code: item_code.to_owned(),
                warehouse: warehouse.to_owned(),
                serial_and_batch_bundle: None,
            });
        }
    };

    for voucher in vouchers {
        match voucher {
            StockVoucherInput::StockEntry(v) => {
                for line in &v.lines {
                    if let Some(warehouse) = &line.source_warehouse {
                        push(&line.item_code, warehouse);
                    }
                    if let Some(warehouse) = &line.target_warehouse {
                        push(&line.item_code, warehouse);
                    }
                }
            }
            StockVoucherInput::DeliveryNote(v) => {
                for line in &v.lines {
                    if let Some(warehouse) = line
                        .source_warehouse
                        .as_deref()
                        .or(line.target_warehouse.as_deref())
                    {
                        push(&line.item_code, warehouse);
                    }
                }
            }
            StockVoucherInput::PurchaseReceipt(v) => {
                for line in &v.lines {
                    if let Some(warehouse) = line
                        .target_warehouse
                        .as_deref()
                        .or(line.source_warehouse.as_deref())
                    {
                        push(&line.item_code, warehouse);
                    }
                }
            }
            StockVoucherInput::StockReconciliation(v) => {
                for line in &v.lines {
                    push(&line.item_code, &line.warehouse);
                }
            }
            StockVoucherInput::LandedCostVoucher(v) => {
                for line in &v.lines {
                    push(&line.item_code, &line.warehouse);
                }
            }
        }
    }
    keys
}
