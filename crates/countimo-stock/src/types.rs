//! Pure-Rust stock domain types aligned with `migrations/0036_mod_stock.sql`.
//!
//! Monetary/quantity fields reuse `countimo_types::{Money, Quantity}`; GL outputs reuse
//! `countimo_ledger` types so no parallel numeric or posting model is introduced.

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveTime};
use countimo_ledger::{LedgerCancelPlan, LedgerContext, LedgerPostingPlan, PlannedGlEntry};
use countimo_types::{Money, Quantity, StockEntryPurpose};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Deterministic identity of one stock bin: `(item_code, warehouse)`.
pub type StockKey = (String, String);

/// Lexicographically ordered lock key used to prevent A-B/B-A deadlocks (ADR-0005).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StockLockKey {
    pub company: String,
    pub item_code: String,
    pub warehouse: String,
    pub serial_and_batch_bundle: Option<String>,
}

/// One FIFO cost layer. `rate` is the unit valuation of the layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockQueueLayer {
    pub qty: Quantity,
    pub rate: Money,
}

impl StockQueueLayer {
    pub fn new(qty: Decimal, rate: Decimal) -> Self {
        Self {
            qty: Quantity::new(qty),
            rate: Money::new(rate),
        }
    }

    pub fn value(&self) -> Decimal {
        self.qty.as_decimal() * self.rate.as_decimal()
    }
}

/// In-memory state of one `(item_code, warehouse)` bin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockBin {
    pub item_code: String,
    pub warehouse: String,
    pub qty: Quantity,
    pub stock_value: Money,
    pub valuation_rate: Money,
    /// FIFO queue. Under Moving Average this holds a single averaged layer.
    pub queue: Vec<StockQueueLayer>,
}

impl StockBin {
    pub fn new(item_code: impl Into<String>, warehouse: impl Into<String>) -> Self {
        Self {
            item_code: item_code.into(),
            warehouse: warehouse.into(),
            qty: Quantity::default(),
            stock_value: Money::default(),
            valuation_rate: Money::default(),
            queue: Vec::new(),
        }
    }

    pub fn key(&self) -> StockKey {
        (self.item_code.clone(), self.warehouse.clone())
    }
}

/// Full per-bin inventory state snapshot used by all valuation paths.
pub type StockState = BTreeMap<StockKey, StockBin>;

/// Planned immutable `doc_stock_ledger_entry` row (see migration `0036_mod_stock.sql`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockLedgerEntry {
    pub name: String,
    pub company: String,
    pub item_code: String,
    pub warehouse: String,
    pub posting_date: NaiveDate,
    pub posting_time: NaiveTime,
    pub creation: u64,
    pub voucher_type: String,
    pub voucher_no: String,
    pub voucher_detail_no: Option<String>,
    pub purpose: Option<StockEntryPurpose>,
    pub actual_qty: Quantity,
    pub qty_after_transaction: Quantity,
    pub incoming_rate: Money,
    pub outgoing_rate: Money,
    pub valuation_rate: Money,
    pub stock_value: Money,
    pub stock_value_difference: Money,
    pub stock_queue: Vec<StockQueueLayer>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    /// Serial number tracked by this row (one row per serial).
    #[serde(default)]
    pub serial_no: Option<String>,
    /// Batch number tracked by this row.
    #[serde(default)]
    pub batch_no: Option<String>,
    /// Optional `Serial and Batch Bundle` link carried from the voucher line.
    #[serde(default)]
    pub serial_and_batch_bundle: Option<String>,
    pub is_cancelled: bool,
}

impl StockLedgerEntry {
    pub fn key(&self) -> StockKey {
        (self.item_code.clone(), self.warehouse.clone())
    }
}

/// Secondary classification of a manufactured output row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecondaryItemType {
    CoProduct,
    ByProduct,
    Scrap,
    AdditionalFinishedGood,
}

/// Shared movement line used by every stock voucher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockMovementLine {
    pub detail_no: Option<String>,
    pub item_code: String,
    pub source_warehouse: Option<String>,
    pub target_warehouse: Option<String>,
    /// Signed/positive physical quantity in stock UOM.
    pub qty: Quantity,
    pub incoming_rate: Money,
    /// Extra cost capitalized into the received value (e.g. allocated landed cost).
    pub additional_cost: Money,
    pub is_finished_item: bool,
    pub secondary_item_type: Option<SecondaryItemType>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    /// Newline/comma separated serial numbers. One SLE is emitted per serial.
    #[serde(default)]
    pub serial_no: Option<String>,
    /// Batch number stamped on the resulting SLEs.
    #[serde(default)]
    pub batch_no: Option<String>,
    /// Optional `Serial and Batch Bundle` link carried through to the SLE.
    #[serde(default)]
    pub serial_and_batch_bundle: Option<String>,
}

impl StockMovementLine {
    pub fn new(item_code: impl Into<String>, qty: Decimal) -> Self {
        Self {
            detail_no: None,
            item_code: item_code.into(),
            source_warehouse: None,
            target_warehouse: None,
            qty: Quantity::new(qty),
            incoming_rate: Money::default(),
            additional_cost: Money::default(),
            is_finished_item: false,
            secondary_item_type: None,
            cost_center: None,
            project: None,
            serial_no: None,
            batch_no: None,
            serial_and_batch_bundle: None,
        }
    }
}

/// `Stock Entry` voucher input (all 13 purposes reuse `StockEntryPurpose`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockEntryVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub purpose: StockEntryPurpose,
    pub lines: Vec<StockMovementLine>,
}

/// `Delivery Note` voucher input (outgoing stock).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryNoteVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub lines: Vec<StockMovementLine>,
}

/// `Purchase Receipt` voucher input (incoming stock).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseReceiptVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub lines: Vec<StockMovementLine>,
}

/// `Stock Reconciliation` line: target (physical count) quantity and its new valuation rate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockReconciliationLine {
    pub detail_no: Option<String>,
    pub item_code: String,
    pub warehouse: String,
    pub target_qty: Quantity,
    pub valuation_rate: Money,
}

/// `Stock Reconciliation` voucher input (opname stok).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockReconciliationVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub lines: Vec<StockReconciliationLine>,
}

/// `Landed Cost Voucher` line: additional cost allocated to a received bin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandedCostLine {
    pub detail_no: Option<String>,
    pub item_code: String,
    pub warehouse: String,
    pub amount: Money,
}

/// `Landed Cost Voucher` input (ongkir/bea masuk yang dibebankan ke nilai persediaan).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandedCostVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub lines: Vec<LandedCostLine>,
}

/// Unified typed input to [`crate::StockEngine::plan_submit`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StockVoucherInput {
    StockEntry(StockEntryVoucher),
    DeliveryNote(DeliveryNoteVoucher),
    PurchaseReceipt(PurchaseReceiptVoucher),
    StockReconciliation(StockReconciliationVoucher),
    LandedCostVoucher(LandedCostVoucher),
}

impl StockVoucherInput {
    pub fn voucher_type(&self) -> &'static str {
        match self {
            Self::StockEntry(_) => "Stock Entry",
            Self::DeliveryNote(_) => "Delivery Note",
            Self::PurchaseReceipt(_) => "Purchase Receipt",
            Self::StockReconciliation(_) => "Stock Reconciliation",
            Self::LandedCostVoucher(_) => "Landed Cost Voucher",
        }
    }

    pub fn voucher_no(&self) -> &str {
        match self {
            Self::StockEntry(v) => &v.voucher_no,
            Self::DeliveryNote(v) => &v.voucher_no,
            Self::PurchaseReceipt(v) => &v.voucher_no,
            Self::StockReconciliation(v) => &v.voucher_no,
            Self::LandedCostVoucher(v) => &v.voucher_no,
        }
    }

    pub fn posting_date(&self) -> NaiveDate {
        match self {
            Self::StockEntry(v) => v.posting_date,
            Self::DeliveryNote(v) => v.posting_date,
            Self::PurchaseReceipt(v) => v.posting_date,
            Self::StockReconciliation(v) => v.posting_date,
            Self::LandedCostVoucher(v) => v.posting_date,
        }
    }
}

/// GL account routing for perpetual inventory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockGlConfig {
    pub inventory_account: String,
    pub wip_account: String,
    pub cogs_account: String,
    pub srnb_account: String,
    pub inventory_adjustment_account: String,
}

/// One chronological valuation event used by backdated replay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockEvent {
    pub posting_date: NaiveDate,
    pub posting_time: NaiveTime,
    pub creation: u64,
    pub item_code: String,
    pub warehouse: String,
    pub actual_qty: Quantity,
    pub incoming_rate: Money,
    pub voucher_type: String,
    pub voucher_no: String,
    pub voucher_detail_no: Option<String>,
}

impl StockEvent {
    /// Full deterministic ordering key matching `idx_sle_replay_order` plus tie-breakers.
    pub fn sort_key(&self) -> (NaiveDate, NaiveTime, u64, &str, &str, &str, &str, &str) {
        (
            self.posting_date,
            self.posting_time,
            self.creation,
            &self.voucher_type,
            &self.voucher_no,
            self.voucher_detail_no.as_deref().unwrap_or(""),
            &self.item_code,
            &self.warehouse,
        )
    }
}

/// Company/valuation/GL snapshot passed into [`crate::StockEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockContext {
    pub company: String,
    pub posting_time: NaiveTime,
    pub creation_seed: u64,
    pub valuation_method: countimo_types::ValuationMethod,
    pub perpetual_inventory: bool,
    pub ledger: LedgerContext,
    pub gl: StockGlConfig,
}

/// Deterministic posting plan: stock ledger rows + optional balanced GL plan + resulting state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockPostingPlan {
    pub voucher_type: String,
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub stock_ledger_entries: Vec<StockLedgerEntry>,
    pub ledger_posting_plan: Option<LedgerPostingPlan>,
    pub resulting_state: StockState,
}

/// Dual-mark stock cancellation plan (SLE `is_cancelled` + symmetric GL reversal).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockCancelPlan {
    pub cancelled_sle_names: Vec<String>,
    pub ledger_cancel_plan: Option<LedgerCancelPlan>,
}

/// Result of replaying a valuation chain for backdated receipts / Landed Cost Voucher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValuationChainResult {
    pub entries: Vec<StockLedgerEntry>,
    pub final_state: StockState,
}

/// Append-only repost plan built on top of [`LedgerEngine::plan_delta_gl`](countimo_ledger::LedgerEngine::plan_delta_gl).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockRepostPlan {
    pub recomputed_entries: Vec<StockLedgerEntry>,
    pub delta_gl: Vec<PlannedGlEntry>,
}
