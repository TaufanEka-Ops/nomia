//! Pure-Rust inventory, valuation, and deterministic locking engine for Countimo (zero `sqlx`).
//!
//! Seam (`M2.2`):
//! - [`StockEngine::plan_submit`] — vouchers → `Stock Ledger Entry` → balanced GL plan via `countimo-ledger`.
//! - [`StockEngine::plan_cancel`] — dual-mark SLE cancellation + symmetric GL reversal.
//! - [`StockEngine::recompute_valuation_chain`] — FIFO / Moving Average chronological replay.
//! - [`StockEngine::plan_repost`] — append-only `DeltaAdjustmentGl` for backdated revaluation.
//! - [`StockEngine::lock_keys_for`] — sorted `BTreeSet<StockLockKey>` (ADR-0005).

use std::collections::BTreeSet;

use countimo_ledger::{ExistingGlEntry, PlannedGlEntry, RepostReference};

pub mod error;
pub mod posting;
pub mod types;
pub mod valuation;

#[cfg(test)]
mod tests;

pub use error::StockError;
pub use types::{
    DeliveryNoteVoucher, LandedCostLine, LandedCostVoucher, PurchaseReceiptVoucher,
    SecondaryItemType, StockBin, StockCancelPlan, StockContext, StockEntryVoucher, StockEvent,
    StockGlConfig, StockKey, StockLedgerEntry, StockLockKey, StockMovementLine, StockPostingPlan,
    StockQueueLayer, StockReconciliationLine, StockReconciliationVoucher, StockRepostPlan,
    StockState, StockVoucherInput, ValuationChainResult,
};
pub use valuation::{apply_delta, apply_value_adjustment, empty_state, recompute_valuation_chain};

/// Pure-Rust stock & valuation domain engine.
#[derive(Debug, Default, Clone, Copy)]
pub struct StockEngine;

impl StockEngine {
    /// Plans a voucher's SLEs and (when perpetual inventory is enabled) a balanced
    /// `Journal Entry` posting plan produced by `LedgerEngine::plan_submit`.
    pub fn plan_submit(
        &self,
        input: &StockVoucherInput,
        ctx: &StockContext,
        initial: &StockState,
    ) -> Result<StockPostingPlan, StockError> {
        posting::plan_submit_impl(input, ctx, initial)
    }

    /// Plans dual-mark SLE cancellation (`is_cancelled = true`) with symmetric GL reversal.
    pub fn plan_cancel(
        &self,
        existing_sle: &[StockLedgerEntry],
        existing_gl: &[ExistingGlEntry],
        ctx: &StockContext,
    ) -> Result<StockCancelPlan, StockError> {
        posting::plan_cancel_impl(existing_sle, existing_gl, ctx)
    }

    /// Replays SLE events in deterministic `(posting_date, posting_time, creation)` order.
    pub fn recompute_valuation_chain(
        &self,
        events: &[StockEvent],
        initial: &StockState,
        ctx: &StockContext,
    ) -> Result<ValuationChainResult, StockError> {
        recompute_valuation_chain(events, initial, ctx)
    }

    /// Replays valuation and emits append-only delta GL rows through `LedgerEngine::plan_delta_gl`.
    pub fn plan_repost(
        &self,
        events: &[StockEvent],
        initial: &StockState,
        old_gl: &[PlannedGlEntry],
        repost_ref: &RepostReference,
        ctx: &StockContext,
    ) -> Result<StockRepostPlan, StockError> {
        posting::plan_repost_impl(events, initial, old_gl, repost_ref, ctx)
    }

    /// Deterministic lexicographically sorted lock keys for all affected bins.
    pub fn lock_keys_for(
        &self,
        vouchers: &[StockVoucherInput],
        company: &str,
    ) -> BTreeSet<StockLockKey> {
        posting::lock_keys_for(vouchers, company)
    }
}
