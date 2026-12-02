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
use countimo_agent_core::DomainProvider;
use countimo_metadata::MetadataRegistry;
use countimo_rbac::{AuthService, PgAuthStore, SessionGate, SystemClock};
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
    pub auth_store: Arc<PgAuthStore>,
    pub auth_service: Arc<AuthService<PgAuthStore, SystemClock>>,
    pub backup_manager: Arc<backup::BackupManager>,
    pub network_wizard: Arc<network::NetworkProfileWizard>,
    pub ai_runtime: Option<Arc<ai_gate::AiGateRuntime>>,
}

impl AppState {
    pub fn new(pool: PgPool, registry: Arc<MetadataRegistry>) -> Self {
        let session_gate = Arc::new(SessionGate::new());
        let auth_store = Arc::new(PgAuthStore::new(pool.clone()));
        let key_hex = std::env::var("COUNTIMO_SERVER_SIGNING_KEY_HEX").ok();
        let auth_service = Arc::new(AuthService::with_key_hex_and_gate(
            Arc::clone(&auth_store),
            Arc::new(SystemClock),
            Arc::clone(&session_gate),
            key_hex.as_deref(),
        ));
        Self {
            pool,
            registry: Arc::clone(&registry),
            session_gate,
            domain_provider: domain_provider::server_domain_provider(registry),
            auth_store,
            auth_service,
            backup_manager: Arc::new(backup::BackupManager::auto_detect()),
            network_wizard: Arc::new(network::NetworkProfileWizard::default()),
            ai_runtime: None,
        }
    }

    pub fn with_backup_manager(mut self, backup_manager: Arc<backup::BackupManager>) -> Self {
        self.backup_manager = backup_manager;
        self
    }

    pub fn with_ai_runtime(mut self, ai_runtime: Arc<ai_gate::AiGateRuntime>) -> Self {
        self.ai_runtime = Some(ai_runtime);
        self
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
        .route(
            "/api/v1/docs/{slug}",
            get(crud::v1_list_docs).post(crud::v1_create_doc),
        )
        .route(
            "/api/v1/docs/{slug}/{name}",
            get(crud::v1_get_doc)
                .put(crud::v1_update_doc)
                .delete(crud::v1_delete_doc),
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
