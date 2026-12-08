//! Pure-Rust Indonesian DJP CoreTax tax math, batch validation, and XML exporter (zero `sqlx`).
//!
//! Planned seam (`M2.4`): `CoreTaxEngine::calculate_invoice_tax`, `validate_batch`,
//! `export_xml` (`CoreTaxSchemaVersion::V1`), and `plan_nsfp_allocation`.

/// Pure-Rust CoreTax engine entrypoint (implemented in Milestone M2.4).
#[derive(Debug, Default, Clone, Copy)]
pub struct CoreTaxEngine;
