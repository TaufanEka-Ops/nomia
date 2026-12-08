//! Pure-Rust inventory, valuation, and deterministic locking engine for Countimo (zero `sqlx`).
//!
//! Planned seam (`M2.2`): `StockEngine::lock_keys_for`, `StockEngine::plan_submit`,
//! `StockEngine::plan_cancel`, `StockEngine::recompute_valuation_chain`, and `countimo_stock::reports`.

/// Pure-Rust stock & valuation engine entrypoint (implemented in Milestone M2.2).
#[derive(Debug, Default, Clone, Copy)]
pub struct StockEngine;
