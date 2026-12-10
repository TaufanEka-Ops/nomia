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
            let mut passed = Decimal::ZERO;
            let mut rejected = Decimal::ZERO;
            let mut cost = Decimal::ZERO;
            for card in job_cards
                .iter()
                .filter(|card| card.work_order == work_order.name)
            {
                passed += card.qty_passed.as_decimal();
                rejected += card.qty_rejected.as_decimal();
                if let Some(station) = workstations.get(&card.workstation) {
                    let hourly =
                        station.hourly_rate.as_decimal() + station.overhead_rate.as_decimal();
                    if let Some(cost_part) =
                        (card.time_in_mins / Decimal::from(60)).checked_mul(hourly)
                    {
                        cost += cost_part;
                    }
                }
            }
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
