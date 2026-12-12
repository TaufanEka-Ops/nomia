//! Production Plan → Work Order planning on top of the multi-level BOM engine.

use std::collections::BTreeMap;

use rust_decimal::Decimal;

use crate::bom::validate_and_explode_bom_impl;
use crate::error::ManufacturingError;
use crate::types::{Bom, PlannedWorkOrder, ProductionPlanItem};

/// Turns each Production Plan item into one Work Order draft with the BOM
/// explosion quantities for its planned quantity.
///
/// Idempotency is owned by the caller: [`PlannedWorkOrder::production_plan`]
/// plus [`PlannedWorkOrder::production_plan_item`] identify a row uniquely.
pub fn plan_production_plan_impl(
    production_plan: &str,
    items: &[ProductionPlanItem],
    boms: &BTreeMap<String, Bom>,
) -> Result<Vec<PlannedWorkOrder>, ManufacturingError> {
    let mut planned = Vec::with_capacity(items.len());
    for item in items {
        let qty = item.planned_qty.as_decimal();
        if qty <= Decimal::ZERO {
            return Err(ManufacturingError::ZeroFinishedQuantity);
        }
        let bom = boms
            .get(&item.bom_no)
            .ok_or_else(|| ManufacturingError::BomNotFound {
                bom_no: item.bom_no.clone(),
                item_code: item.item_code.clone(),
            })?;
        if bom.item_code != item.item_code {
            return Err(ManufacturingError::InvalidWorkOrderInput(format!(
                "Production Plan '{}' baris '{}' untuk '{}' memakai BOM '{}' milik '{}'",
                production_plan, item.source_row, item.item_code, item.bom_no, bom.item_code
            )));
        }
        let explosion = validate_and_explode_bom_impl(&item.bom_no, boms, qty)?;
        planned.push(PlannedWorkOrder {
            production_plan: production_plan.to_owned(),
            production_plan_item: item.source_row.clone(),
            item_code: item.item_code.clone(),
            bom_no: item.bom_no.clone(),
            qty: item.planned_qty,
            materials: explosion.lines,
            max_level: explosion.max_level,
        });
    }
    Ok(planned)
}
