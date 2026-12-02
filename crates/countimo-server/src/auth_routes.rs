use axum::Router;

use crate::AppState;

/// Sub-Milestone 1A slot: `/api/v1/auth/*` routes (bootstrap, login, refresh, logout, TOTP, devices).
pub fn router() -> Router<AppState> {
    Router::new()
}
