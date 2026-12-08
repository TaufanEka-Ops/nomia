//! Pure-Rust double-entry accounting engine for Countimo (zero `sqlx`).
//!
//! Planned seam (`M2.1`): `LedgerEngine::plan_submit`, `LedgerEngine::plan_cancel`,
//! `LedgerEngine::plan_delta_gl`, and `countimo_ledger::reports`.

/// Pure-Rust accounting engine entrypoint (implemented in Milestone M2.1).
#[derive(Debug, Default, Clone, Copy)]
pub struct LedgerEngine;
