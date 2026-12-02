use thiserror::Error;

#[derive(Debug, Error)]
pub enum CodegenError {
    #[error("kesalahan metadata: {0}")]
    Metadata(#[from] countimo_metadata::MetadataError),

    #[error("kesalahan serialisasi JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("kesalahan I/O pada {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("gagal membangkitkan skema: {0}")]
    Generation(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftReport {
    pub path: String,
    pub reason: String,
}
