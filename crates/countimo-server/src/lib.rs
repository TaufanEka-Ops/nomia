//! Self-hosted Countimo Server (Fase 0 Spike Mode: Axum + SQLx PostgreSQL 16).

pub mod autoname;
pub mod crud;
pub mod error;

use std::sync::Arc;

use axum::Router;
use axum::http::{HeaderValue, Method};
use axum::routing::get;
use countimo_metadata::MetadataRegistry;
use sqlx::PgPool;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub use error::ServerError;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub registry: Arc<MetadataRegistry>,
}

/// Runs generated PostgreSQL migrations from `../../migrations`.
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("../../migrations").run(pool).await
}

/// Builds the Axum router with metadata endpoints and dynamic CRUD routes for all registered DocTypes.
pub fn build_app(pool: PgPool, registry: Arc<MetadataRegistry>) -> Router {
    let state = AppState { pool, registry };

    let allowed_origins = AllowOrigin::list([
        HeaderValue::from_static("http://localhost:1420"),
        HeaderValue::from_static("http://127.0.0.1:1420"),
        HeaderValue::from_static("tauri://localhost"),
    ]);

    let cors = CorsLayer::new()
        .allow_origin(allowed_origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any);

    Router::new()
        .route("/api/v0/health", get(crud::health))
        .route("/api/v0/meta/doctypes", get(crud::list_meta_doctypes))
        .route("/api/v0/meta/doctypes/{slug}", get(crud::get_meta_doctype))
        .route(
            "/api/v0/docs/{slug}",
            get(crud::list_docs).post(crud::create_doc),
        )
        .route(
            "/api/v0/docs/{slug}/{name}",
            get(crud::get_doc)
                .put(crud::update_doc)
                .delete(crud::delete_doc),
        )
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
