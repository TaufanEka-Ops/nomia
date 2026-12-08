//! Pure-Rust BOM DAG validation, production planning, and HPP costing engine for Countimo (zero `sqlx`).
//!
//! Planned seam (`M2.3`): `ManufacturingEngine::validate_and_explode_bom`, `plan_production`,
//! `plan_bom_update`, `compute_manufacture_costing`, and `countimo_manufacturing::reports`.

/// Pure-Rust manufacturing engine entrypoint (implemented in Milestone M2.3).
#[derive(Debug, Default, Clone, Copy)]
pub struct ManufacturingEngine;
