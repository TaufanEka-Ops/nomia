use countimo_types::CountimoError;
use thiserror::Error;

/// Errors returned by `countimo-rbac` authentication, session, policy, and RLS operations.
#[derive(Debug, Error)]
pub enum RbacError {
    #[error("autentikasi gagal: {0}")]
    Unauthorized(String),

    #[error("akses ditolak: {0}")]
    Forbidden(String),

    #[error("terlalu banyak percobaan gagal: {0}")]
    TooManyRequests(String),

    #[error("konflik akun atau sesi: {0}")]
    Conflict(String),

    #[error("validasi RBAC gagal: {0}")]
    Validation(String),

    #[error("kesalahan penyimpanan RBAC: {0}")]
    Storage(String),
}

impl From<RbacError> for CountimoError {
    fn from(err: RbacError) -> Self {
        match err {
            RbacError::Unauthorized(msg) => Self::Unauthorized(msg),
            RbacError::Forbidden(msg) => Self::Forbidden(msg),
            RbacError::TooManyRequests(msg) => Self::TooManyRequests(msg),
            RbacError::Conflict(msg) => Self::Conflict(msg),
            RbacError::Validation(msg) => Self::ValidationFailed(msg),
            RbacError::Storage(msg) => Self::ValidationFailed(msg),
        }
    }
}
