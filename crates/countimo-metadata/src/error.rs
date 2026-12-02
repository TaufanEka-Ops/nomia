use thiserror::Error;

#[derive(Debug, Error)]
pub enum MetadataError {
    #[error("gagal membaca berkas spesifikasi {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("gagal mem-parse JSON spesifikasi {path}: {source}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },

    #[error("spesifikasi metadata tidak valid: {0}")]
    InvalidSpec(String),
}
