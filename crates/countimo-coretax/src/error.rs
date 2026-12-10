use countimo_types::CountimoError;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Machine-readable code identifying a specific CoreTax pre-export validation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationIssueCode {
    EmptyBatch,
    EmptyBatchId,
    DuplicateInvoiceId,
    DuplicateTaxInvoiceNumber,
    InvalidSellerTin,
    InvalidSellerIdtku,
    MissingInvoiceId,
    MissingBuyerName,
    MissingBuyerAddress,
    MissingBuyerCountry,
    InvalidBuyerTin,
    InvalidBuyerDocumentNumber,
    InvalidBuyerIdtku,
    MissingFacilityInfo,
    InvalidOtherTaxBaseMath,
    InvalidVatRateForCode04,
    AlreadyApprovedWithoutReplacement,
    AssignedToOtherActiveBatch,
    ReplacementOptMismatch,
    InvalidXmlCharacter,
    EmptyLines,
    InvalidLineItem,
    HeaderLineTotalMismatch,
}

/// Single validation issue collected during non-short-circuiting batch validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceValidationIssue {
    /// `None` for batch-level errors (e.g., empty batch or invalid seller TIN); `Some` for invoice-level errors.
    pub invoice_id: Option<String>,
    pub field: String,
    pub code: ValidationIssueCode,
    pub message: String,
}

/// Full report of all pre-export validation errors found across a [`crate::CoreTaxBatch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchValidationReport {
    pub batch_id: String,
    pub invoice_count: usize,
    pub issues: Vec<InvoiceValidationIssue>,
}

impl BatchValidationReport {
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }

    pub fn issue_count(&self) -> usize {
        self.issues.len()
    }

    pub fn issues_for_invoice(&self, invoice_id: &str) -> Vec<&InvoiceValidationIssue> {
        self.issues
            .iter()
            .filter(|issue| issue.invoice_id.as_deref() == Some(invoice_id))
            .collect()
    }

    pub fn summary_message(&self) -> String {
        if self.issues.is_empty() {
            return format!(
                "batch '{}' valid ({} faktur)",
                self.batch_id, self.invoice_count
            );
        }
        let details: Vec<String> = self
            .issues
            .iter()
            .take(5)
            .map(|issue| match &issue.invoice_id {
                Some(inv) => format!("[{inv}:{}] {}", issue.field, issue.message),
                None => format!("[{}] {}", issue.field, issue.message),
            })
            .collect();
        let suffix = if self.issues.len() > 5 {
            format!(" (+{} kesalahan lainnya)", self.issues.len() - 5)
        } else {
            String::new()
        };
        format!(
            "validasi batch '{}' gagal ({} kesalahan): {}{}",
            self.batch_id,
            self.issues.len(),
            details.join("; "),
            suffix
        )
    }

    pub fn to_json_value(&self) -> Result<serde_json::Value, CoreTaxError> {
        serde_json::to_value(self).map_err(|err| CoreTaxError::Serialization(err.to_string()))
    }
}

/// Summary returned when [`crate::CoreTaxEngine::validate_batch`] passes with zero errors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchValidationSummary {
    pub batch_id: String,
    pub invoice_count: usize,
    pub total_tax_base: Decimal,
    pub total_other_tax_base: Decimal,
    pub total_vat_amount: Decimal,
    pub total_stlg_amount: Decimal,
    pub replacement_count: usize,
}

/// Errors returned by [`crate::CoreTaxEngine`] operations.
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoreTaxError {
    #[error("input perhitungan pajak CoreTax tidak valid: {0}")]
    InvalidTaxInput(String),

    #[error("{}", .0.summary_message())]
    BatchValidationFailed(BatchValidationReport),

    #[error("versi skema XML CoreTax tidak didukung: {0}")]
    UnsupportedSchemaVersion(String),

    #[error("gagal membuat XML CoreTax: {0}")]
    XmlSerialization(String),

    #[error("gagal mem-parsing XML CoreTax: {0}")]
    XmlParse(String),

    #[error("verifikasi round-trip XML CoreTax gagal: {0}")]
    XmlRoundTripMismatch(String),

    #[error("alokasi NSFP gagal: {0}")]
    NsfpAllocation(String),

    #[error("pengenal pajak CoreTax tidak valid: {0}")]
    InvalidIdentifier(String),

    #[error("gagal serialisasi metadata CoreTax: {0}")]
    Serialization(String),
}

impl From<CoreTaxError> for CountimoError {
    fn from(err: CoreTaxError) -> Self {
        match err {
            CoreTaxError::InvalidTaxInput(msg)
            | CoreTaxError::UnsupportedSchemaVersion(msg)
            | CoreTaxError::XmlSerialization(msg)
            | CoreTaxError::XmlParse(msg)
            | CoreTaxError::XmlRoundTripMismatch(msg)
            | CoreTaxError::InvalidIdentifier(msg)
            | CoreTaxError::Serialization(msg) => Self::ValidationFailed(msg),
            CoreTaxError::BatchValidationFailed(report) => {
                Self::ValidationFailed(report.summary_message())
            }
            CoreTaxError::NsfpAllocation(msg) => Self::Conflict(msg),
        }
    }
}
