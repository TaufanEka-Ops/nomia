use countimo_ledger::LedgerError;
use countimo_stock::StockError;
use countimo_types::CountimoError;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Domain errors returned by [`crate::ManufacturingEngine`].
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ManufacturingError {
    #[error("BOM '{bom_no}' untuk barang '{item_code}' tidak ditemukan")]
    BomNotFound { bom_no: String, item_code: String },

    #[error("siklus BOM terdeteksi: {}", path.join(" -> "))]
    BomCycleDetected { path: Vec<String> },

    #[error("BOM tidak valid: {0}")]
    InvalidBomInput(String),

    #[error("Work Order tidak valid: {0}")]
    InvalidWorkOrderInput(String),

    #[error("Job Card tidak valid: {0}")]
    InvalidJobCardInput(String),

    #[error("jumlah barang jadi harus lebih besar dari nol")]
    ZeroFinishedQuantity,

    #[error("Workstation '{workstation}' tidak memiliki tarif per jam pada konteks produksi")]
    MissingWorkstation { workstation: String },

    #[error("overflow aritmetika Decimal pada kalkulasi HPP: {0}")]
    DecimalOverflow(String),

    #[error(transparent)]
    Stock(#[from] StockError),

    #[error(transparent)]
    Ledger(#[from] LedgerError),
}

impl From<ManufacturingError> for CountimoError {
    fn from(err: ManufacturingError) -> Self {
        match err {
            ManufacturingError::BomNotFound { .. } => Self::NotFound(err.to_string()),
            ManufacturingError::Stock(inner) => inner.into(),
            ManufacturingError::Ledger(inner) => inner.into(),
            ManufacturingError::DecimalOverflow(_) => Self::InvalidDecimal(err.to_string()),
            ManufacturingError::BomCycleDetected { .. }
            | ManufacturingError::InvalidBomInput(_)
            | ManufacturingError::InvalidWorkOrderInput(_)
            | ManufacturingError::InvalidJobCardInput(_)
            | ManufacturingError::ZeroFinishedQuantity
            | ManufacturingError::MissingWorkstation { .. } => {
                Self::ValidationFailed(err.to_string())
            }
        }
    }
}
