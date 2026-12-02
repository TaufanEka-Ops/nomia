use axum::Router;

use crate::AppState;

/// Sub-Milestone 1B slot: 14 Nested-Set Trees engine with `pg_advisory_xact_lock`,
/// cycle detection, and atomic `lft`/`rgt` maintenance.
pub fn router() -> Router<AppState> {
    Router::new()
}
