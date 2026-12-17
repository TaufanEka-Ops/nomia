//! Work Order execution: BOM → Stock Entries → GL via `StockEngine`.

use std::collections::BTreeMap;

use countimo_ledger::{
    JournalEntryLine, JournalEntryVoucher, LedgerEngine, LedgerPostingPlan, LedgerVoucherInput,
};
use countimo_stock::{
    SecondaryItemType, StockEngine, StockEntryVoucher, StockMovementLine, StockPostingPlan,
    StockVoucherInput,
};
use countimo_types::{Money, StockEntryPurpose};
use rust_decimal::Decimal;

use crate::bom::{compute_manufacture_costing_impl, validate_and_explode_bom_impl};
use crate::error::ManufacturingError;
use crate::types::{
    Bom, JobCard, JobCardCost, ManufactureCost, ManufacturePlan, ManufacturingContext, WorkOrder,
    Workstation,
};

fn checked_div(a: Decimal, b: Decimal, what: &str) -> Result<Decimal, ManufacturingError> {
    a.checked_div(b).ok_or_else(|| {
        ManufacturingError::DecimalOverflow(format!("{what}: overflow pembagian Decimal"))
    })
}

fn movement_line(
    item_code: &str,
    qty: Decimal,
    source: Option<&str>,
    target: Option<&str>,
    rate: Decimal,
    is_finished_item: bool,
    secondary_item_type: Option<SecondaryItemType>,
) -> StockMovementLine {
    let mut line = StockMovementLine::new(item_code, qty);
    line.source_warehouse = source.map(str::to_owned);
    line.target_warehouse = target.map(str::to_owned);
    line.incoming_rate = Money::new(rate);
    line.is_finished_item = is_finished_item;
    line.secondary_item_type = secondary_item_type;
    line
}

/// Actual operation times from completed Job Cards, keyed by operation name.
fn actual_times(job_cards: &[JobCard], work_order: &str) -> BTreeMap<String, Decimal> {
    let mut times = BTreeMap::new();
    for card in job_cards.iter().filter(|card| {
        card.work_order == work_order && card.qty_passed.as_decimal() > Decimal::ZERO
    }) {
        *times.entry(card.operation.clone()).or_insert(Decimal::ZERO) += card.time_in_mins;
    }
    times
}

/// Actual operation rates from completed Job Cards, keyed by operation name.
///
/// Multiple Job Cards for the same operation must agree on the rate: a
/// first-wins map would silently hide a data-entry conflict, so different
/// non-equal rates are rejected deterministically.
fn actual_rates(
    job_cards: &[JobCard],
    work_order: &str,
) -> Result<BTreeMap<String, Money>, ManufacturingError> {
    let mut rates: BTreeMap<String, Money> = BTreeMap::new();
    for card in job_cards.iter().filter(|card| {
        card.work_order == work_order
            && card.qty_passed.as_decimal() > Decimal::ZERO
            && card.hour_rate.is_some()
    }) {
        let Some(rate) = card.hour_rate else {
            continue;
        };
        match rates.get(&card.operation) {
            Some(existing) if *existing != rate => {
                return Err(ManufacturingError::InvalidJobCardInput(format!(
                    "Job Card '{}' memakai tarif {} untuk operasi '{}', berbeda dari tarif {} pada Job Card lain",
                    card.name,
                    rate.as_decimal(),
                    card.operation,
                    existing.as_decimal()
                )));
            }
            Some(_) => {}
            None => {
                rates.insert(card.operation.clone(), rate);
            }
        }
    }
    Ok(rates)
}

/// Computes the cost contribution and rejects a Job Card whose quantities exceed the Work Order.
pub fn plan_job_card_impl(
    job_card: &JobCard,
    work_order: &WorkOrder,
    workstations: &BTreeMap<String, Workstation>,
) -> Result<JobCardCost, ManufacturingError> {
    if job_card.work_order != work_order.name {
        return Err(ManufacturingError::InvalidJobCardInput(format!(
            "Job Card '{}' tidak merujuk Work Order '{}'",
            job_card.name, work_order.name
        )));
    }
    let executed = job_card.qty_passed.as_decimal() + job_card.qty_rejected.as_decimal();
    if executed > work_order.qty.as_decimal() {
        return Err(ManufacturingError::InvalidJobCardInput(format!(
            "Job Card '{}' memproses {executed} melebihi Work Order {}",
            job_card.name,
            work_order.qty.as_decimal()
        )));
    }
    let workstation = workstations.get(&job_card.workstation).ok_or_else(|| {
        ManufacturingError::MissingWorkstation {
            workstation: job_card.workstation.clone(),
        }
    })?;
    let hourly = match job_card.hour_rate {
        Some(rate) => rate.as_decimal(),
        None => workstation
            .hourly_rate
            .as_decimal()
            .checked_add(workstation.overhead_rate.as_decimal())
            .ok_or_else(|| {
                ManufacturingError::DecimalOverflow("tarif workstation Job Card".to_owned())
            })?,
    };
    let cost = checked_div(job_card.time_in_mins, Decimal::from(60), "jam Job Card")?
        .checked_mul(hourly)
        .ok_or_else(|| ManufacturingError::DecimalOverflow("biaya Job Card".to_owned()))?;

    Ok(JobCardCost {
        job_card: job_card.name.clone(),
        operation: job_card.operation.clone(),
        workstation: job_card.workstation.clone(),
        time_in_mins: job_card.time_in_mins,
        operation_cost: Money::new(cost),
        rejected_qty: job_card.qty_rejected,
    })
}

/// Posts the operation/additional cost absorbed into WIP (`Dr WIP / Cr Biaya Operasi`).
fn absorption_plan(
    work_order: &WorkOrder,
    costing: &ManufactureCost,
    ctx: &ManufacturingContext,
) -> Result<Option<LedgerPostingPlan>, ManufacturingError> {
    let amount = costing
        .operation_cost
        .as_decimal()
        .checked_add(costing.additional_cost.as_decimal())
        .ok_or_else(|| ManufacturingError::DecimalOverflow("absorpsi biaya operasi".to_owned()))?;
    if amount.is_zero() {
        return Ok(None);
    }
    if ctx.operation_expense_account.trim().is_empty() {
        return Err(ManufacturingError::InvalidWorkOrderInput(
            "operation_expense_account wajib diisi untuk absorpsi biaya operasi".to_owned(),
        ));
    }
    let line = |account: String, debit: Decimal, credit: Decimal| JournalEntryLine {
        detail_no: Some("ABSORPTION".to_owned()),
        account,
        debit_in_account_currency: debit,
        credit_in_account_currency: credit,
        exchange_rate: Decimal::ONE,
        party_type: None,
        party: None,
        against_voucher_type: Some("Work Order".to_owned()),
        against_voucher_no: Some(work_order.name.clone()),
        cost_center: None,
        project: None,
        is_advance: false,
        remarks: Some(format!("Absorpsi operasi Work Order {}", work_order.name)),
    };
    let journal = JournalEntryVoucher {
        voucher_no: format!("WO-{}-ABSORPTION", work_order.name),
        voucher_subtype: Some("Manufacture Absorption".to_owned()),
        posting_date: ctx.posting_date,
        transaction_date: None,
        due_date: None,
        lines: vec![
            line(ctx.stock.gl.wip_account.clone(), amount, Decimal::ZERO),
            line(ctx.operation_expense_account.clone(), Decimal::ZERO, amount),
        ],
        finance_book: None,
        is_opening: false,
        remarks: Some("Absorpsi biaya operasi ke Barang Dalam Proses".to_owned()),
    };
    let plan = LedgerEngine.plan_submit(
        &LedgerVoucherInput::JournalEntry(journal),
        &ctx.stock.ledger,
    )?;
    Ok(Some(plan))
}

/// Produces the full `Material Transfer for Manufacture` → `Manufacture` chain.
pub fn plan_work_order_impl(
    work_order: &WorkOrder,
    boms: &BTreeMap<String, Bom>,
    ctx: &ManufacturingContext,
) -> Result<ManufacturePlan, ManufacturingError> {
    let bom = boms
        .get(&work_order.bom_no)
        .ok_or_else(|| ManufacturingError::BomNotFound {
            bom_no: work_order.bom_no.clone(),
            item_code: work_order.item_code.clone(),
        })?;
    if bom.item_code != work_order.item_code {
        return Err(ManufacturingError::InvalidWorkOrderInput(format!(
            "Work Order '{}' untuk '{}' memakai BOM '{}' milik '{}'",
            work_order.name, work_order.item_code, work_order.bom_no, bom.item_code
        )));
    }
    if work_order.qty.as_decimal() <= Decimal::ZERO {
        return Err(ManufacturingError::ZeroFinishedQuantity);
    }
    for card in ctx
        .job_cards
        .iter()
        .filter(|card| card.work_order == work_order.name)
    {
        plan_job_card_impl(card, work_order, &ctx.workstations)?;
    }

    let explosion =
        validate_and_explode_bom_impl(&work_order.bom_no, boms, work_order.qty.as_decimal())?;
    let times = actual_times(&ctx.job_cards, &work_order.name);
    let rates = actual_rates(&ctx.job_cards, &work_order.name)?;
    // Job Card actual rates override the routing rate for their operation.
    let mut operations = bom.operations.clone();
    for operation in &mut operations {
        if let Some(rate) = rates.get(&operation.operation) {
            operation.hour_rate = Some(*rate);
        }
    }
    let costing: ManufactureCost = compute_manufacture_costing_impl(
        &explosion,
        &operations,
        &ctx.workstations,
        Decimal::ZERO,
        Some(&times),
    )?;

    let mut transfer_lines = Vec::new();
    let mut manufacture_lines = Vec::new();
    for line in explosion
        .lines
        .iter()
        .filter(|line| !line.is_scrap_item && line.include_item_in_manufacturing)
    {
        transfer_lines.push(movement_line(
            &line.item_code,
            line.qty.as_decimal(),
            Some(&ctx.source_warehouse),
            Some(&ctx.wip_warehouse),
            Decimal::ZERO,
            false,
            line.secondary_item_type,
        ));
        manufacture_lines.push(movement_line(
            &line.item_code,
            line.qty.as_decimal(),
            Some(&ctx.wip_warehouse),
            None,
            Decimal::ZERO,
            false,
            line.secondary_item_type,
        ));
    }
    for line in explosion
        .lines
        .iter()
        .filter(|line| line.is_scrap_item && line.include_item_in_manufacturing)
    {
        manufacture_lines.push(movement_line(
            &line.item_code,
            line.qty.as_decimal(),
            None,
            Some(&ctx.target_warehouse),
            line.rate.as_decimal(),
            true,
            line.secondary_item_type.or(Some(SecondaryItemType::Scrap)),
        ));
    }
    manufacture_lines.push(movement_line(
        &explosion.finished_item,
        work_order.qty.as_decimal(),
        None,
        Some(&ctx.target_warehouse),
        costing.hpp_per_unit.as_decimal(),
        true,
        None,
    ));

    let engine = StockEngine;
    let transfer = StockVoucherInput::StockEntry(StockEntryVoucher {
        voucher_no: format!("WO-{}-TRANSFER", work_order.name),
        posting_date: ctx.posting_date,
        purpose: StockEntryPurpose::MaterialTransferForManufacture,
        lines: transfer_lines,
    });
    let transfer_plan = engine.plan_submit(&transfer, &ctx.stock, &ctx.stock_state)?;

    let manufacture = StockVoucherInput::StockEntry(StockEntryVoucher {
        voucher_no: format!("WO-{}-MANUFACTURE", work_order.name),
        posting_date: ctx.posting_date,
        purpose: StockEntryPurpose::Manufacture,
        lines: manufacture_lines,
    });
    let manufacture_plan =
        engine.plan_submit(&manufacture, &ctx.stock, &transfer_plan.resulting_state)?;

    let final_stock_state = manufacture_plan.resulting_state.clone();
    let stock_plans: Vec<StockPostingPlan> = vec![transfer_plan, manufacture_plan];
    let mut ledger_plans: Vec<LedgerPostingPlan> = stock_plans
        .iter()
        .filter_map(|plan| plan.ledger_posting_plan.clone())
        .collect();
    if let Some(absorption) = absorption_plan(work_order, &costing, ctx)? {
        ledger_plans.push(absorption);
    }

    Ok(ManufacturePlan {
        work_order: work_order.name.clone(),
        explosion,
        costing,
        stock_plans,
        ledger_plans,
        final_stock_state,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::JobCard;
    use countimo_types::Quantity;

    fn card(name: &str, operation: &str, rate: Option<i64>) -> JobCard {
        JobCard {
            name: name.to_owned(),
            work_order: "WO-1".to_owned(),
            operation: operation.to_owned(),
            workstation: "WS-1".to_owned(),
            operator: None,
            start_time: None,
            end_time: None,
            qty_passed: Quantity::new(Decimal::ONE),
            qty_rejected: Quantity::new(Decimal::ZERO),
            time_in_mins: Decimal::from(60),
            hour_rate: rate.map(|value| Money::new(Decimal::from(value))),
        }
    }

    #[test]
    fn conflicting_actual_rates_for_same_operation_are_rejected() {
        let cards = vec![
            card("JC-1", "Assembly", Some(120)),
            card("JC-2", "Assembly", Some(150)),
        ];
        let err = actual_rates(&cards, "WO-1").unwrap_err();
        let message = err.to_string();
        assert!(
            message.contains("Assembly"),
            "pesan harus menyebut operasi: {message}"
        );
        assert!(
            message.contains("120") && message.contains("150"),
            "pesan harus memuat kedua tarif: {message}"
        );
    }

    #[test]
    fn equal_actual_rates_for_same_operation_are_accepted() {
        let cards = vec![
            card("JC-1", "Assembly", Some(120)),
            card("JC-2", "Assembly", Some(120)),
            card("JC-3", "Packing", Some(80)),
        ];
        let rates = actual_rates(&cards, "WO-1").unwrap();
        assert_eq!(rates.get("Assembly"), Some(&Money::new(Decimal::from(120))));
        assert_eq!(rates.get("Packing"), Some(&Money::new(Decimal::from(80))));
    }
}
