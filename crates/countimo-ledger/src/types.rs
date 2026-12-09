use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use chrono::NaiveDate;
use countimo_types::CountimoError;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Root classification of a chart-of-accounts node matching `doc_account.root_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AccountRootType {
    Asset,
    Liability,
    Income,
    Expense,
    Equity,
}

impl AccountRootType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Asset => "Asset",
            Self::Liability => "Liability",
            Self::Income => "Income",
            Self::Expense => "Expense",
            Self::Equity => "Equity",
        }
    }

    pub const fn default_report_type(self) -> AccountReportType {
        match self {
            Self::Asset | Self::Liability | Self::Equity => AccountReportType::BalanceSheet,
            Self::Income | Self::Expense => AccountReportType::ProfitAndLoss,
        }
    }

    pub const fn normal_balance_is_debit(self) -> bool {
        matches!(self, Self::Asset | Self::Expense)
    }
}

impl fmt::Display for AccountRootType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AccountRootType {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "Asset" => Ok(Self::Asset),
            "Liability" => Ok(Self::Liability),
            "Income" => Ok(Self::Income),
            "Expense" => Ok(Self::Expense),
            "Equity" => Ok(Self::Equity),
            other => Err(CountimoError::ValidationFailed(format!(
                "root_type akun tidak dikenal: {other}"
            ))),
        }
    }
}

/// Financial statement classification matching `doc_account.report_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AccountReportType {
    #[serde(rename = "Balance Sheet")]
    BalanceSheet,
    #[serde(rename = "Profit and Loss")]
    ProfitAndLoss,
}

impl AccountReportType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BalanceSheet => "Balance Sheet",
            Self::ProfitAndLoss => "Profit and Loss",
        }
    }
}

impl fmt::Display for AccountReportType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AccountReportType {
    type Err = CountimoError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "Balance Sheet" => Ok(Self::BalanceSheet),
            "Profit and Loss" => Ok(Self::ProfitAndLoss),
            other => Err(CountimoError::ValidationFailed(format!(
                "report_type akun tidak dikenal: {other}"
            ))),
        }
    }
}

/// Sub-ledger party account classification matching `doc_payment_ledger_entry.account_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PartyLedgerAccountType {
    Receivable,
    Payable,
}

impl PartyLedgerAccountType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Receivable => "Receivable",
            Self::Payable => "Payable",
        }
    }

    pub const fn default_party_type(self) -> &'static str {
        match self {
            Self::Receivable => "Customer",
            Self::Payable => "Supplier",
        }
    }
}

impl fmt::Display for PartyLedgerAccountType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Semantic behavior of an account matching `doc_account.account_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub enum LedgerAccountKind {
    Receivable,
    Payable,
    Bank,
    Cash,
    Stock,
    #[serde(rename = "Stock Received But Not Billed")]
    StockReceivedButNotBilled,
    #[serde(rename = "Service Received But Not Billed")]
    ServiceReceivedButNotBilled,
    #[serde(rename = "Stock Adjustment")]
    StockAdjustment,
    #[serde(rename = "Cost of Goods Sold")]
    CostOfGoodsSold,
    Tax,
    #[serde(rename = "Round Off")]
    RoundOff,
    #[serde(rename = "Fixed Asset")]
    FixedAsset,
    #[serde(rename = "Accumulated Depreciation")]
    AccumulatedDepreciation,
    #[serde(rename = "Capital Work in Progress")]
    CapitalWorkInProgress,
    Depreciation,
    Equity,
    #[serde(rename = "Income Account")]
    Income,
    #[serde(rename = "Expense Account")]
    Expense,
    #[default]
    General,
}

impl LedgerAccountKind {
    pub fn from_db_account_type(raw: Option<&str>) -> Self {
        match raw.map(str::trim).unwrap_or("") {
            "Receivable" => Self::Receivable,
            "Payable" => Self::Payable,
            "Bank" => Self::Bank,
            "Cash" => Self::Cash,
            "Stock" => Self::Stock,
            "Stock Received But Not Billed" => Self::StockReceivedButNotBilled,
            "Service Received But Not Billed" => Self::ServiceReceivedButNotBilled,
            "Stock Adjustment" => Self::StockAdjustment,
            "Cost of Goods Sold" => Self::CostOfGoodsSold,
            "Tax" => Self::Tax,
            "Round Off" | "Round Off for Opening" => Self::RoundOff,
            "Fixed Asset" | "Asset Received But Not Billed" => Self::FixedAsset,
            "Accumulated Depreciation" => Self::AccumulatedDepreciation,
            "Capital Work in Progress" => Self::CapitalWorkInProgress,
            "Depreciation" => Self::Depreciation,
            "Equity" => Self::Equity,
            "Income Account" | "Direct Income" | "Indirect Income" => Self::Income,
            "Expense Account" | "Direct Expense" | "Indirect Expense" => Self::Expense,
            _ => Self::General,
        }
    }

    pub const fn party_ledger_type(self) -> Option<PartyLedgerAccountType> {
        match self {
            Self::Receivable => Some(PartyLedgerAccountType::Receivable),
            Self::Payable => Some(PartyLedgerAccountType::Payable),
            _ => None,
        }
    }

    pub const fn is_cash_or_bank(self) -> bool {
        matches!(self, Self::Cash | Self::Bank)
    }

    pub const fn is_investing_asset(self) -> bool {
        matches!(
            self,
            Self::FixedAsset | Self::AccumulatedDepreciation | Self::CapitalWorkInProgress
        )
    }
}

/// `'No'` / `'Yes'` flag matching `doc_gl_entry.is_opening` and `doc_gl_entry.is_advance`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum YesNoFlag {
    #[default]
    No,
    Yes,
}

impl YesNoFlag {
    pub const fn from_bool(flag: bool) -> Self {
        if flag {
            Self::Yes
        } else {
            Self::No
        }
    }

    pub const fn is_yes(self) -> bool {
        matches!(self, Self::Yes)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::No => "No",
            Self::Yes => "Yes",
        }
    }
}

impl fmt::Display for YesNoFlag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Chart-of-accounts metadata snapshot for one `doc_account` row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerAccountMeta {
    pub name: String,
    pub account_name: Option<String>,
    pub account_number: Option<String>,
    pub company: String,
    pub parent_account: Option<String>,
    pub lft: i32,
    pub rgt: i32,
    pub is_group: bool,
    pub disabled: bool,
    pub freeze_account: bool,
    pub root_type: AccountRootType,
    pub report_type: AccountReportType,
    pub kind: LedgerAccountKind,
    pub account_currency: String,
}

impl LedgerAccountMeta {
    /// Ergonomic constructor for a postable leaf account.
    pub fn leaf(
        name: impl Into<String>,
        company: impl Into<String>,
        root_type: AccountRootType,
        kind: LedgerAccountKind,
        account_currency: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            account_name: None,
            account_number: None,
            company: company.into(),
            parent_account: None,
            lft: 0,
            rgt: 0,
            is_group: false,
            disabled: false,
            freeze_account: false,
            root_type,
            report_type: root_type.default_report_type(),
            kind,
            account_currency: account_currency.into(),
        }
    }
}

/// Company accounting configuration & COA snapshot passed into [`crate::LedgerEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerContext {
    pub company: String,
    pub base_currency: String,
    pub fiscal_year: Option<String>,
    pub accounts_frozen_till_date: Option<NaiveDate>,
    pub frozen_accounts_modifier_allowed: bool,
    pub round_off_account: Option<String>,
    pub round_off_cost_center: Option<String>,
    /// Bounded residual threshold (`None` defaults to `Rp 1` for IDR or `0.01` for non-IDR).
    pub round_off_tolerance: Option<Decimal>,
    /// Decimal precision for base currency conversion (`0..=9`; defaults to `2`).
    pub base_precision: u32,
    pub accounts: BTreeMap<String, LedgerAccountMeta>,
}

impl LedgerContext {
    pub fn new(
        company: impl Into<String>,
        base_currency: impl Into<String>,
        accounts: impl IntoIterator<Item = LedgerAccountMeta>,
    ) -> Self {
        let map = accounts
            .into_iter()
            .map(|a| (a.name.clone(), a))
            .collect::<BTreeMap<_, _>>();
        Self {
            company: company.into(),
            base_currency: base_currency.into(),
            fiscal_year: None,
            accounts_frozen_till_date: None,
            frozen_accounts_modifier_allowed: false,
            round_off_account: None,
            round_off_cost_center: None,
            round_off_tolerance: None,
            base_precision: 2,
            accounts: map,
        }
    }

    /// Returns the effective bounded round-off tolerance (`Decimal::ONE` for IDR, `0.01` otherwise).
    pub fn effective_round_off_tolerance(&self) -> Decimal {
        if let Some(tol) = self.round_off_tolerance {
            return tol;
        }
        if self.base_currency.trim().eq_ignore_ascii_case("IDR") {
            Decimal::ONE
        } else {
            Decimal::new(1, 2)
        }
    }

    pub fn clamped_base_precision(&self) -> u32 {
        self.base_precision.min(9)
    }
}

/// Whether a tax/charge row adds to or deducts from the invoice total.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TaxAddDeduct {
    #[default]
    Add,
    Deduct,
}

/// Tax & charge calculation mode supporting chained inclusive and exclusive rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaxChargeType {
    /// Fixed amount in transaction currency (exclusive).
    Actual { amount_trx: Decimal },
    /// Percentage of post-discount net item total.
    OnNetTotal {
        rate_percent: Decimal,
        included_in_print_rate: bool,
    },
    /// Percentage of a previous tax row's computed tax amount (`row_index < current_index`).
    OnPreviousRowAmount {
        row_index: usize,
        rate_percent: Decimal,
        included_in_print_rate: bool,
    },
    /// Percentage of cumulative running total after `row_index` (`row_index < current_index`).
    OnPreviousRowTotal {
        row_index: usize,
        rate_percent: Decimal,
        included_in_print_rate: bool,
    },
}

/// Single tax or charge row on a Sales, Purchase, or POS Invoice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceTaxChargeLine {
    pub account_head: String,
    pub charge_type: TaxChargeType,
    pub add_deduct: TaxAddDeduct,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub description: Option<String>,
}

/// Perpetual-inventory COGS posting attached to an invoice item when `update_stock = true`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockCogsPosting {
    pub inventory_account: String,
    pub cogs_account: String,
    /// Total cost of goods sold in base currency (`>= 0`).
    pub cost_amount_base: Decimal,
}

/// Immediate POS payment tender row (used on `SalesInvoice` with `is_pos = true` and `PosInvoice`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosPaymentModeLine {
    pub mode_of_payment: String,
    pub account: String,
    pub amount_trx: Decimal,
}

/// Single item row on a [`SalesInvoiceVoucher`] or [`PosInvoiceVoucher`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SalesInvoiceLine {
    pub detail_no: Option<String>,
    pub qty: Decimal,
    pub rate_trx: Decimal,
    pub line_discount_trx: Decimal,
    pub income_account: String,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub stock_cogs: Option<StockCogsPosting>,
}

/// `Sales Invoice` voucher input (including Credit Note `is_return`, `is_pos`, chained taxes, FX, and COGS).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SalesInvoiceVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub transaction_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub customer: String,
    pub debit_to_account: String,
    pub currency: String,
    /// Base currency units per `1` unit of `currency` (`1` when `currency == base_currency`).
    pub conversion_rate: Decimal,
    pub is_return: bool,
    pub return_against: Option<String>,
    pub is_pos: bool,
    pub pos_payments: Vec<PosPaymentModeLine>,
    /// Cash change returned to customer in transaction currency when `sum(pos_payments) > grand_total`.
    pub pos_change_amount_trx: Decimal,
    pub pos_change_account: Option<String>,
    pub update_stock: bool,
    pub global_discount_trx: Decimal,
    pub discount_account: Option<String>,
    pub lines: Vec<SalesInvoiceLine>,
    pub taxes: Vec<InvoiceTaxChargeLine>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub is_opening: bool,
    pub remarks: Option<String>,
}

/// Single item row on a [`PurchaseInvoiceVoucher`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseInvoiceLine {
    pub detail_no: Option<String>,
    pub qty: Decimal,
    pub rate_trx: Decimal,
    pub line_discount_trx: Decimal,
    /// Expense, Inventory (`update_stock = true`), or Asset account when not clearing SRNB.
    pub expense_account: String,
    /// When `true`, debits `srnb_account` (`Stock/Service Received But Not Billed`) instead of `expense_account`.
    pub received_via_purchase_receipt: bool,
    pub srnb_account: Option<String>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
}

/// `Purchase Invoice` voucher input (including Debit Note `is_return`, SRNB clearing, PPN Masukan, and PPh 23).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseInvoiceVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub transaction_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub supplier: String,
    pub credit_to_account: String,
    pub currency: String,
    pub conversion_rate: Decimal,
    pub is_return: bool,
    pub return_against: Option<String>,
    pub update_stock: bool,
    pub global_discount_trx: Decimal,
    pub discount_account: Option<String>,
    pub lines: Vec<PurchaseInvoiceLine>,
    pub taxes: Vec<InvoiceTaxChargeLine>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub is_opening: bool,
    pub remarks: Option<String>,
}

/// Dedicated `POS Invoice` voucher input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosInvoiceVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub transaction_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub customer: String,
    pub debit_to_account: String,
    pub currency: String,
    pub conversion_rate: Decimal,
    pub is_return: bool,
    pub return_against: Option<String>,
    pub payments: Vec<PosPaymentModeLine>,
    pub change_amount_trx: Decimal,
    pub change_account: Option<String>,
    pub update_stock: bool,
    pub global_discount_trx: Decimal,
    pub discount_account: Option<String>,
    pub lines: Vec<SalesInvoiceLine>,
    pub taxes: Vec<InvoiceTaxChargeLine>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub remarks: Option<String>,
}

/// Single line item in a [`JournalEntryVoucher`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntryLine {
    pub detail_no: Option<String>,
    pub account: String,
    pub debit_in_account_currency: Decimal,
    pub credit_in_account_currency: Decimal,
    /// Base currency units per `1` unit of `account_currency`.
    pub exchange_rate: Decimal,
    pub party_type: Option<String>,
    pub party: Option<String>,
    pub against_voucher_type: Option<String>,
    pub against_voucher_no: Option<String>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub is_advance: bool,
    pub remarks: Option<String>,
}

/// `Journal Entry` voucher input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntryVoucher {
    pub voucher_no: String,
    pub voucher_subtype: Option<String>,
    pub posting_date: NaiveDate,
    pub transaction_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub lines: Vec<JournalEntryLine>,
    pub finance_book: Option<String>,
    pub is_opening: bool,
    pub remarks: Option<String>,
}

/// Direction of a [`PaymentEntryVoucher`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PaymentType {
    Receive,
    Pay,
    #[serde(rename = "Internal Transfer")]
    InternalTransfer,
}

/// Invoice allocation row inside a [`PaymentEntryVoucher`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentAllocationLine {
    pub detail_no: Option<String>,
    pub reference_doctype: String,
    pub reference_name: String,
    /// Allocated amount denominated in the party Receivable/Payable account currency (`> 0`).
    pub allocated_amount_in_party_currency: Decimal,
    /// Historical exchange rate of the referenced invoice (`base / party_currency`).
    /// When different from the payment's party exchange rate, realized FX Gain/Loss is booked automatically.
    pub invoice_exchange_rate: Option<Decimal>,
    pub due_date: Option<NaiveDate>,
}

/// Write-off, bank fee, tax withholding, or discount deduction row on a [`PaymentEntryVoucher`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentDeductionLine {
    pub account: String,
    /// Signed base currency amount:
    /// positive (`> 0`) posts a `Debit` to `account`; negative (`< 0`) posts a `Credit` to `account`.
    pub amount_base: Decimal,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub description: Option<String>,
}

/// `Payment Entry` voucher input (`Receive`, `Pay`, `InternalTransfer`, multi-invoice allocation, FX gain/loss, write-off).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentEntryVoucher {
    pub voucher_no: String,
    pub payment_type: PaymentType,
    pub posting_date: NaiveDate,
    pub transaction_date: Option<NaiveDate>,
    pub party_type: Option<String>,
    pub party: Option<String>,
    /// Account credited (`Receivable` on `Receive`; `Bank/Cash` on `Pay` and `InternalTransfer`).
    pub paid_from_account: String,
    pub paid_from_amount: Decimal,
    pub source_exchange_rate: Decimal,
    /// Account debited (`Bank/Cash` on `Receive` and `InternalTransfer`; `Payable` on `Pay`).
    pub paid_to_account: String,
    pub paid_to_amount: Decimal,
    pub target_exchange_rate: Decimal,
    pub allocations: Vec<PaymentAllocationLine>,
    pub deductions: Vec<PaymentDeductionLine>,
    /// Realized foreign-exchange gain/loss account used when `invoice_exchange_rate` differs from payment rate
    /// or cross-currency `InternalTransfer` produces an exchange difference.
    pub exchange_gain_loss_account: Option<String>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub remarks: Option<String>,
}

/// Debit or Credit side indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntrySide {
    Debit,
    Credit,
}

/// Counterpart classification line when directly reconciling a `Bank Transaction`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BankReconcileCounterpartLine {
    pub detail_no: Option<String>,
    pub account: String,
    /// Side posted to `account` (the opposite side is posted to `bank_account`).
    pub side: EntrySide,
    pub amount_in_bank_currency: Decimal,
    pub party_type: Option<String>,
    pub party: Option<String>,
    pub against_voucher_type: Option<String>,
    pub against_voucher_no: Option<String>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub remarks: Option<String>,
}

/// `Bank Transaction` direct reconciliation voucher input (bank fees, interest, suspense/AR/AP clearance).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BankTransactionReconcileVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub bank_account: String,
    pub bank_exchange_rate: Decimal,
    pub counterpart_lines: Vec<BankReconcileCounterpartLine>,
    pub finance_book: Option<String>,
    pub remarks: Option<String>,
}

/// Pre-aggregated P&L account balance (`debit - credit`) to be closed at fiscal period end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodAccountBalance {
    pub account: String,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    /// Signed balance in base currency (`SUM(debit) - SUM(credit)`).
    pub net_debit_minus_credit_base: Decimal,
    /// Signed balance in the account's own currency (`SUM(debit_acct) - SUM(credit_acct)`).
    pub net_debit_minus_credit_account_currency: Decimal,
}

/// `Period Closing Voucher` input closing all Income & Expense balances into `closing_account_head`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodClosingVoucherInput {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub fiscal_year: String,
    pub closing_account_head: String,
    pub cost_center: Option<String>,
    pub finance_book: Option<String>,
    pub pl_balances: Vec<PeriodAccountBalance>,
    pub remarks: Option<String>,
}

/// Single advance-to-invoice reconciliation link in [`PaymentReconciliationVoucher`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentReconciliationAllocation {
    pub payment_voucher_type: String,
    pub payment_voucher_no: String,
    pub invoice_voucher_type: String,
    pub invoice_voucher_no: String,
    pub allocated_amount_in_account_currency: Decimal,
    /// Base amount originally recorded on the unallocated payment/advance.
    pub payment_amount_base: Decimal,
    /// Base amount to clear against the open invoice (`payment_amount_base` when same FX rate).
    pub invoice_amount_base: Decimal,
    pub due_date: Option<NaiveDate>,
    pub cost_center: Option<String>,
}

/// `Process Payment Reconciliation` voucher input linking unallocated payments/credit notes to open invoices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentReconciliationVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub party_account: String,
    pub party_type: String,
    pub party: String,
    pub allocations: Vec<PaymentReconciliationAllocation>,
    pub exchange_gain_loss_account: Option<String>,
    pub cost_center: Option<String>,
    pub finance_book: Option<String>,
    pub remarks: Option<String>,
}

/// Single link being reversed in [`UnreconcilePaymentVoucher`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreconcileAllocationLine {
    pub payment_voucher_type: String,
    pub payment_voucher_no: String,
    pub invoice_voucher_type: String,
    pub invoice_voucher_no: String,
    pub amount_in_account_currency: Decimal,
    pub payment_amount_base: Decimal,
    pub invoice_amount_base: Decimal,
    pub due_date: Option<NaiveDate>,
    pub cost_center: Option<String>,
}

/// `Unreconcile Payment` voucher input detaching prior payment allocations without mutating historical rows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreconcilePaymentVoucher {
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub party_account: String,
    pub party_type: String,
    pub party: String,
    pub lines: Vec<UnreconcileAllocationLine>,
    pub exchange_gain_loss_account: Option<String>,
    pub cost_center: Option<String>,
    pub finance_book: Option<String>,
    pub remarks: Option<String>,
}

/// Explicit balanced adjustment line for [`RepostLedgerVoucher`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepostGlLine {
    pub account: String,
    pub debit_base: Decimal,
    pub credit_base: Decimal,
    pub party_type: Option<String>,
    pub party: Option<String>,
    pub against: Option<String>,
    pub against_voucher_type: Option<String>,
    pub against_voucher_no: Option<String>,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub remarks: Option<String>,
}

/// `Repost Accounting Ledger` / `Repost Item Valuation` voucher input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepostLedgerVoucher {
    pub voucher_type: String,
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub lines: Vec<RepostGlLine>,
    pub finance_book: Option<String>,
    pub remarks: Option<String>,
}

/// Unified typed input to [`crate::LedgerEngine::plan_submit`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LedgerVoucherInput {
    SalesInvoice(SalesInvoiceVoucher),
    PurchaseInvoice(PurchaseInvoiceVoucher),
    PosInvoice(PosInvoiceVoucher),
    JournalEntry(JournalEntryVoucher),
    PaymentEntry(PaymentEntryVoucher),
    BankTransactionReconcile(BankTransactionReconcileVoucher),
    PeriodClosingVoucher(PeriodClosingVoucherInput),
    PaymentReconciliation(PaymentReconciliationVoucher),
    UnreconcilePayment(UnreconcilePaymentVoucher),
    RepostLedger(RepostLedgerVoucher),
}

impl LedgerVoucherInput {
    pub fn voucher_type(&self) -> &str {
        match self {
            Self::SalesInvoice(_) => "Sales Invoice",
            Self::PurchaseInvoice(_) => "Purchase Invoice",
            Self::PosInvoice(_) => "POS Invoice",
            Self::JournalEntry(_) => "Journal Entry",
            Self::PaymentEntry(_) => "Payment Entry",
            Self::BankTransactionReconcile(_) => "Bank Transaction",
            Self::PeriodClosingVoucher(_) => "Period Closing Voucher",
            Self::PaymentReconciliation(_) => "Process Payment Reconciliation",
            Self::UnreconcilePayment(_) => "Unreconcile Payment",
            Self::RepostLedger(v) => v.voucher_type.as_str(),
        }
    }

    pub fn voucher_no(&self) -> &str {
        match self {
            Self::SalesInvoice(v) => &v.voucher_no,
            Self::PurchaseInvoice(v) => &v.voucher_no,
            Self::PosInvoice(v) => &v.voucher_no,
            Self::JournalEntry(v) => &v.voucher_no,
            Self::PaymentEntry(v) => &v.voucher_no,
            Self::BankTransactionReconcile(v) => &v.voucher_no,
            Self::PeriodClosingVoucher(v) => &v.voucher_no,
            Self::PaymentReconciliation(v) => &v.voucher_no,
            Self::UnreconcilePayment(v) => &v.voucher_no,
            Self::RepostLedger(v) => &v.voucher_no,
        }
    }

    pub fn posting_date(&self) -> NaiveDate {
        match self {
            Self::SalesInvoice(v) => v.posting_date,
            Self::PurchaseInvoice(v) => v.posting_date,
            Self::PosInvoice(v) => v.posting_date,
            Self::JournalEntry(v) => v.posting_date,
            Self::PaymentEntry(v) => v.posting_date,
            Self::BankTransactionReconcile(v) => v.posting_date,
            Self::PeriodClosingVoucher(v) => v.posting_date,
            Self::PaymentReconciliation(v) => v.posting_date,
            Self::UnreconcilePayment(v) => v.posting_date,
            Self::RepostLedger(v) => v.posting_date,
        }
    }
}

/// Planned immutable `doc_gl_entry` row ready for persistence inside `AuthorizedTx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedGlEntry {
    pub posting_date: NaiveDate,
    pub transaction_date: Option<NaiveDate>,
    pub fiscal_year: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub company: String,
    pub account: String,
    pub account_currency: String,
    pub against: Option<String>,
    pub party_type: Option<String>,
    pub party: Option<String>,
    pub voucher_type: String,
    pub voucher_no: String,
    pub voucher_subtype: Option<String>,
    pub voucher_detail_no: Option<String>,
    pub against_voucher_type: Option<String>,
    pub against_voucher: Option<String>,
    pub transaction_currency: String,
    pub transaction_exchange_rate: Decimal,
    pub reporting_currency_exchange_rate: Decimal,
    pub debit: Decimal,
    pub credit: Decimal,
    pub debit_in_account_currency: Decimal,
    pub credit_in_account_currency: Decimal,
    pub debit_in_transaction_currency: Decimal,
    pub credit_in_transaction_currency: Decimal,
    pub debit_in_reporting_currency: Decimal,
    pub credit_in_reporting_currency: Decimal,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub is_opening: YesNoFlag,
    pub is_advance: YesNoFlag,
    pub is_cancelled: bool,
    pub remarks: Option<String>,
}

/// Planned immutable `doc_payment_ledger_entry` row ready for persistence inside `AuthorizedTx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedPaymentLedgerEntry {
    pub posting_date: NaiveDate,
    pub company: String,
    pub account_type: PartyLedgerAccountType,
    pub account: String,
    pub party_type: String,
    pub party: String,
    pub due_date: Option<NaiveDate>,
    pub voucher_type: String,
    pub voucher_no: String,
    pub voucher_detail_no: Option<String>,
    pub against_voucher_type: String,
    pub against_voucher_no: String,
    /// Signed base currency impact (`> 0` increases open invoice obligation; `< 0` settles/reduces it).
    pub amount: Decimal,
    pub account_currency: String,
    /// Signed account currency impact (`> 0` increases open invoice obligation; `< 0` settles/reduces it).
    pub amount_in_account_currency: Decimal,
    pub cost_center: Option<String>,
    pub project: Option<String>,
    pub finance_book: Option<String>,
    pub delinked: bool,
    pub remarks: Option<String>,
}

/// Deterministic, balanced double-entry posting plan emitted by [`crate::LedgerEngine::plan_submit`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerPostingPlan {
    pub voucher_type: String,
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub gl_entries: Vec<PlannedGlEntry>,
    pub payment_ledger_entries: Vec<PlannedPaymentLedgerEntry>,
    /// Signed round-off adjustment (`debit - credit`) posted to `round_off_account` (`0` if none needed).
    pub round_off_applied_base: Decimal,
    pub total_debit_base: Decimal,
    pub total_credit_base: Decimal,
}

/// Persisted `doc_gl_entry` row with its primary key `name` (`id`), passed into [`crate::LedgerEngine::plan_cancel`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExistingGlEntry {
    pub id: String,
    pub entry: PlannedGlEntry,
}

/// Persisted `doc_payment_ledger_entry` row with its primary key `name` (`id`), passed into [`crate::LedgerEngine::plan_cancel`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExistingPaymentLedgerEntry {
    pub id: String,
    pub entry: PlannedPaymentLedgerEntry,
}

/// Dual-Mark + Symmetric Reverse plan returned by [`crate::LedgerEngine::plan_cancel`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerCancelPlan {
    pub mark_cancelled_gl_ids: Vec<String>,
    pub reverse_gl_entries: Vec<PlannedGlEntry>,
    pub mark_delinked_ple_ids: Vec<String>,
    pub reverse_ple_entries: Vec<PlannedPaymentLedgerEntry>,
}

/// Metadata identifying the repost voucher emitting append-only [`crate::LedgerEngine::plan_delta_gl`] entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepostReference {
    pub voucher_type: String,
    pub voucher_no: String,
    pub posting_date: NaiveDate,
    pub company: String,
    pub finance_book: Option<String>,
    pub remarks: Option<String>,
}
