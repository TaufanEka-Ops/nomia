//! Self-hosted Countimo Server (Axum + SQLx PostgreSQL 16).
//!
//! Modular Phase 1 extension slots:
//! - Worker 1A: `auth_routes`, `admin_routes`, `backup`, `network`
//! - Worker 1B: `boot`, `tree`, `fetch_from`
//! - Worker 1C: `ai_gate`, `domain_provider`

pub mod admin_routes;
pub mod ai_gate;
pub mod auth_routes;
pub mod autoname;
pub mod backup;
pub mod boot;
pub mod crud;
pub mod domain_provider;
pub mod error;
pub mod fetch_from;
pub mod network;
pub mod tree;

use std::sync::Arc;

use axum::Router;
use axum::http::{HeaderValue, Method};
use axum::routing::get;
use countimo_agent_core::{DomainProvider, StubDomainProvider};
use countimo_metadata::MetadataRegistry;
use countimo_rbac::SessionGate;
use sqlx::PgPool;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub use error::ServerError;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub registry: Arc<MetadataRegistry>,
    pub session_gate: Arc<SessionGate>,
    pub domain_provider: Arc<dyn DomainProvider>,
}

impl AppState {
    pub fn new(pool: PgPool, registry: Arc<MetadataRegistry>) -> Self {
        Self {
            pool,
            registry,
            session_gate: Arc::new(SessionGate::new()),
            domain_provider: Arc::new(StubDomainProvider),
        }
    }
}

/// Runs generated PostgreSQL migrations from `../../migrations`.
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("../../migrations").run(pool).await
}

/// Builds the Axum router with `/api/v0/*` Spike routes and modular `/api/v1/*` Phase 1 extension slots.
pub fn build_app(pool: PgPool, registry: Arc<MetadataRegistry>) -> Router {
    let state = AppState::new(pool, registry);
    build_app_with_state(state)
}

/// Builds the Axum router from an explicit `AppState` (allowing custom `SessionGate` / `DomainProvider` adapters).
pub fn build_app_with_state(state: AppState) -> Router {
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
        .merge(auth_routes::router())
        .merge(admin_routes::router())
        .merge(boot::router())
        .merge(tree::router())
        .merge(fetch_from::router())
        .merge(ai_gate::router())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
