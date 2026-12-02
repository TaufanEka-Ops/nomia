use axum::Router;

use crate::AppState;

/// Sub-Milestone 1B slot: Server-authoritative `fetch_from` resolver and `POST /api/v1/meta/resolve-fetch`.
pub fn router() -> Router<AppState> {
    Router::new()
}
