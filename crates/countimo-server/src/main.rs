use std::path::PathBuf;
use std::sync::Arc;

use countimo_metadata::MetadataRegistry;
use countimo_rbac::{
    AuthService, AuthStore, BootstrapRequest, PgAuthStore, RequestContext, SystemClock,
};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let args: Vec<String> = std::env::args().collect();
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });

    if args.get(1).map(String::as_str) == Some("bootstrap") {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await?;
        countimo_server::run_migrations(&pool).await?;

        let store = Arc::new(PgAuthStore::new(pool));
        let auth = AuthService::new(store.clone(), Arc::new(SystemClock));
        let token_file = arg_value(&args, "--token-file").map(PathBuf::from);
        let setup_token = auth.issue_setup_token(token_file.as_deref()).await?;

        if has_flag(&args, "--issue-token") || arg_value(&args, "--username").is_none() {
            println!("COUNTIMO_SETUP_TOKEN={setup_token}");
            if let Some(ref p) = token_file {
                println!("Tersimpan ke berkas 0600: {}", p.display());
            }
            return Ok(());
        }

        let username = arg_value(&args, "--username").unwrap_or_else(|| "admin_server".to_owned());
        let password = arg_value(&args, "--password")
            .ok_or("argumen --password wajib diisi saat menjalankan CLI bootstrap")?;
        let device_name =
            arg_value(&args, "--device-name").unwrap_or_else(|| "PC Server Lokal".to_owned());
        let device_pubkey = arg_value(&args, "--device-pubkey")
            .ok_or("argumen --device-pubkey (Ed25519 base64) wajib diisi")?;
        let totp_secret = arg_value(&args, "--totp-secret");
        let totp_code = arg_value(&args, "--totp-code");

        let (secret_b32, code) = match (totp_secret, totp_code) {
            (Some(sec), Some(c)) => (sec, c),
            _ => {
                let enroll = auth.generate_totp_enrollment(&username)?;
                println!("COUNTIMO_TOTP_URL={}", enroll.otpauth_url);
                println!("COUNTIMO_TOTP_SECRET={}", enroll.secret_base32);
                return Err("sertakan --totp-secret dan --totp-code hasil aplikasi authenticator untuk menyelesaikan bootstrap".into());
            }
        };

        let resp = auth
            .bootstrap_tier0(
                BootstrapRequest {
                    setup_token,
                    username,
                    password,
                    totp_code: code,
                    totp_secret_b32: Some(secret_b32),
                    device_name,
                    device_public_key_ed25519_b64: device_pubkey,
                    device_id: None,
                },
                RequestContext::loopback(),
            )
            .await?;

        println!(
            "Bootstrap Admin Server (Tier 0) selesai. Device ID: {}",
            resp.device_id
        );
        println!("Simpan 8 Recovery Code berikut (tampil satu kali):");
        for rc in resp.recovery_codes {
            println!("  - {rc}");
        }
        return Ok(());
    }

    let specs_dir =
        PathBuf::from(std::env::var("COUNTIMO_SPECS_DIR").unwrap_or_else(|_| "specs".to_owned()));
    let bind_addr = std::env::var("COUNTIMO_BIND").unwrap_or_else(|_| "127.0.0.1:8443".to_owned());

    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir)?);
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    countimo_server::run_migrations(&pool).await?;

    let state = countimo_server::AppState::new(pool, registry.clone());
    if !state.auth_store.get_bootstrap_state().await?.is_locked
        && state.auth_store.count_tier0_accounts().await? == 0
    {
        let token_path = std::env::var("COUNTIMO_SETUP_TOKEN_FILE")
            .ok()
            .map(PathBuf::from);
        if let Ok(tok) = state
            .auth_service
            .issue_setup_token(token_path.as_deref())
            .await
        {
            tracing::warn!(
                setup_token = %tok,
                "Tier 0 Admin Server belum di-bootstrap. Gunakan One-Time Setup Token ini pada koneksi loopback."
            );
        }
    }

    tracing::info!(
        doctypes = registry.len(),
        bind = %bind_addr,
        "Countimo Server siap melayani"
    );

    let _scheduler = countimo_server::automation_runner::spawn_scheduler(
        state.pool.clone(),
        state.registry.clone(),
    );
    let app = countimo_server::build_app_with_state(state);
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}
