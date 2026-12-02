use thiserror::Error;

/// Domain-level errors shared across Countimo server, metadata, and client crates.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CountimoError {
    #[error("transisi status dokumen tidak valid dari {from} ke {to}")]
    InvalidTransition { from: i16, to: i16 },

    #[error("nilai desimal tidak valid: {0}")]
    InvalidDecimal(String),

    #[error("pengenal slug tidak valid: {0}")]
    InvalidIdentifier(String),

    #[error("validasi gagal: {0}")]
    ValidationFailed(String),

    #[error("entitas tidak ditemukan: {0}")]
    NotFound(String),
}
