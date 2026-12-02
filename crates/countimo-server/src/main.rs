use std::path::PathBuf;
use std::sync::Arc;

use countimo_metadata::MetadataRegistry;
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let specs_dir =
        PathBuf::from(std::env::var("COUNTIMO_SPECS_DIR").unwrap_or_else(|_| "specs".to_owned()));
    let bind_addr = std::env::var("COUNTIMO_BIND").unwrap_or_else(|_| "127.0.0.1:8443".to_owned());

    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir)?);
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    countimo_server::run_migrations(&pool).await?;
    tracing::info!(
        doctypes = registry.len(),
        bind = %bind_addr,
        "Countimo Server (Spike Mode Fase 0) siap melayani"
    );

    let app = countimo_server::build_app(pool, registry);
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}
