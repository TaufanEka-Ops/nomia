//! Pure-Rust BOM DAG validation, production planning, and HPP costing engine for Countimo (zero `sqlx`).
//!
//! Seam (`M2.3`):
//! - [`ManufacturingEngine::validate_and_explode_bom`]
//! - [`ManufacturingEngine::compute_manufacture_costing`]
//! - [`ManufacturingEngine::plan_work_order`] — BOM → Work Order → Stock Entry → GL Entry
//! - [`ManufacturingEngine::plan_job_card`] & [`ManufacturingEngine::plan_bom_update`]

use std::collections::BTreeMap;

use rust_decimal::Decimal;

pub mod bom;
pub mod error;
pub mod posting;
pub mod production_plan;
pub mod reports;
pub mod types;

#[cfg(test)]
mod tests;

pub use error::ManufacturingError;
pub use types::{
    Bom, BomExplosion, BomLine, BomOperation, BomUpdateEntry, ExplodedLine, JobCard, JobCardCost,
    ManufactureCost, ManufacturePlan, ManufacturingContext, PlannedWorkOrder, ProductionPlanItem,
    WorkOrder, WorkOrderProgress, Workstation,
};

/// Pure-Rust manufacturing domain engine.
#[derive(Debug, Default, Clone, Copy)]
pub struct ManufacturingEngine;

impl ManufacturingEngine {
    /// Recursively explodes a multi-level BOM into leaf materials, rejecting cycles.
    pub fn validate_and_explode_bom(
        &self,
        bom_no: &str,
        boms: &BTreeMap<String, Bom>,
        finished_qty: Decimal,
    ) -> Result<BomExplosion, ManufacturingError> {
        bom::validate_and_explode_bom_impl(bom_no, boms, finished_qty)
    }

    /// Computes HPP from materials, operations, additional cost, and scrap value.
    pub fn compute_manufacture_costing(
        &self,
        explosion: &BomExplosion,
        operations: &[BomOperation],
        workstations: &BTreeMap<String, Workstation>,
        additional_cost: Decimal,
        actual_times: Option<&BTreeMap<String, Decimal>>,
    ) -> Result<ManufactureCost, ManufacturingError> {
        bom::compute_manufacture_costing_impl(
            explosion,
            operations,
            workstations,
            additional_cost,
            actual_times,
        )
    }

    /// Validates and prices one executed Job Card.
    pub fn plan_job_card(
        &self,
        job_card: &JobCard,
        work_order: &WorkOrder,
        workstations: &BTreeMap<String, Workstation>,
    ) -> Result<JobCardCost, ManufacturingError> {
        posting::plan_job_card_impl(job_card, work_order, workstations)
    }

    /// Plans the full BOM → Work Order → Stock Entry → GL Entry chain.
    pub fn plan_work_order(
        &self,
        work_order: &WorkOrder,
        boms: &BTreeMap<String, Bom>,
        ctx: &ManufacturingContext,
    ) -> Result<ManufacturePlan, ManufacturingError> {
        posting::plan_work_order_impl(work_order, boms, ctx)
    }

    /// Applies bulk material-rate updates to active BOMs and returns the change log.
    pub fn plan_bom_update(
        &self,
        boms: &BTreeMap<String, Bom>,
        rate_updates: &BTreeMap<String, Decimal>,
    ) -> Vec<BomUpdateEntry> {
        bom::plan_bom_update_impl(boms, rate_updates)
    }

    /// Plans one Work Order draft per Production Plan item from its BOM.
    pub fn plan_production_plan(
        &self,
        production_plan: &str,
        items: &[ProductionPlanItem],
        boms: &BTreeMap<String, Bom>,
    ) -> Result<Vec<PlannedWorkOrder>, ManufacturingError> {
        production_plan::plan_production_plan_impl(production_plan, items, boms)
    }

    /// Pure Work Order progress report from executed Job Cards.
    pub fn work_order_progress(
        &self,
        work_orders: &[WorkOrder],
        job_cards: &[JobCard],
        workstations: &BTreeMap<String, Workstation>,
    ) -> Vec<WorkOrderProgress> {
        reports::work_order_progress_impl(work_orders, job_cards, workstations)
    }
}
