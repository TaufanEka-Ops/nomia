//! Deterministic FIFO / Moving Average valuation and chronological replay.
//!
//! All arithmetic uses `rust_decimal::Decimal` and checked operations. The bin state is
//! always updated as one atomic step, so a rejected movement never partially mutates state.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use countimo_types::{Money, Quantity, StockEntryPurpose, ValuationMethod};
use rust_decimal::Decimal;

use crate::error::StockError;
use crate::types::{
    StockBin, StockContext, StockEvent, StockKey, StockLedgerEntry, StockQueueLayer, StockState,
    ValuationChainResult,
};

fn overflow(what: &str) -> StockError {
    StockError::DecimalOverflow(what.to_owned())
}

fn checked_add(a: Decimal, b: Decimal, what: &str) -> Result<Decimal, StockError> {
    a.checked_add(b).ok_or_else(|| overflow(what))
}

fn checked_sub(a: Decimal, b: Decimal, what: &str) -> Result<Decimal, StockError> {
    a.checked_sub(b).ok_or_else(|| overflow(what))
}

fn checked_mul(a: Decimal, b: Decimal, what: &str) -> Result<Decimal, StockError> {
    a.checked_mul(b).ok_or_else(|| overflow(what))
}

fn checked_div(a: Decimal, b: Decimal, what: &str) -> Result<Decimal, StockError> {
    a.checked_div(b).ok_or_else(|| overflow(what))
}

fn ensure_method(method: ValuationMethod) -> Result<(), StockError> {
    match method {
        ValuationMethod::Fifo | ValuationMethod::MovingAverage => Ok(()),
        other => Err(StockError::UnsupportedValuationMethod(other)),
    }
}

fn bin_mut<'a>(state: &'a mut StockState, key: &StockKey) -> &'a mut StockBin {
    state
        .entry(key.clone())
        .or_insert_with(|| StockBin::new(key.0.clone(), key.1.clone()))
}

/// Applies one signed stock movement and returns the resulting SLE.
///
/// `delta > 0` is a receipt valued at `incoming_rate + additional_cost / qty`;
/// `delta < 0` consumes existing stock at the current valuation (FIFO layer order or
/// Moving Average rate). A zero `delta` is rejected.
#[allow(clippy::too_many_arguments)]
pub fn apply_delta(
    state: &mut StockState,
    ctx: &StockContext,
    item_code: &str,
    warehouse: &str,
    delta: Decimal,
    incoming_rate: Decimal,
    additional_cost: Decimal,
    voucher_type: &str,
    voucher_no: &str,
    voucher_detail_no: Option<String>,
    purpose: Option<StockEntryPurpose>,
    posting_date: NaiveDate,
    seq: u64,
) -> Result<StockLedgerEntry, StockError> {
    ensure_method(ctx.valuation_method)?;
    if delta.is_zero() {
        return Err(StockError::InvalidReplayInput(
            "pergerakan stok dengan quantity nol tidak menghasilkan Stock Ledger Entry".to_owned(),
        ));
    }

    let key: StockKey = (item_code.to_owned(), warehouse.to_owned());
    let current = state
        .get(&key)
        .cloned()
        .unwrap_or_else(|| StockBin::new(item_code, warehouse));
    let old_qty = current.qty.as_decimal();
    let old_value = current.stock_value.as_decimal();

    let (new_qty, new_value, new_queue, incoming, outgoing, value_difference) = if delta
        .is_sign_positive()
    {
        let qty = delta;
        let unit_cost = checked_add(
            incoming_rate,
            if qty.is_zero() {
                Decimal::ZERO
            } else {
                checked_div(additional_cost, qty, "alokasi biaya tambahan")?
            },
            "biaya masuk per unit",
        )?;
        let added_value = checked_mul(qty, unit_cost, "nilai penerimaan")?;
        let resulting_qty = checked_add(old_qty, qty, "quantity setelah penerimaan")?;
        let resulting_value = checked_add(old_value, added_value, "nilai setelah penerimaan")?;

        let queue = match ctx.valuation_method {
            ValuationMethod::Fifo => {
                let mut layers = current.queue.clone();
                layers.push(StockQueueLayer::new(qty, unit_cost));
                layers
            }
            ValuationMethod::MovingAverage => {
                let average = if resulting_qty.is_zero() {
                    Decimal::ZERO
                } else {
                    checked_div(resulting_value, resulting_qty, "moving average rate")?
                };
                vec![StockQueueLayer::new(resulting_qty, average)]
            }
            other => return Err(StockError::UnsupportedValuationMethod(other)),
        };

        (
            resulting_qty,
            resulting_value,
            queue,
            unit_cost,
            Decimal::ZERO,
            added_value,
        )
    } else {
        let consumed = -delta;
        if consumed > old_qty {
            return Err(StockError::InsufficientStock {
                item_code: item_code.to_owned(),
                warehouse: warehouse.to_owned(),
                requested: consumed,
                available: old_qty,
            });
        }

        let (consumed_value, outgoing_rate, queue) = match ctx.valuation_method {
            ValuationMethod::Fifo => {
                let mut remaining = consumed;
                let mut total = Decimal::ZERO;
                let mut queue = current.queue.clone();
                let mut idx = 0usize;
                while !remaining.is_zero() && idx < queue.len() {
                    let take = remaining.min(queue[idx].qty.as_decimal());
                    total = checked_add(
                        total,
                        checked_mul(take, queue[idx].rate.as_decimal(), "nilai lapisan FIFO")?,
                        "total nilai keluar",
                    )?;
                    let layer_qty =
                        checked_sub(queue[idx].qty.as_decimal(), take, "sisa lapisan FIFO")?;
                    queue[idx].qty = Quantity::new(layer_qty);
                    remaining = checked_sub(remaining, take, "sisa quantity keluar")?;
                    idx += 1;
                }
                if !remaining.is_zero() {
                    return Err(StockError::InvalidReplayInput(
                        "antrean FIFO tidak cukup untuk quantity yang dikeluarkan".to_owned(),
                    ));
                }
                queue.retain(|layer| !layer.qty.as_decimal().is_zero());
                let total = total.min(old_value);
                let rate = if consumed.is_zero() {
                    Decimal::ZERO
                } else {
                    checked_div(total, consumed, "outgoing rate FIFO")?
                };
                (total, rate, queue)
            }
            ValuationMethod::MovingAverage => {
                let rate = current.valuation_rate.as_decimal();
                let value =
                    checked_mul(consumed, rate, "nilai keluar moving average")?.min(old_value);
                let resulting_qty = checked_sub(old_qty, consumed, "quantity setelah pengeluaran")?;
                let queue = if resulting_qty.is_zero() {
                    Vec::new()
                } else {
                    vec![StockQueueLayer::new(resulting_qty, rate)]
                };
                (value, rate, queue)
            }
            other => return Err(StockError::UnsupportedValuationMethod(other)),
        };

        let resulting_qty = checked_sub(old_qty, consumed, "quantity setelah pengeluaran")?;
        let resulting_value = checked_sub(old_value, consumed_value, "nilai setelah pengeluaran")?;
        (
            resulting_qty,
            resulting_value,
            queue,
            Decimal::ZERO,
            outgoing_rate,
            -consumed_value,
        )
    };

    let valuation_rate = if new_qty.is_zero() {
        Decimal::ZERO
    } else {
        match ctx.valuation_method {
            ValuationMethod::Fifo => checked_div(new_value, new_qty, "valuation rate FIFO")?,
            ValuationMethod::MovingAverage => {
                checked_div(new_value, new_qty, "valuation rate moving average")?
            }
            other => return Err(StockError::UnsupportedValuationMethod(other)),
        }
    };

    let bin = bin_mut(state, &key);
    bin.qty = Quantity::new(new_qty);
    bin.stock_value = Money::new(new_value);
    bin.valuation_rate = Money::new(valuation_rate);
    bin.queue = new_queue.clone();
    if bin.qty.as_decimal().is_sign_negative() {
        return Err(StockError::NegativeQuantity {
            item_code: item_code.to_owned(),
            warehouse: warehouse.to_owned(),
            qty: new_qty,
        });
    }

    let name = format_sle_name(
        voucher_type,
        voucher_no,
        voucher_detail_no.as_deref().unwrap_or("0"),
        item_code,
        warehouse,
        seq,
    );

    Ok(StockLedgerEntry {
        name,
        company: ctx.company.clone(),
        item_code: item_code.to_owned(),
        warehouse: warehouse.to_owned(),
        posting_date,
        posting_time: ctx.posting_time,
        creation: ctx.creation_seed.saturating_add(seq),
        voucher_type: voucher_type.to_owned(),
        voucher_no: voucher_no.to_owned(),
        voucher_detail_no,
        purpose,
        actual_qty: Quantity::new(delta),
        qty_after_transaction: Quantity::new(new_qty),
        incoming_rate: Money::new(incoming),
        outgoing_rate: Money::new(outgoing),
        valuation_rate: Money::new(valuation_rate),
        stock_value: Money::new(new_value),
        stock_value_difference: Money::new(value_difference),
        stock_queue: new_queue,
        cost_center: None,
        project: None,
        serial_no: None,
        batch_no: None,
        serial_and_batch_bundle: None,
        is_cancelled: false,
    })
}

/// Capitalizes an additional cost (Landed Cost Voucher) into an existing bin without
/// changing its quantity. Emits an adjustment SLE with `actual_qty = 0`.
#[allow(clippy::too_many_arguments)]
pub fn apply_value_adjustment(
    state: &mut StockState,
    ctx: &StockContext,
    item_code: &str,
    warehouse: &str,
    amount: Decimal,
    voucher_type: &str,
    voucher_no: &str,
    voucher_detail_no: Option<String>,
    purpose: Option<StockEntryPurpose>,
    posting_date: NaiveDate,
    seq: u64,
) -> Result<StockLedgerEntry, StockError> {
    ensure_method(ctx.valuation_method)?;
    if amount.is_zero() {
        return Err(StockError::InvalidReplayInput(
            "biaya tambahan nol tidak menghasilkan Stock Ledger Entry".to_owned(),
        ));
    }

    let key: StockKey = (item_code.to_owned(), warehouse.to_owned());
    let current = state
        .get(&key)
        .cloned()
        .unwrap_or_else(|| StockBin::new(item_code, warehouse));
    let qty = current.qty.as_decimal();
    if qty.is_zero() {
        return Err(StockError::InsufficientStock {
            item_code: item_code.to_owned(),
            warehouse: warehouse.to_owned(),
            requested: Decimal::ONE,
            available: Decimal::ZERO,
        });
    }

    let old_value = current.stock_value.as_decimal();
    let new_value = checked_add(old_value, amount, "nilai setelah biaya tambahan")?;
    let queue = match ctx.valuation_method {
        ValuationMethod::Fifo => {
            let mut layers = current.queue.clone();
            for layer in &mut layers {
                let layer_qty = layer.qty.as_decimal();
                let share = if qty.is_zero() {
                    Decimal::ZERO
                } else {
                    checked_div(
                        checked_mul(amount, layer_qty, "alokasi biaya tambahan")?,
                        qty,
                        "porsi lapisan",
                    )?
                };
                let rate = checked_add(
                    layer.rate.as_decimal(),
                    checked_div(share, layer_qty, "kenaikan rate lapisan")?,
                    "rate lapisan",
                )?;
                layer.rate = Money::new(rate);
            }
            layers
        }
        ValuationMethod::MovingAverage => vec![StockQueueLayer::new(
            qty,
            checked_div(new_value, qty, "moving average setelah biaya tambahan")?,
        )],
        other => return Err(StockError::UnsupportedValuationMethod(other)),
    };
    let valuation_rate = checked_div(new_value, qty, "valuation rate setelah biaya tambahan")?;

    let bin = bin_mut(state, &key);
    bin.stock_value = Money::new(new_value);
    bin.valuation_rate = Money::new(valuation_rate);
    bin.queue = queue.clone();

    Ok(StockLedgerEntry {
        name: format_sle_name(
            voucher_type,
            voucher_no,
            voucher_detail_no.as_deref().unwrap_or("0"),
            item_code,
            warehouse,
            seq,
        ),
        company: ctx.company.clone(),
        item_code: item_code.to_owned(),
        warehouse: warehouse.to_owned(),
        posting_date,
        posting_time: ctx.posting_time,
        creation: ctx.creation_seed.saturating_add(seq),
        voucher_type: voucher_type.to_owned(),
        voucher_no: voucher_no.to_owned(),
        voucher_detail_no,
        purpose,
        actual_qty: Quantity::default(),
        qty_after_transaction: Quantity::new(qty),
        incoming_rate: Money::new(checked_div(amount, qty, "incoming rate biaya tambahan")?),
        outgoing_rate: Money::default(),
        valuation_rate: Money::new(valuation_rate),
        stock_value: Money::new(new_value),
        stock_value_difference: Money::new(amount),
        stock_queue: queue,
        cost_center: None,
        project: None,
        serial_no: None,
        batch_no: None,
        serial_and_batch_bundle: None,
        is_cancelled: false,
    })
}

/// Replays a backdated valuation chain in deterministic `(posting_date, posting_time,
/// creation, voucher, item, warehouse)` order and returns recomputed SLEs and final state.
pub fn recompute_valuation_chain(
    events: &[StockEvent],
    initial: &StockState,
    ctx: &StockContext,
) -> Result<ValuationChainResult, StockError> {
    ensure_method(ctx.valuation_method)?;
    let mut sorted: Vec<&StockEvent> = events.iter().collect();
    sorted.sort_by_key(|event| event.sort_key());

    let mut state = initial.clone();
    let mut entries = Vec::with_capacity(sorted.len());
    for (idx, event) in sorted.into_iter().enumerate() {
        let entry = apply_delta(
            &mut state,
            ctx,
            &event.item_code,
            &event.warehouse,
            event.actual_qty.as_decimal(),
            event.incoming_rate.as_decimal(),
            Decimal::ZERO,
            &event.voucher_type,
            &event.voucher_no,
            event.voucher_detail_no.clone(),
            None,
            event.posting_date,
            event.creation,
        )
        .map_err(|err| match err {
            StockError::InvalidReplayInput(_) => StockError::InvalidReplayInput(format!(
                "event {} ({}/{}) gagal direplay: {err}",
                idx, event.item_code, event.warehouse
            )),
            other => other,
        })?;
        entries.push(entry);
    }

    Ok(ValuationChainResult {
        entries,
        final_state: state,
    })
}

/// Feeds the before/after GL line sets into the ledger's append-only delta planner.
pub fn delta_gl_lines(
    old: &[countimo_ledger::PlannedGlEntry],
    new: &[countimo_ledger::PlannedGlEntry],
    repost_ref: &countimo_ledger::RepostReference,
    ctx: &StockContext,
) -> Result<Vec<countimo_ledger::PlannedGlEntry>, StockError> {
    use countimo_ledger::LedgerEngine;

    Ok(LedgerEngine.plan_delta_gl(old, new, repost_ref, &ctx.ledger)?)
}

fn format_sle_name(
    voucher_type: &str,
    voucher_no: &str,
    voucher_detail_no: &str,
    item_code: &str,
    warehouse: &str,
    seq: u64,
) -> String {
    const MAX_SLE_NAME_CHARS: usize = 140;
    const PREFIX_CHARS: usize = 123; // 123 + '-' + 16 hex chars = 140
    let raw =
        format!("{voucher_type}-{voucher_no}-{voucher_detail_no}-{item_code}-{warehouse}-{seq}");
    if raw.chars().count() <= MAX_SLE_NAME_CHARS {
        return raw;
    }
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in raw.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let prefix: String = raw.chars().take(PREFIX_CHARS).collect();
    format!("{prefix}-{hash:016x}")
}

/// Convenience: empty state constructor (kept here so callers do not build a raw `BTreeMap`).
pub fn empty_state() -> StockState {
    BTreeMap::new()
}
