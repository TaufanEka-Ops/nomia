//! Multi-level BOM expansion, cycle detection, and HPP cost roll-up.

use std::collections::BTreeMap;

use countimo_types::Money;
use rust_decimal::Decimal;

use crate::error::ManufacturingError;
use crate::types::{
    Bom, BomExplosion, BomOperation, BomUpdateEntry, ExplodedLine, ManufactureCost, Workstation,
};

fn overflow(what: &str) -> ManufacturingError {
    ManufacturingError::DecimalOverflow(what.to_owned())
}

fn checked_mul(a: Decimal, b: Decimal, what: &str) -> Result<Decimal, ManufacturingError> {
    a.checked_mul(b).ok_or_else(|| overflow(what))
}

fn checked_div(a: Decimal, b: Decimal, what: &str) -> Result<Decimal, ManufacturingError> {
    a.checked_div(b).ok_or_else(|| overflow(what))
}

#[allow(clippy::too_many_arguments)]
fn explode(
    bom_no: &str,
    scale: Decimal,
    depth: usize,
    included: bool,
    visiting: &mut Vec<String>,
    boms: &BTreeMap<String, Bom>,
    bom_by_item: &BTreeMap<&str, &str>,
    out: &mut Vec<ExplodedLine>,
    max_level: &mut usize,
) -> Result<(), ManufacturingError> {
    let bom = boms
        .get(bom_no)
        .ok_or_else(|| ManufacturingError::BomNotFound {
            bom_no: bom_no.to_owned(),
            item_code: bom_no.to_owned(),
        })?;
    let bom_qty = bom.qty.as_decimal();
    if bom_qty <= Decimal::ZERO {
        return Err(ManufacturingError::InvalidBomInput(format!(
            "BOM '{bom_no}' memiliki qty output {bom_qty} (harus > 0)"
        )));
    }
    if visiting.iter().any(|seen| seen == bom_no) {
        let mut path = visiting.clone();
        path.push(bom_no.to_owned());
        return Err(ManufacturingError::BomCycleDetected { path });
    }
    visiting.push(bom_no.to_owned());
    *max_level = (*max_level).max(depth);

    let loss_factor = Decimal::ONE + bom.process_loss_percentage / Decimal::from(100);
    for line in &bom.lines {
        if line.item_code.trim().is_empty() {
            return Err(ManufacturingError::InvalidBomInput(format!(
                "BOM '{bom_no}' memiliki baris tanpa item_code"
            )));
        }
        if line.qty.as_decimal().is_sign_negative() {
            return Err(ManufacturingError::InvalidBomInput(format!(
                "BOM '{bom_no}' baris {} memiliki qty negatif",
                line.item_code
            )));
        }
        let qty = checked_mul(
            checked_mul(line.qty.as_decimal(), scale, "skala BOM")?,
            loss_factor,
            "faktor process loss",
        )?;

        let child_bom_no = bom_by_item.get(line.item_code.as_str()).copied();
        let child = child_bom_no.and_then(|name| boms.get(name));
        let line_included = included && line.include_item_in_manufacturing;
        if !line.is_scrap_item && child.is_some_and(|child| child.is_active) {
            let child_bom = child.expect("checked above");
            let child_name = child_bom_no.expect("checked above");
            let child_qty = child_bom.qty.as_decimal();
            if child_qty <= Decimal::ZERO {
                return Err(ManufacturingError::InvalidBomInput(format!(
                    "BOM turunan '{}' memiliki qty output {child_qty}",
                    line.item_code
                )));
            }
            explode(
                child_name,
                checked_div(qty, child_qty, "skala sub-assembly")?,
                depth + 1,
                line_included,
                visiting,
                boms,
                bom_by_item,
                out,
                max_level,
            )?;
        } else {
            out.push(ExplodedLine {
                item_code: line.item_code.clone(),
                qty: countimo_types::Quantity::new(qty),
                rate: line.rate,
                level: depth,
                from_bom: bom_no.to_owned(),
                is_scrap_item: line.is_scrap_item,
                secondary_item_type: line.secondary_item_type,
                source_warehouse: line.source_warehouse.clone(),
                include_item_in_manufacturing: line_included,
            });
        }
    }

    visiting.pop();
    Ok(())
}

/// Recursively explodes `root_bom` into leaf materials. `finished_qty` scales the result.
pub fn validate_and_explode_bom_impl(
    root_bom: &str,
    boms: &BTreeMap<String, Bom>,
    finished_qty: Decimal,
) -> Result<BomExplosion, ManufacturingError> {
    let root = boms
        .get(root_bom)
        .ok_or_else(|| ManufacturingError::BomNotFound {
            bom_no: root_bom.to_owned(),
            item_code: root_bom.to_owned(),
        })?;
    let scale = if finished_qty.is_zero() {
        Decimal::ONE
    } else {
        checked_div(finished_qty, root.qty.as_decimal(), "skala Work Order")?
    };

    let mut out = Vec::new();
    let mut max_level = 0usize;
    let mut visiting = Vec::new();
    let bom_by_item: BTreeMap<&str, &str> = boms
        .iter()
        .map(|(name, bom)| (bom.item_code.as_str(), name.as_str()))
        .collect();
    explode(
        root_bom,
        scale,
        0,
        true,
        &mut visiting,
        boms,
        &bom_by_item,
        &mut out,
        &mut max_level,
    )?;
    Ok(BomExplosion {
        root_bom: root_bom.to_owned(),
        finished_item: root.item_code.clone(),
        finished_qty: countimo_types::Quantity::new(if finished_qty.is_zero() {
            root.qty.as_decimal()
        } else {
            finished_qty
        }),
        lines: out,
        max_level,
    })
}

/// Computes HPP from exploded material costs, operation times, additional cost, and scrap.
pub fn compute_manufacture_costing_impl(
    explosion: &BomExplosion,
    operations: &[BomOperation],
    workstations: &BTreeMap<String, Workstation>,
    additional_cost: Decimal,
    actual_times: Option<&BTreeMap<String, Decimal>>,
) -> Result<ManufactureCost, ManufacturingError> {
    let mut raw_material_cost = Decimal::ZERO;
    let mut scrap_value = Decimal::ZERO;
    for line in &explosion.lines {
        if !line.include_item_in_manufacturing {
            continue;
        }
        let value = checked_mul(
            line.qty.as_decimal(),
            line.rate.as_decimal(),
            "nilai bahan BOM",
        )?;
        if line.is_scrap_item {
            scrap_value = scrap_value
                .checked_add(value)
                .ok_or_else(|| overflow("nilai scrap"))?;
        } else {
            raw_material_cost = raw_material_cost
                .checked_add(value)
                .ok_or_else(|| overflow("nilai bahan baku"))?;
        }
    }

    let mut operation_cost = Decimal::ZERO;
    for operation in operations {
        let workstation = workstations.get(&operation.workstation).ok_or_else(|| {
            ManufacturingError::MissingWorkstation {
                workstation: operation.workstation.clone(),
            }
        })?;
        let mins = actual_times
            .and_then(|times| times.get(&operation.operation).copied())
            .unwrap_or(operation.time_in_mins);
        // Routing/operation rate wins over the workstation rate when set.
        let hourly = match operation.hour_rate {
            Some(rate) => rate.as_decimal(),
            None => workstation
                .hourly_rate
                .as_decimal()
                .checked_add(workstation.overhead_rate.as_decimal())
                .ok_or_else(|| overflow("tarif workstation"))?,
        };
        let cost = checked_mul(
            checked_div(mins, Decimal::from(60), "jam operasi")?,
            hourly,
            "biaya operasi",
        )?;
        operation_cost = operation_cost
            .checked_add(cost)
            .ok_or_else(|| overflow("total biaya operasi"))?;
    }

    let total_cost = raw_material_cost
        .checked_add(operation_cost)
        .and_then(|value| value.checked_add(additional_cost))
        .and_then(|value| value.checked_sub(scrap_value))
        .ok_or_else(|| overflow("total HPP"))?;
    let finished_qty = explosion.finished_qty.as_decimal();
    if finished_qty <= Decimal::ZERO {
        return Err(ManufacturingError::ZeroFinishedQuantity);
    }
    let hpp_per_unit = checked_div(total_cost, finished_qty, "HPP per unit")?;

    Ok(ManufactureCost {
        raw_material_cost: Money::new(raw_material_cost),
        operation_cost: Money::new(operation_cost),
        additional_cost: Money::new(additional_cost),
        scrap_value: Money::new(scrap_value),
        total_cost: Money::new(total_cost),
        finished_qty: explosion.finished_qty,
        hpp_per_unit: Money::new(hpp_per_unit),
    })
}

/// Applies a bulk rate map to active BOMs and returns an auditable change log.
pub fn plan_bom_update_impl(
    boms: &BTreeMap<String, Bom>,
    rate_updates: &BTreeMap<String, Decimal>,
) -> Vec<BomUpdateEntry> {
    let mut log = Vec::new();
    for bom in boms.values().filter(|bom| bom.is_active) {
        for line in &bom.lines {
            if let Some(new_rate) = rate_updates.get(&line.item_code) {
                let new_rate = Money::new(*new_rate);
                if line.rate != new_rate {
                    log.push(BomUpdateEntry {
                        bom_no: bom.name.clone(),
                        item_code: line.item_code.clone(),
                        old_rate: line.rate,
                        new_rate,
                    });
                }
            }
        }
    }
    log
}
