//! Pure-Rust manufacturing domain types aligned with `migrations/0029_mod_manufacturing.sql`.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use countimo_ledger::LedgerPostingPlan;
use countimo_stock::{SecondaryItemType, StockContext, StockPostingPlan, StockState};
use countimo_types::{Money, Quantity};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// One component of a BOM. `rate` is the per-unit valuation of the component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BomLine {
    pub detail_no: Option<String>,
    pub item_code: String,
    /// Quantity required per [`Bom::qty`] units of output.
    pub qty: Quantity,
    pub rate: Money,
    pub is_scrap_item: bool,
    pub secondary_item_type: Option<SecondaryItemType>,
    pub source_warehouse: Option<String>,
    /// When false the component is excluded from material transfer and HPP.
    pub include_item_in_manufacturing: bool,
}

/// One routing operation: a workstation and its standard processing time.
///
/// `hour_rate` is the routing/operation-specific rate from `BOM Operation`
/// (also used as the `Routing` operations child). When present it overrides
/// the workstation's combined hourly + overhead rate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BomOperation {
    pub detail_no: Option<String>,
    pub operation: String,
    pub workstation: String,
    pub time_in_mins: Decimal,
    pub hour_rate: Option<Money>,
}

/// Multi-level Bill of Materials (raw material → sub-assembly → finished good).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bom {
    pub name: String,
    pub item_code: String,
    /// Output quantity this BOM produces.
    pub qty: Quantity,
    pub lines: Vec<BomLine>,
    pub operations: Vec<BomOperation>,
    pub process_loss_percentage: Decimal,
    pub is_active: bool,
}

/// Hourly cost of a workstation (listrik, sewa, upah langsung, overhead).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workstation {
    pub name: String,
    pub hourly_rate: Money,
    pub overhead_rate: Money,
}

/// `Work Order` header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkOrder {
    pub name: String,
    pub item_code: String,
    pub bom_no: String,
    pub qty: Quantity,
    pub produced_qty: Quantity,
}

/// `Job Card` actual execution record for one operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobCard {
    pub name: String,
    pub work_order: String,
    pub operation: String,
    pub workstation: String,
    pub operator: Option<String>,
    pub start_time: Option<NaiveDate>,
    pub end_time: Option<NaiveDate>,
    pub qty_passed: Quantity,
    pub qty_rejected: Quantity,
    pub time_in_mins: Decimal,
    /// Rate actually charged for this execution; overrides the workstation rate.
    pub hour_rate: Option<Money>,
}

/// A fully exploded leaf-material requirement with its depth level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExplodedLine {
    pub item_code: String,
    pub qty: Quantity,
    pub rate: Money,
    pub level: usize,
    pub from_bom: String,
    pub is_scrap_item: bool,
    pub secondary_item_type: Option<SecondaryItemType>,
    /// Source warehouse declared on the BOM line, if any.
    pub source_warehouse: Option<String>,
    /// Effective inclusion flag (false when this line or any parent excluded it).
    pub include_item_in_manufacturing: bool,
}

/// Result of recursive BOM explosion with cycle detection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BomExplosion {
    pub root_bom: String,
    pub finished_item: String,
    pub finished_qty: Quantity,
    pub lines: Vec<ExplodedLine>,
    pub max_level: usize,
}

/// Production costing result used for automatic HPP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManufactureCost {
    pub raw_material_cost: Money,
    pub operation_cost: Money,
    pub additional_cost: Money,
    pub scrap_value: Money,
    pub total_cost: Money,
    pub finished_qty: Quantity,
    /// `HPP per unit = (bahan + operasi + tambahan - scrap) / qty jadi`.
    pub hpp_per_unit: Money,
}

/// One BOM rate update produced by a mass `BOM Update`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BomUpdateEntry {
    pub bom_no: String,
    pub item_code: String,
    pub old_rate: Money,
    pub new_rate: Money,
}

/// Cost contribution of one executed `Job Card`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobCardCost {
    pub job_card: String,
    pub operation: String,
    pub workstation: String,
    pub time_in_mins: Decimal,
    pub operation_cost: Money,
    pub rejected_qty: Quantity,
}

/// Pure context for production execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManufacturingContext {
    pub company: String,
    pub posting_date: NaiveDate,
    pub source_warehouse: String,
    pub wip_warehouse: String,
    pub target_warehouse: String,
    pub stock: StockContext,
    pub stock_state: StockState,
    /// Expense account credited when operation cost is absorbed into WIP.
    pub operation_expense_account: String,
    pub workstations: BTreeMap<String, Workstation>,
    /// Actual Job Card executions used to override BOM standard operation times.
    pub job_cards: Vec<JobCard>,
}

/// Full plan: BOM explosion → HPP → two stock entries → balanced GL plans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManufacturePlan {
    pub work_order: String,
    pub explosion: BomExplosion,
    pub costing: ManufactureCost,
    /// `Material Transfer for Manufacture` followed by `Manufacture`.
    pub stock_plans: Vec<StockPostingPlan>,
    pub ledger_plans: Vec<LedgerPostingPlan>,
    pub final_stock_state: StockState,
}

/// Aggregated progress of one Work Order from its Job Cards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkOrderProgress {
    pub work_order: String,
    pub planned_qty: Quantity,
    pub passed_qty: Quantity,
    pub rejected_qty: Quantity,
    pub operation_cost: Money,
}

/// One row of a `Production Plan` (`Production Plan Item`) to be turned into a
/// Work Order. `source_row` is the stored child-row name and is the stable
/// idempotency key together with the parent Production Plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductionPlanItem {
    pub source_row: String,
    pub item_code: String,
    pub bom_no: String,
    pub planned_qty: Quantity,
}

/// Work Order draft derived from one Production Plan item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedWorkOrder {
    pub production_plan: String,
    pub production_plan_item: String,
    pub item_code: String,
    pub bom_no: String,
    pub qty: Quantity,
    /// Materials required for `qty`, from the multi-level BOM explosion.
    pub materials: Vec<ExplodedLine>,
    pub max_level: usize,
}

/// Convenience constructor for a leaf raw-material BOM line.
impl BomLine {
    pub fn material(
        detail_no: Option<String>,
        item_code: impl Into<String>,
        qty: Decimal,
        rate: Decimal,
    ) -> Self {
        Self {
            detail_no,
            item_code: item_code.into(),
            qty: Quantity::new(qty),
            rate: Money::new(rate),
            is_scrap_item: false,
            secondary_item_type: None,
            source_warehouse: None,
            include_item_in_manufacturing: true,
        }
    }
}
