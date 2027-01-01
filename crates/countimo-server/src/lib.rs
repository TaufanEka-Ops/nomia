//! Self-hosted Countimo Server (Axum + SQLx PostgreSQL 16).
//!
//! Modular Phase 1 extension slots:
//! - Worker 1A: `auth_routes`, `admin_routes`, `backup`, `network`
//! - Worker 1B: `boot`, `tree`, `fetch_from`
//! - Worker 1C: `ai_gate`, `domain_provider`

pub mod admin_routes;
pub mod agent_hub_routes;
pub mod ai_gate;
pub mod analytics_onboarding_routes;
pub mod assets_lifecycle_routes;
pub mod auth_routes;
pub mod authz;
pub mod automation_runner;
pub mod autoname;
pub mod backup;
pub mod blueprint_routes;
pub mod boot;
pub mod coretax_routes;
pub mod crud;
pub mod domain_provider;
pub mod error;
pub mod extended_accounting_lifecycle_routes;
pub mod fetch_from;
pub mod knowledge_base_routes;
pub mod ledger_lifecycle_routes;
pub mod lifecycle;
pub mod manufacturing_lifecycle_routes;
pub mod mappers_routes;
pub mod messaging_routes;
pub mod migration;
pub mod net_guard;
pub mod network;
pub mod operational_extra_routes;
pub mod operational_lifecycle_routes;
pub mod pos_routes;
pub mod print_routes;
pub mod production_tracking_routes;
pub mod quality_management_routes;
pub mod report_engine;
pub mod reports_routes;
pub mod repost_worker;
pub mod runtime_config;
pub mod security_mw;
pub mod setup_routes;
pub mod subcontracting_lifecycle_routes;
pub mod tree;
pub mod workflow_transition_routes;

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::{HeaderValue, Method, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use countimo_agent_core::DomainProvider;
use countimo_metadata::MetadataRegistry;
use countimo_rbac::{AuthService, PgAuthStore, SessionGate, SystemClock};
use flate2::Compression;
use flate2::write::GzEncoder;
use sqlx::PgPool;
use std::io::Write;
use tower_http::cors::{AllowOrigin, CorsLayer};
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
    pub license_read_only: Arc<std::sync::atomic::AtomicBool>,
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
            pool: pool.clone(),
            registry: Arc::clone(&registry),
            session_gate,
            domain_provider: domain_provider::server_domain_provider(registry, pool.clone()),
            auth_store,
            auth_service,
            backup_manager: Arc::new(backup::BackupManager::auto_detect()),
            network_wizard: Arc::new(network::NetworkProfileWizard::default()),
            ai_runtime: None,
            license_read_only: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    pub fn with_license_read_only(self, read_only: bool) -> Self {
        self.license_read_only
            .store(read_only, std::sync::atomic::Ordering::Relaxed);
        self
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

/// Builds the Axum router with `/api/v0/health` + metadata inspection and authenticated `/api/v1/*` routes.
pub fn build_app(pool: PgPool, registry: Arc<MetadataRegistry>) -> Router {
    let state = AppState::new(pool, registry);
    build_app_with_state(state)
}

/// Builds the Axum router from an explicit `AppState` (allowing custom `SessionGate` / `DomainProvider` adapters).
pub fn build_app_with_state(state: AppState) -> Router {
    let allow_dev_cors = cfg!(debug_assertions)
        || std::env::var("COUNTIMO_DEV_CORS")
            .ok()
            .is_some_and(|v| matches!(v.trim(), "1" | "true" | "TRUE"));
    let mut origins = vec![
        HeaderValue::from_static("tauri://localhost"),
        HeaderValue::from_static("http://tauri.localhost"),
        HeaderValue::from_static("https://tauri.localhost"),
    ];
    if allow_dev_cors {
        origins.push(HeaderValue::from_static("http://localhost:1420"));
        origins.push(HeaderValue::from_static("http://127.0.0.1:1420"));
    }
    let allowed_origins = AllowOrigin::list(origins);

    let cors = CorsLayer::new()
        .allow_origin(allowed_origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::IF_NONE_MATCH,
            header::HeaderName::from_static("x-countimo-security-pin"),
        ]);

    let rate_limiter = Arc::new(security_mw::AuthRateLimiter::from_env());
    let license_read_only = Arc::clone(&state.license_read_only);

    Router::new()
        .route("/api/v0/health", get(crud::health))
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
        .merge(analytics_onboarding_routes::router())
        .merge(boot::router())
        .merge(blueprint_routes::router())
        .merge(tree::router())
        .merge(fetch_from::router())
        .merge(ai_gate::router())
        .merge(agent_hub_routes::router())
        .merge(repost_worker::router())
        .merge(lifecycle::router())
        .merge(knowledge_base_routes::router())
        .merge(pos_routes::router())
        .merge(operational_extra_routes::router())
        .merge(mappers_routes::router())
        .merge(messaging_routes::router())
        .merge(print_routes::router())
        .merge(production_tracking_routes::router())
        .merge(quality_management_routes::router())
        .merge(reports_routes::router())
        .merge(coretax_routes::router())
        .merge(setup_routes::router())
        .merge(workflow_transition_routes::router())
        .merge(automation_runner::router())
        .layer(middleware::from_fn_with_state(
            license_read_only,
            security_mw::license_read_only_middleware,
        ))
        .layer(middleware::from_fn_with_state(
            rate_limiter,
            security_mw::auth_rate_limit_middleware,
        ))
        .layer(middleware::from_fn(
            security_mw::security_headers_middleware,
        ))
        .layer(middleware::from_fn(gzip_json_middleware))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Lightweight zero-dep gzip middleware for large JSON responses (e.g. `/api/v1/boot` ~650 KB → ~60 KB).
async fn gzip_json_middleware(req: Request, next: Next) -> Response {
    let accepts_gzip = req
        .headers()
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|s| s.contains("gzip"));

    let resp = next.run(req).await;
    if !accepts_gzip {
        return resp;
    }
    let already_encoded = resp.headers().contains_key(header::CONTENT_ENCODING);
    let is_json = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.contains("application/json"));
    if already_encoded || !is_json {
        return resp;
    }

    let (mut parts, body) = resp.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, 16 * 1024 * 1024).await else {
        return Response::from_parts(parts, Body::empty());
    };
    if bytes.len() < 1024 {
        return Response::from_parts(parts, Body::from(bytes));
    }

    let mut encoder = GzEncoder::new(Vec::with_capacity(bytes.len() / 5), Compression::fast());
    if encoder.write_all(&bytes).is_err() {
        return Response::from_parts(parts, Body::from(bytes));
    }
    let Ok(compressed) = encoder.finish() else {
        return Response::from_parts(parts, Body::from(bytes));
    };

    parts.headers.remove(header::CONTENT_LENGTH);
    parts
        .headers
        .insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
    parts
        .headers
        .append(header::VARY, HeaderValue::from_static("Accept-Encoding"));
    Response::from_parts(parts, Body::from(compressed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
    use sqlx::postgres::PgPoolOptions;
    use std::path::Path;
    use tower::ServiceExt;

    fn lazy_app() -> Router {
        let pool = PgPoolOptions::new()
            .connect_lazy("postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev")
            .expect("lazy pool");
        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir).expect("load specs"));
        build_app(pool, registry)
    }

    #[tokio::test]
    async fn router_removes_v0_docs_backdoor_and_requires_auth_for_v1_docs_and_tier0_for_tree_rebuild()
     {
        let app = lazy_app();

        // /api/v0/docs/* Tier 0 backdoor must NOT exist
        let resp_v0 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri("/api/v0/docs/sales_invoice")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_v0.status(), StatusCode::NOT_FOUND);

        // /api/v1/docs/* without auth must fail 401
        let resp_v1_unauth = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri("/api/v1/docs/sales_invoice")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_v1_unauth.status(), StatusCode::UNAUTHORIZED);

        // /api/v1/trees/account/rebuild must return 403 for Tier 1 & Tier 4
        for (tier, roles) in [
            (UserTier::Tier1AdminOps, vec!["System Manager".to_owned()]),
            (
                UserTier::Tier4Auditor,
                vec!["All".to_owned(), "Auditor".to_owned()],
            ),
        ] {
            let mut req = Request::builder()
                .method(Method::POST)
                .uri("/api/v1/trees/account/rebuild")
                .body(Body::empty())
                .unwrap();
            req.extensions_mut().insert(AuthPrincipal {
                auth_account_id: "acc-test".to_owned(),
                user_id: "u@umkm.id".to_owned(),
                username: "u".to_owned(),
                tier,
                device_id: "dev-1".to_owned(),
                session_id: "sess-1".to_owned(),
                roles,
                module_profile: None,
                allowed_companies: vec!["PT Demo".to_owned()],
                ai_policy: AiAccountPolicy::default(),
            });
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        }
    }

    #[tokio::test]
    async fn cors_allows_windows_and_unix_tauri_origins_and_blocks_foreign_websites() {
        let app = lazy_app();

        for origin in [
            "tauri://localhost",
            "http://tauri.localhost",
            "https://tauri.localhost",
            "http://localhost:1420",
        ] {
            let resp = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(Method::OPTIONS)
                        .uri("/api/v1/auth/login")
                        .header("Origin", origin)
                        .header("Access-Control-Request-Method", "POST")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let allow_origin = resp
                .headers()
                .get("access-control-allow-origin")
                .and_then(|v| v.to_str().ok());
            assert_eq!(
                allow_origin,
                Some(origin),
                "origin resmi Tauri {origin} wajib diizinkan CORS"
            );
        }

        let blocked = app
            .oneshot(
                Request::builder()
                    .method(Method::OPTIONS)
                    .uri("/api/v1/auth/login")
                    .header("Origin", "https://evil.example.com")
                    .header("Access-Control-Request-Method", "POST")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(
            blocked
                .headers()
                .get("access-control-allow-origin")
                .is_none(),
            "origin situs asing tidak boleh diizinkan CORS"
        );
    }
}
