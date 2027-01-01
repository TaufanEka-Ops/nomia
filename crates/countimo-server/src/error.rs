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
        let (status, code, public_msg, error_id) = match &self {
            Self::Unauthorized(_) => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
                self.to_string(),
                None,
            ),
            Self::Forbidden(_) => (StatusCode::FORBIDDEN, "FORBIDDEN", self.to_string(), None),
            Self::TooManyRequests(_) => (
                StatusCode::TOO_MANY_REQUESTS,
                "TOO_MANY_REQUESTS",
                self.to_string(),
                None,
            ),
            Self::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND", self.to_string(), None),
            Self::BadRequest(_) => (
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
                self.to_string(),
                None,
            ),
            Self::Validation(_) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_FAILED",
                self.to_string(),
                None,
            ),
            Self::Conflict(_) => (StatusCode::CONFLICT, "CONFLICT", self.to_string(), None),
            Self::NotImplemented(_) => (
                StatusCode::NOT_IMPLEMENTED,
                "NOT_IMPLEMENTED",
                self.to_string(),
                None,
            ),
            Self::Database(err) => {
                let (st, db_code) = classify_database_error(err);
                let id = uuid::Uuid::new_v4().to_string();
                tracing::error!(error_id = %id, status = %st, code = db_code, error = %err, "database error");
                let msg = match db_code {
                    "DUPLICATE_KEY" => {
                        "data duplikat terdeteksi; nilai unik sudah digunakan".to_owned()
                    }
                    "VALIDATION_FAILED" => {
                        "data tidak memenuhi batasan skema basis data".to_owned()
                    }
                    "CONFLICT" => {
                        "konflik transaksi basis data; silakan ulangi permintaan".to_owned()
                    }
                    _ => format!("kesalahan basis data internal (ref: {id})"),
                };
                (st, db_code, msg, Some(id))
            }
            Self::Internal(detail) => {
                let id = uuid::Uuid::new_v4().to_string();
                tracing::error!(error_id = %id, error = %detail, "internal server error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR",
                    format!("kesalahan internal server (ref: {id})"),
                    Some(id),
                )
            }
        };
        let body = if let Some(id) = error_id {
            Json(json!({
                "code": code,
                "error": public_msg,
                "error_id": id,
            }))
        } else {
            Json(json!({
                "code": code,
                "error": public_msg,
            }))
        };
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

    #[tokio::test]
    async fn internal_errors_do_not_leak_sensitive_details() {
        use axum::response::IntoResponse;
        let resp = super::ServerError::Internal(
            "SQLSTATE 42P01 relation sys_auth_account column totp_secret_enc".to_owned(),
        )
        .into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = axum::body::to_bytes(resp.into_body(), 4096).await.unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(!text.contains("relation"));
        assert!(!text.contains("SQLSTATE"));
        assert!(!text.contains("totp_secret_enc"));
        assert!(text.contains("error_id"));
    }
}
