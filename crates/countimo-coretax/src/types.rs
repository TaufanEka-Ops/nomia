use std::fmt;
use std::str::FromStr;

use chrono::NaiveDate;
use countimo_types::{DocStatus, TaxTransactionCode};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::CoreTaxError;

/// Rounding policy supported by [`crate::CoreTaxEngine::calculate_invoice_tax`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum CoreTaxRounding {
    /// Standard half-up rounding to 2 decimal places (`MidpointAwayFromZero`).
    #[default]
    HalfUpDp2,
    /// Floor to whole Indonesian Rupiah (`0` decimal places, `ToNegativeInfinity`).
    FloorRupiah,
}

/// Versioned DJP CoreTax XML bulk schema selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum CoreTaxSchemaVersion {
    #[default]
    V1,
}

impl CoreTaxSchemaVersion {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V1 => "V1",
        }
    }
}

/// Buyer identification document type matching `doc_customer.customer_id_type` CHECK constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuyerDocumentType {
    #[serde(rename = "TIN")]
    Tin,
    #[serde(rename = "National ID")]
    NationalId,
    #[serde(rename = "Passport")]
    Passport,
    #[serde(rename = "Other ID")]
    OtherId,
}

impl BuyerDocumentType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tin => "TIN",
            Self::NationalId => "National ID",
            Self::Passport => "Passport",
            Self::OtherId => "Other ID",
        }
    }
}

impl fmt::Display for BuyerDocumentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for BuyerDocumentType {
    type Err = CoreTaxError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "TIN" => Ok(Self::Tin),
            "National ID" => Ok(Self::NationalId),
            "Passport" => Ok(Self::Passport),
            "Other ID" => Ok(Self::OtherId),
            other => Err(CoreTaxError::InvalidIdentifier(format!(
                "tipe dokumen pembeli tidak dikenal: {other}"
            ))),
        }
    }
}

/// Goods vs. Services indicator matching `doc_item.barang_jasa_opt` (`'A'` / `'B'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum GoodsServiceOpt {
    #[default]
    #[serde(rename = "A")]
    Goods,
    #[serde(rename = "B")]
    Services,
}

impl GoodsServiceOpt {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Goods => "A",
            Self::Services => "B",
        }
    }
}

impl fmt::Display for GoodsServiceOpt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for GoodsServiceOpt {
    type Err = CoreTaxError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "A" => Ok(Self::Goods),
            "B" => Ok(Self::Services),
            other => Err(CoreTaxError::XmlParse(format!(
                "nilai Opt GoodService tidak valid (harus A atau B): {other}"
            ))),
        }
    }
}

/// `<TaxInvoiceOpt>` value in DJP CoreTax XML V1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TaxInvoiceOpt {
    #[default]
    Normal,
    Replacement,
}

impl TaxInvoiceOpt {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Replacement => "Replacement",
        }
    }
}

impl fmt::Display for TaxInvoiceOpt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TaxInvoiceOpt {
    type Err = CoreTaxError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "Normal" => Ok(Self::Normal),
            "Replacement" => Ok(Self::Replacement),
            other => Err(CoreTaxError::XmlParse(format!(
                "nilai TaxInvoiceOpt tidak valid: {other}"
            ))),
        }
    }
}

/// Sales Invoice CoreTax lifecycle status matching `doc_sales_invoice.coretax_status` CHECK constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoreTaxStatus {
    #[serde(rename = "APPROVED")]
    Approved,
    #[serde(rename = "AMENDED")]
    Amended,
    #[serde(rename = "REJECTED")]
    Rejected,
}

impl CoreTaxStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Approved => "APPROVED",
            Self::Amended => "AMENDED",
            Self::Rejected => "REJECTED",
        }
    }
}

impl fmt::Display for CoreTaxStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CoreTaxStatus {
    type Err = CoreTaxError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "APPROVED" => Ok(Self::Approved),
            "AMENDED" => Ok(Self::Amended),
            "REJECTED" => Ok(Self::Rejected),
            other => Err(CoreTaxError::InvalidIdentifier(format!(
                "status CoreTax tidak dikenal: {other}"
            ))),
        }
    }
}

/// VAT Output Metadata status matching `doc_vat_output_metadata.status` CHECK constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VatOutputStatus {
    #[serde(rename = "To Be Reviewed")]
    ToBeReviewed,
    #[serde(rename = "Draft")]
    Draft,
    #[serde(rename = "Approved")]
    Approved,
    #[serde(rename = "Received PDF")]
    ReceivedPdf,
}

impl VatOutputStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ToBeReviewed => "To Be Reviewed",
            Self::Draft => "Draft",
            Self::Approved => "Approved",
            Self::ReceivedPdf => "Received PDF",
        }
    }
}

impl fmt::Display for VatOutputStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatOutputStatus {
    type Err = CoreTaxError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "To Be Reviewed" => Ok(Self::ToBeReviewed),
            "Draft" => Ok(Self::Draft),
            "Approved" => Ok(Self::Approved),
            "Received PDF" => Ok(Self::ReceivedPdf),
            other => Err(CoreTaxError::InvalidIdentifier(format!(
                "status VAT Output tidak dikenal: {other}"
            ))),
        }
    }
}

/// NSFP slot status matching `doc_tax_invoice_number.status` CHECK constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaxInvoiceNumberStatus {
    #[serde(rename = "Available")]
    Available,
    #[serde(rename = "Used")]
    Used,
}

impl TaxInvoiceNumberStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Available => "Available",
            Self::Used => "Used",
        }
    }
}

impl fmt::Display for TaxInvoiceNumberStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TaxInvoiceNumberStatus {
    type Err = CoreTaxError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "Available" => Ok(Self::Available),
            "Used" => Ok(Self::Used),
            other => Err(CoreTaxError::InvalidIdentifier(format!(
                "status nomor faktur pajak (NSFP) tidak dikenal: {other}"
            ))),
        }
    }
}

/// Policy for `<OtherTaxBase>` on transaction codes other than `04` (`uses_dpp_nilai_lain == false`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum NonDppNilaiLainOtherBasePolicy {
    /// Emit `0` for `OtherTaxBase` when code `04` does not apply (matches `doc_sales_invoice` default).
    #[default]
    Zero,
    /// Mirror `TaxBase` into `OtherTaxBase` for non-`04` codes.
    SameAsTaxBase,
}

/// Configuration for [`crate::CoreTaxEngine::calculate_invoice_tax`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxTaxConfig {
    pub rounding: CoreTaxRounding,
    pub default_vat_rate: Decimal,
    pub non_dpp_nilai_lain_other_base: NonDppNilaiLainOtherBasePolicy,
}

impl Default for CoreTaxTaxConfig {
    fn default() -> Self {
        Self {
            rounding: CoreTaxRounding::HalfUpDp2,
            default_vat_rate: Decimal::new(12, 0),
            non_dpp_nilai_lain_other_base: NonDppNilaiLainOtherBasePolicy::Zero,
        }
    }
}

/// Input line item for CoreTax invoice tax calculation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxInvoiceLineInput {
    pub line_no: usize,
    pub item_code: String,
    pub item_name: String,
    pub opt: GoodsServiceOpt,
    pub goods_service_code: String,
    pub unit_code: String,
    pub qty: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
    /// Explicit VAT rate percentage (e.g., `11` or `12`). Defaults to `12` for `Code04` and `config.default_vat_rate` otherwise.
    pub vat_rate: Option<Decimal>,
    /// Luxury goods tax (PPnBM / STLG) percentage (e.g., `0`, `10`, `20`).
    pub stlg_rate: Decimal,
    pub price_includes_vat: bool,
}

/// Invoice-level input for CoreTax tax calculation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxInvoiceTaxInput {
    pub transaction_code: TaxTransactionCode,
    pub add_info: Option<String>,
    pub facility_stamp: Option<String>,
    pub lines: Vec<CoreTaxInvoiceLineInput>,
}

/// Calculated tax breakdown for a single line item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxLineTaxCalculation {
    pub line_no: usize,
    pub item_code: String,
    pub item_name: String,
    pub opt: GoodsServiceOpt,
    pub goods_service_code: String,
    pub unit_code: String,
    pub qty: Decimal,
    pub unit_price: Decimal,
    pub gross_amount: Decimal,
    pub discount: Decimal,
    pub tax_base: Decimal,
    pub other_tax_base: Decimal,
    pub vat_rate: Decimal,
    pub vat_amount: Decimal,
    pub stlg_rate: Decimal,
    pub stlg_amount: Decimal,
}

/// Calculated tax breakdown and totals for a full invoice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxTaxCalculation {
    pub transaction_code: TaxTransactionCode,
    pub rounding: CoreTaxRounding,
    pub requires_facility_info: bool,
    pub uses_dpp_nilai_lain: bool,
    pub has_complete_facility_info: bool,
    pub lines: Vec<CoreTaxLineTaxCalculation>,
    pub total_tax_base: Decimal,
    pub total_other_tax_base: Decimal,
    pub total_vat_amount: Decimal,
    pub total_stlg_amount: Decimal,
}

/// Single `<GoodService>` line item inside a [`CoreTaxBatchInvoice`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxBatchLine {
    pub opt: GoodsServiceOpt,
    pub code: String,
    pub name: String,
    pub unit_code: String,
    pub price: Decimal,
    pub qty: Decimal,
    pub total_discount: Decimal,
    pub tax_base: Decimal,
    pub other_tax_base: Decimal,
    pub vat_rate: Decimal,
    pub vat: Decimal,
    pub stlg_rate: Decimal,
    pub stlg: Decimal,
}

/// Single `<TaxInvoice>` record inside a [`CoreTaxBatch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxBatchInvoice {
    pub invoice_id: String,
    pub tax_invoice_number: Option<String>,
    pub tax_invoice_date: NaiveDate,
    pub tax_invoice_opt: TaxInvoiceOpt,
    pub is_replacement: bool,
    pub transaction_code: TaxTransactionCode,
    pub add_info: Option<String>,
    pub custom_doc: Option<String>,
    pub custom_doc_month_year: Option<String>,
    pub ref_desc: Option<String>,
    pub facility_stamp: Option<String>,
    pub seller_idtku: String,
    pub buyer_tin: String,
    pub buyer_document: BuyerDocumentType,
    pub buyer_country: String,
    pub buyer_document_number: Option<String>,
    pub buyer_name: String,
    pub buyer_address: String,
    pub buyer_email: Option<String>,
    pub buyer_idtku: Option<String>,
    pub coretax_status: Option<CoreTaxStatus>,
    pub active_exporter_batch: Option<String>,
    pub lines: Vec<CoreTaxBatchLine>,
    pub total_tax_base: Decimal,
    pub total_other_tax_base: Decimal,
    pub total_vat_amount: Decimal,
    pub total_stlg_amount: Decimal,
}

/// Batch of invoices ready for CoreTax pre-export validation and XML generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxBatch {
    pub batch_id: String,
    pub company: String,
    pub seller_tin: String,
    pub invoices: Vec<CoreTaxBatchInvoice>,
}

/// Output of [`crate::CoreTaxEngine::export_xml`] after passing validation and round-trip check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreTaxXmlOutput {
    pub schema_version: CoreTaxSchemaVersion,
    pub xml: String,
    pub invoice_count: usize,
    pub total_tax_base: Decimal,
    pub total_other_tax_base: Decimal,
    pub total_vat: Decimal,
    pub total_stlg: Decimal,
}

impl CoreTaxXmlOutput {
    pub fn metadata_json(&self) -> Result<serde_json::Value, CoreTaxError> {
        serde_json::to_value(self).map_err(|err| CoreTaxError::Serialization(err.to_string()))
    }
}

/// Parsed representation of `<TaxInvoice>` from CoreTax XML V1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedTaxInvoice {
    pub tax_invoice_date: NaiveDate,
    pub tax_invoice_opt: TaxInvoiceOpt,
    pub transaction_code: TaxTransactionCode,
    pub add_info: Option<String>,
    pub custom_doc: Option<String>,
    pub custom_doc_month_year: Option<String>,
    pub ref_desc: Option<String>,
    pub facility_stamp: Option<String>,
    pub seller_idtku: String,
    pub buyer_tin: String,
    pub buyer_document: BuyerDocumentType,
    pub buyer_country: String,
    pub buyer_document_number: Option<String>,
    pub buyer_name: String,
    pub buyer_address: String,
    pub buyer_email: Option<String>,
    pub buyer_idtku: Option<String>,
    pub lines: Vec<CoreTaxBatchLine>,
}

/// Parsed representation of `<TaxInvoiceBulk>` returned by [`crate::CoreTaxEngine::parse_xml`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedTaxInvoiceBulk {
    pub schema_version: CoreTaxSchemaVersion,
    pub seller_tin: String,
    pub invoices: Vec<ParsedTaxInvoice>,
}

impl ParsedTaxInvoiceBulk {
    /// Converts parsed XML invoices back into a [`CoreTaxBatch`] by deriving header totals from lines.
    pub fn to_batch(
        &self,
        batch_id: impl Into<String>,
        company: impl Into<String>,
    ) -> CoreTaxBatch {
        let invoices = self
            .invoices
            .iter()
            .enumerate()
            .map(|(idx, inv)| {
                let total_tax_base = inv
                    .lines
                    .iter()
                    .fold(Decimal::ZERO, |acc, l| acc.saturating_add(l.tax_base));
                let total_other_tax_base = inv
                    .lines
                    .iter()
                    .fold(Decimal::ZERO, |acc, l| acc.saturating_add(l.other_tax_base));
                let total_vat_amount = inv
                    .lines
                    .iter()
                    .fold(Decimal::ZERO, |acc, l| acc.saturating_add(l.vat));
                let total_stlg_amount = inv
                    .lines
                    .iter()
                    .fold(Decimal::ZERO, |acc, l| acc.saturating_add(l.stlg));
                CoreTaxBatchInvoice {
                    invoice_id: inv
                        .ref_desc
                        .clone()
                        .unwrap_or_else(|| format!("XML-INV-{}", idx + 1)),
                    tax_invoice_number: None,
                    tax_invoice_date: inv.tax_invoice_date,
                    tax_invoice_opt: inv.tax_invoice_opt,
                    is_replacement: inv.tax_invoice_opt == TaxInvoiceOpt::Replacement,
                    transaction_code: inv.transaction_code,
                    add_info: inv.add_info.clone(),
                    custom_doc: inv.custom_doc.clone(),
                    custom_doc_month_year: inv.custom_doc_month_year.clone(),
                    ref_desc: inv.ref_desc.clone(),
                    facility_stamp: inv.facility_stamp.clone(),
                    seller_idtku: inv.seller_idtku.clone(),
                    buyer_tin: inv.buyer_tin.clone(),
                    buyer_document: inv.buyer_document,
                    buyer_country: inv.buyer_country.clone(),
                    buyer_document_number: inv.buyer_document_number.clone(),
                    buyer_name: inv.buyer_name.clone(),
                    buyer_address: inv.buyer_address.clone(),
                    buyer_email: inv.buyer_email.clone(),
                    buyer_idtku: inv.buyer_idtku.clone(),
                    coretax_status: None,
                    active_exporter_batch: None,
                    lines: inv.lines.clone(),
                    total_tax_base,
                    total_other_tax_base,
                    total_vat_amount,
                    total_stlg_amount,
                }
            })
            .collect();

        CoreTaxBatch {
            batch_id: batch_id.into(),
            company: company.into(),
            seller_tin: self.seller_tin.clone(),
            invoices,
        }
    }
}

/// Pool slot from `doc_tax_invoice_number` for NSFP allocation planning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NsfpPoolEntry {
    pub pool_id: String,
    pub tax_invoice_number: String,
    pub tax_invoice_number_formatted: String,
    pub company: String,
    pub status: TaxInvoiceNumberStatus,
    pub is_invoice_cancelled: bool,
    pub linked_si: Option<String>,
}

/// Candidate Sales Invoice for NSFP allocation planning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NsfpAllocationCandidate {
    pub sales_invoice_id: String,
    pub company: String,
    pub posting_date: NaiveDate,
    pub customer: String,
    pub customer_pkp: bool,
    pub docstatus: DocStatus,
    pub is_return: bool,
    pub is_opening_entry: bool,
    pub existing_tax_invoice_number: Option<String>,
}

/// Customer PKP filter matching `doc_tax_invoice_exporter.customer_type` CHECK constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum NsfpCustomerFilter {
    #[default]
    #[serde(rename = "All")]
    All,
    #[serde(rename = "PKP")]
    PkpOnly,
    #[serde(rename = "Non PKP")]
    NonPkpOnly,
}

impl NsfpCustomerFilter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::PkpOnly => "PKP",
            Self::NonPkpOnly => "Non PKP",
        }
    }
}

impl fmt::Display for NsfpCustomerFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for NsfpCustomerFilter {
    type Err = CoreTaxError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "All" => Ok(Self::All),
            "PKP" => Ok(Self::PkpOnly),
            "Non PKP" => Ok(Self::NonPkpOnly),
            other => Err(CoreTaxError::InvalidIdentifier(format!(
                "filter pelanggan NSFP tidak dikenal: {other}"
            ))),
        }
    }
}

/// Policy controlling deterministic NSFP allocation in [`crate::CoreTaxEngine::plan_nsfp_allocation`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NsfpAllocationPolicy {
    pub company: String,
    pub customer_filter: NsfpCustomerFilter,
    pub exclude_returns: bool,
    pub exclude_opening_entries: bool,
    pub assign_one_per_customer: bool,
    pub fail_on_shortage: bool,
}

impl NsfpAllocationPolicy {
    pub fn new(company: impl Into<String>) -> Self {
        Self {
            company: company.into(),
            customer_filter: NsfpCustomerFilter::All,
            exclude_returns: true,
            exclude_opening_entries: true,
            assign_one_per_customer: false,
            fail_on_shortage: false,
        }
    }
}

/// Single deterministic pairing of an invoice to an NSFP pool entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NsfpAssignment {
    pub sales_invoice_id: String,
    pub customer: String,
    pub posting_date: NaiveDate,
    pub pool_id: String,
    pub tax_invoice_number: String,
    pub tax_invoice_number_formatted: String,
}

/// Reason a candidate invoice was skipped prior to NSFP pairing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NsfpSkipReason {
    DifferentCompany,
    NotSubmitted,
    AlreadyHasTaxInvoiceNumber,
    CustomerFilterMismatch,
    ReturnInvoiceExcluded,
    OpeningEntryExcluded,
}

/// Candidate invoice excluded from NSFP pairing with an explicit reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedNsfpCandidate {
    pub sales_invoice_id: String,
    pub reason: NsfpSkipReason,
}

/// Eligible invoice that could not be assigned an NSFP slot due to pool exhaustion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnassignedNsfpCandidate {
    pub sales_invoice_id: String,
    pub posting_date: NaiveDate,
    pub reason: String,
}

/// Deterministic output plan from [`crate::CoreTaxEngine::plan_nsfp_allocation`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NsfpAllocationPlan {
    pub company: String,
    pub assignments: Vec<NsfpAssignment>,
    pub unassigned_invoices: Vec<UnassignedNsfpCandidate>,
    pub skipped_invoices: Vec<SkippedNsfpCandidate>,
    pub remaining_pool_count: usize,
}

impl NsfpAllocationPlan {
    pub fn to_json_value(&self) -> Result<serde_json::Value, CoreTaxError> {
        serde_json::to_value(self).map_err(|err| CoreTaxError::Serialization(err.to_string()))
    }
}
