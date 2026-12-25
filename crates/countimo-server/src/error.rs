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

    #[error("permintaan tidak valid: {0}")]
    BadRequest(String),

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
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, "BAD_REQUEST"),
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "VALIDATION_FAILED"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "CONFLICT"),
            Self::Database(err) => classify_database_error(err),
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

fn classify_database_error(err: &sqlx::Error) -> (StatusCode, &'static str) {
    match err {
        sqlx::Error::Database(db_err) => classify_database_code(db_err.code().as_deref()),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR"),
    }
}

fn classify_database_code(code: Option<&str>) -> (StatusCode, &'static str) {
    match code {
        Some("23505") => (StatusCode::CONFLICT, "DUPLICATE_KEY"),
        Some("23502" | "23503" | "23514" | "22P02" | "22001" | "22003") => {
            (StatusCode::UNPROCESSABLE_ENTITY, "VALIDATION_FAILED")
        }
        Some("40001" | "40P01") => (StatusCode::CONFLICT, "CONFLICT"),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR"),
    }
}

#[cfg(test)]
mod tests {
    use super::classify_database_code;
    use axum::http::StatusCode;

    #[test]
    fn database_error_codes_classify_to_4xx() {
        assert_eq!(
            classify_database_code(Some("23505")),
            (StatusCode::CONFLICT, "DUPLICATE_KEY")
        );
        for code in ["23502", "23503", "23514", "22P02", "22001", "22003"] {
            assert_eq!(
                classify_database_code(Some(code)),
                (StatusCode::UNPROCESSABLE_ENTITY, "VALIDATION_FAILED")
            );
        }
        for code in ["40001", "40P01"] {
            assert_eq!(
                classify_database_code(Some(code)),
                (StatusCode::CONFLICT, "CONFLICT")
            );
        }
        assert_eq!(
            classify_database_code(Some("XX000")),
            (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR")
        );
    }
}
