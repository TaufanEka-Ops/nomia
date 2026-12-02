use axum::Router;

use crate::AppState;

/// Sub-Milestone 1A slot: `/api/v1/admin/*` Tier 0 Server Admin governance routes.
pub fn router() -> Router<AppState> {
    Router::new()
}
