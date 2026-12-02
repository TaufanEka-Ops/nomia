use axum::Router;

use crate::AppState;

/// Sub-Milestone 1C slot: `/api/v1/ai/tools/read`, `/prepare`, `/execute`, `/sessions`, and Kill-Switch.
pub fn router() -> Router<AppState> {
    Router::new()
}
