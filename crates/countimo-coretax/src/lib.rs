//! Pure-Rust Indonesian DJP CoreTax tax math, batch validation, XML V1 export/round-trip,
//! and deterministic NSFP allocation planning (zero `sqlx`).
//!
//! Seam (`M2.4`):
//! - [`CoreTaxEngine::calculate_invoice_tax`]
//! - [`CoreTaxEngine::validate_batch`]
//! - [`CoreTaxEngine::export_xml`] & [`CoreTaxEngine::parse_xml`] (`CoreTaxSchemaVersion::V1`)
//! - [`CoreTaxEngine::plan_nsfp_allocation`]

pub mod error;
pub mod nsfp;
pub mod tax;
pub mod types;
pub mod validate;
pub mod xml;

pub use error::{
    BatchValidationReport, BatchValidationSummary, CoreTaxError, InvoiceValidationIssue,
    ValidationIssueCode,
};
pub use tax::round_coretax_amount;
pub use types::{
    BuyerDocumentType, CoreTaxBatch, CoreTaxBatchInvoice, CoreTaxBatchLine,
    CoreTaxInvoiceLineInput, CoreTaxInvoiceTaxInput, CoreTaxLineTaxCalculation, CoreTaxRounding,
    CoreTaxSchemaVersion, CoreTaxStatus, CoreTaxTaxCalculation, CoreTaxTaxConfig, CoreTaxXmlOutput,
    GoodsServiceOpt, NonDppNilaiLainOtherBasePolicy, NsfpAllocationCandidate, NsfpAllocationPlan,
    NsfpAllocationPolicy, NsfpAssignment, NsfpCustomerFilter, NsfpPoolEntry, NsfpSkipReason,
    ParsedTaxInvoice, ParsedTaxInvoiceBulk, SkippedNsfpCandidate, TaxInvoiceNumberStatus,
    TaxInvoiceOpt, UnassignedNsfpCandidate, VatOutputStatus,
};
pub use validate::{compose_nitku_22, is_all_zeros, is_exact_ascii_digits, normalize_npwp_16};

/// Pure-Rust Indonesian DJP CoreTax domain engine.
#[derive(Debug, Default, Clone, Copy)]
pub struct CoreTaxEngine;

impl CoreTaxEngine {
    /// Calculates DJP CoreTax line and header taxes for transaction codes `01`..`09`,
    /// including PMK 131/2024 code `04` (`OtherTaxBase = 11/12 * TaxBase`, `VATRate = 12%`),
    /// PPnBM (`stlg_rate`), VAT-inclusive pricing, and configurable rounding (`HalfUpDp2` / `FloorRupiah`).
    pub fn calculate_invoice_tax(
        &self,
        input: &CoreTaxInvoiceTaxInput,
        config: &CoreTaxTaxConfig,
    ) -> Result<CoreTaxTaxCalculation, CoreTaxError> {
        tax::calculate_invoice_tax_impl(input, config)
    }

    /// Validates an entire CoreTax export batch without short-circuiting, collecting
    /// every validation error across all invoices and fields into [`BatchValidationReport`].
    pub fn validate_batch(
        &self,
        batch: &CoreTaxBatch,
    ) -> Result<BatchValidationSummary, CoreTaxError> {
        validate::validate_batch_impl(batch)
    }

    /// Validates `batch`, serializes it into DJP `<TaxInvoiceBulk>` XML using `quick-xml`,
    /// and runs mandatory round-trip [`Self::parse_xml`] verification before returning.
    pub fn export_xml(
        &self,
        batch: &CoreTaxBatch,
        version: CoreTaxSchemaVersion,
    ) -> Result<CoreTaxXmlOutput, CoreTaxError> {
        xml::export_xml_impl(batch, version)
    }

    /// Parses DJP `<TaxInvoiceBulk>` XML while enforcing strict XSD element sequence
    /// (including `<BuyerAdress>`) and entity/character-reference decoding.
    pub fn parse_xml(
        &self,
        xml: &str,
        version: CoreTaxSchemaVersion,
    ) -> Result<ParsedTaxInvoiceBulk, CoreTaxError> {
        xml::parse_xml_impl(xml, version)
    }

    /// Deterministically pairs available NSFP slots (`Available`, non-cancelled, unlinked)
    /// to eligible submitted Sales Invoices without an existing tax invoice number.
    pub fn plan_nsfp_allocation(
        &self,
        pool: &[NsfpPoolEntry],
        candidates: &[NsfpAllocationCandidate],
        policy: &NsfpAllocationPolicy,
    ) -> Result<NsfpAllocationPlan, CoreTaxError> {
        nsfp::plan_nsfp_allocation_impl(pool, candidates, policy)
    }
}
