use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use countimo_rbac::RbacError;
use countimo_types::CountimoError;
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("autentikasi diperlukan: {0}")]
    Unauthorized(String),

    #[error("akses ditolak: {0}")]
    Forbidden(String),

    #[error("terlalu banyak permintaan: {0}")]
    TooManyRequests(String),

    #[error("entitas tidak ditemukan: {0}")]
    NotFound(String),

    #[error("validasi gagal: {0}")]
    Validation(String),

    #[error("konflik data: {0}")]
    Conflict(String),

    #[error("kesalahan basis data: {0}")]
    Database(#[from] sqlx::Error),

    #[error("kapabilitas tidak tersedia di server: {0}")]
    NotImplemented(String),

    #[error("kesalahan internal: {0}")]
    Internal(String),
}

impl From<CountimoError> for ServerError {
    fn from(err: CountimoError) -> Self {
        match err {
            CountimoError::Unauthorized(msg) => Self::Unauthorized(msg),
            CountimoError::Forbidden(msg) => Self::Forbidden(msg),
            CountimoError::TooManyRequests(msg) => Self::TooManyRequests(msg),
            CountimoError::NotFound(msg) => Self::NotFound(msg),
            CountimoError::Conflict(msg) => Self::Conflict(msg),
            CountimoError::InvalidTransition { .. }
            | CountimoError::InvalidDecimal(_)
            | CountimoError::InvalidIdentifier(_)
            | CountimoError::ValidationFailed(_) => Self::Validation(err.to_string()),
        }
    }
}

impl From<RbacError> for ServerError {
    fn from(err: RbacError) -> Self {
        match err {
            RbacError::Unauthorized(msg) => Self::Unauthorized(msg),
            RbacError::Forbidden(msg) => Self::Forbidden(msg),
            RbacError::TooManyRequests(msg) => Self::TooManyRequests(msg),
            RbacError::Conflict(msg) => Self::Conflict(msg),
            RbacError::Validation(msg) => Self::Validation(msg),
            RbacError::Storage(msg) => Self::Internal(msg),
        }
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            Self::Unauthorized(_) => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),
            Self::Forbidden(_) => (StatusCode::FORBIDDEN, "FORBIDDEN"),
            Self::TooManyRequests(_) => (StatusCode::TOO_MANY_REQUESTS, "TOO_MANY_REQUESTS"),
            Self::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "VALIDATION_FAILED"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "CONFLICT"),
            Self::Database(sqlx::Error::Database(db_err))
                if db_err.code().as_deref() == Some("23505") =>
            {
                (StatusCode::CONFLICT, "DUPLICATE_KEY")
            }
            Self::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR"),
            Self::NotImplemented(_) => (StatusCode::NOT_IMPLEMENTED, "NOT_IMPLEMENTED"),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR"),
        };
        let body = Json(json!({
            "code": code,
            "error": self.to_string(),
        }));
        (status, body).into_response()
    }
}
