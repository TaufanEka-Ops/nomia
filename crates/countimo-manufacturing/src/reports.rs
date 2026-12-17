//! Pure production reports derived from Work Orders and executed Job Cards.

use std::collections::BTreeMap;

use countimo_types::{Money, Quantity};
use rust_decimal::Decimal;

use crate::types::{JobCard, WorkOrder, WorkOrderProgress, Workstation};

/// Progress and realized operation cost per Work Order.
pub fn work_order_progress_impl(
    work_orders: &[WorkOrder],
    job_cards: &[JobCard],
    workstations: &BTreeMap<String, Workstation>,
) -> Vec<WorkOrderProgress> {
    work_orders
        .iter()
        .map(|work_order| {
            let mut per_op_passed: BTreeMap<&str, Decimal> = BTreeMap::new();
            let mut rejected = Decimal::ZERO;
            let mut cost = Decimal::ZERO;
            for card in job_cards
                .iter()
                .filter(|card| card.work_order == work_order.name)
            {
                *per_op_passed.entry(card.operation.as_str()).or_default() +=
                    card.qty_passed.as_decimal();
                rejected += card.qty_rejected.as_decimal();
                let hourly = if let Some(rate) = card.hour_rate {
                    Some(rate.as_decimal())
                } else {
                    workstations
                        .get(&card.workstation)
                        .map(|s| s.hourly_rate.as_decimal() + s.overhead_rate.as_decimal())
                };
                if let Some(hourly) = hourly
                    && let Some(cost_part) =
                        (card.time_in_mins / Decimal::from(60)).checked_mul(hourly)
                {
                    cost += cost_part;
                }
            }
            let passed = per_op_passed
                .values()
                .copied()
                .min()
                .unwrap_or(Decimal::ZERO);
            WorkOrderProgress {
                work_order: work_order.name.clone(),
                planned_qty: work_order.qty,
                passed_qty: Quantity::new(passed),
                rejected_qty: Quantity::new(rejected),
                operation_cost: Money::new(cost),
            }
        })
        .collect()
}
