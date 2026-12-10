use countimo_types::CountimoError;
use thiserror::Error;

/// Domain errors returned by the pure-Rust print pipeline.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PrintError {
    #[error("ukuran kertas tidak didukung renderer ini: {0}")]
    UnsupportedPaper(String),

    #[error("layout cetak tidak valid: {0}")]
    InvalidLayout(String),

    #[error("logo tidak valid: {0}")]
    InvalidLogo(String),

    #[error("logo melebihi batas 2 MB ({0} byte)")]
    LogoTooLarge(usize),

    #[error("gagal decode PNG: {0}")]
    Png(String),

    #[error("gagal decode JPEG: {0}")]
    Jpeg(String),

    #[error("gagal membuat PDF: {0}")]
    Pdf(String),

    #[error("gagal membuat XLSX: {0}")]
    Xlsx(String),
}

impl From<PrintError> for CountimoError {
    fn from(err: PrintError) -> Self {
        match err {
            PrintError::UnsupportedPaper(_)
            | PrintError::InvalidLayout(_)
            | PrintError::InvalidLogo(_)
            | PrintError::LogoTooLarge(_) => Self::ValidationFailed(err.to_string()),
            PrintError::Png(_) | PrintError::Jpeg(_) | PrintError::Pdf(_) | PrintError::Xlsx(_) => {
                Self::ValidationFailed(err.to_string())
            }
        }
    }
}
