//! Pure-Rust double-entry accounting engine (`GL Entry` & `Payment Ledger Entry`),
//! Dual-Mark symmetric cancellation, append-only delta reposting, and core financial reports (zero `sqlx`).
//!
//! Seam (`M2.1`):
//! - [`LedgerEngine::plan_submit`]
//! - [`LedgerEngine::plan_cancel`]
//! - [`LedgerEngine::plan_delta_gl`]
//! - [`reports::general_ledger`], [`reports::trial_balance`], [`reports::profit_and_loss`],
//!   [`reports::balance_sheet`], [`reports::cash_flow`], [`reports::accounts_aging`]

pub mod error;
pub mod posting;
pub mod reports;
pub mod types;

pub use error::LedgerError;
pub use posting::{
    ComputedInvoiceSchedule, ComputedTaxRow, compute_invoice_schedule, invoice_grand_total,
};
pub use types::{
    AccountReportType, AccountRootType, BankReconcileCounterpartLine,
    BankTransactionReconcileVoucher, EntrySide, ExistingGlEntry, ExistingPaymentLedgerEntry,
    InvoiceTaxChargeLine, JournalEntryLine, JournalEntryVoucher, LedgerAccountKind,
    LedgerAccountMeta, LedgerCancelPlan, LedgerContext, LedgerPostingPlan, LedgerVoucherInput,
    PartyLedgerAccountType, PaymentAllocationLine, PaymentDeductionLine, PaymentEntryVoucher,
    PaymentReconciliationAllocation, PaymentReconciliationVoucher, PaymentType,
    PeriodAccountBalance, PeriodClosingVoucherInput, PlannedGlEntry, PlannedPaymentLedgerEntry,
    PosInvoiceVoucher, PosPaymentModeLine, PurchaseInvoiceLine, PurchaseInvoiceVoucher,
    RepostGlLine, RepostLedgerVoucher, RepostReference, SalesInvoiceLine, SalesInvoiceVoucher,
    StockCogsPosting, TaxAddDeduct, TaxChargeType, UnreconcileAllocationLine,
    UnreconcilePaymentVoucher, YesNoFlag,
};

/// Pure-Rust double-entry accounting and sub-ledger domain engine.
#[derive(Debug, Default, Clone, Copy)]
pub struct LedgerEngine;

impl LedgerEngine {
    /// Plans a balanced double-entry posting (`GL Entry` + `Payment Ledger Entry`) across all Phase 2
    /// accounting vouchers, enforcing postable leaf accounts, frozen period guards, bounded round-off
    /// tolerance, and `SUM(debit_base) == SUM(credit_base) == Decimal::ZERO`.
    pub fn plan_submit(
        &self,
        input: &LedgerVoucherInput,
        ctx: &LedgerContext,
    ) -> Result<LedgerPostingPlan, LedgerError> {
        posting::plan_submit_impl(input, ctx)
    }

    /// Plans an immutable Dual-Mark + Symmetric Reverse cancellation (`is_cancelled = true` on `GL Entry`,
    /// `delinked = true` on `Payment Ledger Entry`, plus symmetric reversing rows netting to `0.000000000`).
    pub fn plan_cancel(
        &self,
        existing_gl: &[ExistingGlEntry],
        existing_ple: &[ExistingPaymentLedgerEntry],
        ctx: &LedgerContext,
    ) -> Result<LedgerCancelPlan, LedgerError> {
        posting::plan_cancel_impl(existing_gl, existing_ple, ctx)
    }

    /// Computes append-only Delta Adjustment GL entries (`delta = new - old`) for `Repost Item Valuation`
    /// and `Repost Accounting Ledger` without mutating historical submitted vouchers.
    pub fn plan_delta_gl(
        &self,
        old_gl: &[PlannedGlEntry],
        new_gl: &[PlannedGlEntry],
        repost_ref: &RepostReference,
        ctx: &LedgerContext,
    ) -> Result<Vec<PlannedGlEntry>, LedgerError> {
        posting::plan_delta_gl_impl(old_gl, new_gl, repost_ref, ctx)
    }
}
