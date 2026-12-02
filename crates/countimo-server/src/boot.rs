use axum::Router;

use crate::AppState;

/// Sub-Milestone 1B slot: `/api/v1/boot`, `/api/v1/meta/doctypes/{slug}` (ETag + permlevel),
/// `/api/v1/docs/{slug}/link-search`, and `VirtualDocProvider`.
pub fn router() -> Router<AppState> {
    Router::new()
}
