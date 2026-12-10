use countimo_ledger::LedgerError;
use countimo_types::{CountimoError, ValuationMethod};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Domain errors returned by [`crate::StockEngine`] and its valuation/posting helpers.
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StockError {
    #[error(
        "stok {item_code} di gudang {warehouse} tidak mencukupi: diminta {requested}, tersedia {available}"
    )]
    InsufficientStock {
        item_code: String,
        warehouse: String,
        requested: Decimal,
        available: Decimal,
    },

    #[error("gudang sumber dan tujuan harus ditentukan pada tujuan {purpose}")]
    MissingWarehouse { purpose: String },

    #[error("baris {detail_no} tidak memiliki item_code")]
    MissingItemCode { detail_no: String },

    #[error("metode valuasi {0} belum didukung (hanya FIFO dan Moving Average)")]
    UnsupportedValuationMethod(ValuationMethod),

    #[error("perusahaan tidak cocok pada {context}: diharapkan '{expected}', ditemukan '{found}'")]
    CompanyMismatch {
        expected: String,
        found: String,
        context: String,
    },

    #[error("input voucher stok tidak valid: {0}")]
    InvalidVoucherInput(String),

    #[error("rangkaian valuasi tidak valid: {0}")]
    InvalidReplayInput(String),

    #[error("jumlah stok tidak boleh negatif pada {item_code}/{warehouse}: {qty}")]
    NegativeQuantity {
        item_code: String,
        warehouse: String,
        qty: Decimal,
    },

    #[error("overflow aritmetika Decimal pada valuasi stok: {0}")]
    DecimalOverflow(String),

    #[error("akun GL {account} belum dikonfigurasi pada StockGlConfig")]
    MissingGlAccount { account: String },

    #[error(transparent)]
    Ledger(#[from] LedgerError),
}

impl From<StockError> for CountimoError {
    fn from(err: StockError) -> Self {
        match err {
            StockError::InsufficientStock { .. } => Self::Conflict(err.to_string()),
            StockError::UnsupportedValuationMethod(_)
            | StockError::MissingWarehouse { .. }
            | StockError::MissingItemCode { .. }
            | StockError::CompanyMismatch { .. }
            | StockError::InvalidVoucherInput(_)
            | StockError::InvalidReplayInput(_)
            | StockError::NegativeQuantity { .. }
            | StockError::MissingGlAccount { .. } => Self::ValidationFailed(err.to_string()),
            StockError::DecimalOverflow(_) => Self::InvalidDecimal(err.to_string()),
            StockError::Ledger(inner) => inner.into(),
        }
    }
}
