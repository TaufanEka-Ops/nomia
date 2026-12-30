use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration as StdDuration;

use clap::{Parser, Subcommand};
use countimo_metadata::MetadataRegistry;
use countimo_rbac::{
    AuthService, AuthStore, BootstrapRequest, PgAuthStore, RequestContext, SystemClock,
};
use countimo_server::backup::BackupManager;
use countimo_server::migration::{
    MigrationOutcome, pending_migrations, run_migrations_with_prebackup,
};
use countimo_server::runtime_config::{RuntimeConfig, ensure_writable_directory};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "countimo-server",
    version,
    about = "Server self-hosted Nomia — ERP Software for Your Business"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Menjalankan server HTTP (default jika tanpa subcommand).
    Serve,
    /// Membuat one-time setup token atau menyelesaikan bootstrap Tier 0.
    Bootstrap {
        #[arg(long)]
        token_file: Option<PathBuf>,
        #[arg(long)]
        issue_token: bool,
        #[arg(long)]
        username: Option<String>,
        #[arg(long)]
        password: Option<String>,
        #[arg(long)]
        device_name: Option<String>,
        #[arg(long)]
        device_pubkey: Option<String>,
        #[arg(long)]
        totp_secret: Option<String>,
        #[arg(long)]
        totp_code: Option<String>,
    },
    /// Memeriksa konfigurasi, spesifikasi, backup, dan konektivitas PostgreSQL.
    Doctor,
    /// Menjalankan migrasi database dengan backup otomatis bila ada migrasi tertunda.
    Migrate,
    /// Membuat backup PostgreSQL bertanda tangan SHA-256.
    Backup {
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Memulihkan backup setelah memverifikasi SHA-256 (wajib --yes).
    Restore {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        sha256: String,
        #[arg(long)]
        yes: bool,
    },
    /// Menampilkan versi server.
    Version,
}

fn init_tracing() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .try_init();
}

fn print_database_summary(config: &RuntimeConfig) {
    println!("Database: {}", config.database_summary());
}

async fn run_configured_migrations(
    config: &RuntimeConfig,
    pool: &sqlx::PgPool,
    backup_manager: &Arc<BackupManager>,
) -> Result<MigrationOutcome, Box<dyn std::error::Error>> {
    if config.backup_before_migration {
        Ok(run_migrations_with_prebackup(
            pool,
            &config.database_url,
            &config.backup_dir,
            Arc::clone(backup_manager),
        )
        .await?)
    } else {
        eprintln!("Peringatan: backup pra-migrasi dimatikan melalui konfigurasi.");
        countimo_server::run_migrations(pool).await?;
        Ok(MigrationOutcome {
            pending_before: 0,
            applied: 0,
            backup: None,
        })
    }
}

async fn run_bootstrap(
    config: &RuntimeConfig,
    args: BootstrapArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;
    let backup_manager = Arc::new(BackupManager::auto_detect());
    let outcome = run_configured_migrations(config, &pool, &backup_manager).await?;
    if let Some(artifact) = outcome.backup {
        println!(
            "Backup pra-migrasi: {} (sha256 {})",
            artifact.file_path, artifact.sha256_hex
        );
    }

    let store = Arc::new(PgAuthStore::new(pool));
    let auth = AuthService::new(store.clone(), Arc::new(SystemClock));
    let token_file = args.token_file.or(config.setup_token_file.clone());
    let setup_token = auth.issue_setup_token(token_file.as_deref()).await?;

    if args.issue_token || args.username.is_none() {
        println!("COUNTIMO_SETUP_TOKEN={setup_token}");
        if let Some(ref path) = token_file {
            println!("Tersimpan ke berkas 0600: {}", path.display());
        }
        return Ok(());
    }

    let username = args.username.unwrap_or_else(|| "admin_server".to_owned());
    let password = args
        .password
        .ok_or("argumen --password wajib diisi saat menjalankan CLI bootstrap")?;
    let device_name = args
        .device_name
        .unwrap_or_else(|| "PC Server Lokal".to_owned());
    let device_pubkey = args
        .device_pubkey
        .ok_or("argumen --device-pubkey (Ed25519 base64) wajib diisi")?;

    let (secret_b32, code) = match (args.totp_secret, args.totp_code) {
        (Some(secret), Some(code)) => (secret, code),
        _ => {
            let enroll = auth.generate_totp_enrollment(&username)?;
            println!("COUNTIMO_TOTP_URL={}", enroll.otpauth_url);
            println!("COUNTIMO_TOTP_SECRET={}", enroll.secret_base32);
            return Err(
                "sertakan --totp-secret dan --totp-code hasil aplikasi authenticator untuk menyelesaikan bootstrap"
                    .into(),
            );
        }
    };

    let response = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token,
                username,
                password,
                security_pin: None,
                totp_code: Some(code),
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
        response.device_id
    );
    println!("Simpan 8 Recovery Code berikut (tampil satu kali):");
    for recovery_code in response.recovery_codes {
        println!("  - {recovery_code}");
    }
    Ok(())
}

struct BootstrapArgs {
    token_file: Option<PathBuf>,
    issue_token: bool,
    username: Option<String>,
    password: Option<String>,
    device_name: Option<String>,
    device_pubkey: Option<String>,
    totp_secret: Option<String>,
    totp_code: Option<String>,
}

async fn run_doctor(config: &RuntimeConfig) -> Result<(), Box<dyn std::error::Error>> {
    println!("Nomia Server {}", env!("CARGO_PKG_VERSION"));
    println!("Konfigurasi: {}", config.config_file_display());
    let mut healthy = true;

    let specs_ok = config.specs_dir.is_dir();
    let mut doctype_count = 0usize;
    if specs_ok {
        match MetadataRegistry::load_from_dir(&config.specs_dir) {
            Ok(registry) => doctype_count = registry.len(),
            Err(err) => {
                healthy = false;
                println!(
                    "[GAGAL] Spesifikasi '{}': {err}",
                    config.specs_dir.display()
                );
            }
        }
    } else {
        healthy = false;
        println!(
            "[GAGAL] Direktori spesifikasi '{}' tidak ditemukan",
            config.specs_dir.display()
        );
    }
    if healthy {
        println!(
            "[OK] Spesifikasi: {} DocType dari {}",
            doctype_count,
            config.specs_dir.display()
        );
    }

    match ensure_writable_directory(&config.backup_dir) {
        Ok(()) => println!("[OK] Direktori backup: {}", config.backup_dir.display()),
        Err(err) => {
            healthy = false;
            println!(
                "[GAGAL] Direktori backup '{}': {err}",
                config.backup_dir.display()
            );
        }
    }

    print_database_summary(config);
    let backup_manager = BackupManager::auto_detect();
    println!("[INFO] Backend backup: {}", backup_manager.backend_name());

    match PgPoolOptions::new()
        .max_connections(1)
        .connect(&config.database_url)
        .await
    {
        Ok(pool) => match pending_migrations(&pool).await {
            Ok(pending) => {
                println!(
                    "[OK] PostgreSQL terhubung; {} migrasi tertunda",
                    pending.len()
                );
                if !pending.is_empty() {
                    println!("       Jalankan `countimo-server migrate` untuk backup + migrasi.");
                }
            }
            Err(err) => {
                healthy = false;
                println!("[GAGAL] Memeriksa migrasi: {err}");
            }
        },
        Err(err) => {
            healthy = false;
            println!("[GAGAL] Koneksi PostgreSQL: {err}");
        }
    }

    if healthy {
        Ok(())
    } else {
        Err("pemeriksaan 'doctor' menemukan masalah (lihat baris GAGAL)".into())
    }
}

async fn run_migrate(config: &RuntimeConfig) -> Result<(), Box<dyn std::error::Error>> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;
    let backup_manager = Arc::new(BackupManager::auto_detect());
    let outcome = run_configured_migrations(config, &pool, &backup_manager).await?;
    println!(
        "Migrasi selesai: {} tertunda, {} diterapkan",
        outcome.pending_before, outcome.applied
    );
    if let Some(artifact) = outcome.backup {
        println!(
            "Backup pra-migrasi: {} (sha256 {})",
            artifact.file_path, artifact.sha256_hex
        );
    }
    Ok(())
}

async fn run_backup(
    config: &RuntimeConfig,
    out: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = out.unwrap_or_else(|| config.backup_dir.clone());
    let backup_manager = BackupManager::auto_detect();
    let artifact = backup_manager
        .create_backup(&config.database_url, &out_dir)
        .await?;
    println!("{}", serde_json::to_string_pretty(&artifact)?);
    Ok(())
}

async fn run_restore(
    config: &RuntimeConfig,
    file: PathBuf,
    sha256: String,
    yes: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if !yes {
        return Err("restore menimpa database; tambahkan flag --yes untuk melanjutkan".into());
    }
    let backup_manager = BackupManager::auto_detect();
    backup_manager
        .restore_backup(&config.database_url, &file, &sha256)
        .await?;
    println!("Restore selesai: {} (checksum cocok)", file.display());
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("sinyal berhenti diterima; menutup server dengan rapi");
}

async fn run_serve(config: &RuntimeConfig) -> Result<(), Box<dyn std::error::Error>> {
    let registry = Arc::new(MetadataRegistry::load_from_dir(&config.specs_dir)?);
    let pool = PgPoolOptions::new()
        .min_connections(2)
        .max_connections(20)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .idle_timeout(std::time::Duration::from_secs(120))
        .connect(&config.database_url)
        .await?;
    let backup_manager = Arc::new(BackupManager::auto_detect());
    let outcome = run_configured_migrations(config, &pool, &backup_manager).await?;
    if outcome.applied > 0 {
        tracing::info!(
            applied = outcome.applied,
            backup = outcome
                .backup
                .as_ref()
                .map(|artifact| artifact.file_path.as_str()),
            "migrasi diterapkan setelah backup otomatis"
        );
    }

    let state = countimo_server::AppState::new(pool.clone(), registry.clone())
        .with_backup_manager(Arc::clone(&backup_manager));
    if let Ok(ks) = state.auth_store.get_kill_switch().await {
        state.session_gate.set_kill_switch(ks);
    }
    if !state.auth_store.get_bootstrap_state().await?.is_locked
        && state.auth_store.count_tier0_accounts().await? == 0
        && let Ok(token) = state
            .auth_service
            .issue_setup_token(config.setup_token_file.as_deref())
            .await
    {
        tracing::warn!(
            setup_token = %token,
            "Tier 0 Admin Server belum di-bootstrap. Gunakan One-Time Setup Token ini pada koneksi loopback."
        );
    }

    tracing::info!(
        doctypes = registry.len(),
        bind = %config.bind_addr,
        config = %config.config_file_display(),
        "Nomia Server siap melayani"
    );
    let scheduler = countimo_server::automation_runner::spawn_scheduler_with_interval(
        state.pool.clone(),
        state.registry.clone(),
        StdDuration::from_secs(config.scheduler_interval_secs),
    );
    let repost_interval_secs = if config.scheduler_interval_secs == 0 {
        0
    } else {
        config.scheduler_interval_secs.min(15)
    };
    let repost_worker =
        countimo_server::repost_worker::RepostItemValuationWorker::new(state.pool.clone())
            .spawn_with_interval(StdDuration::from_secs(repost_interval_secs));
    let app = countimo_server::build_app_with_state(state);
    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    scheduler.abort();
    repost_worker.abort();
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();
    let cli = Cli::parse();
    let config = RuntimeConfig::load()?;
    match cli.command.unwrap_or(Command::Serve) {
        Command::Serve => run_serve(&config).await,
        Command::Bootstrap {
            token_file,
            issue_token,
            username,
            password,
            device_name,
            device_pubkey,
            totp_secret,
            totp_code,
        } => {
            run_bootstrap(
                &config,
                BootstrapArgs {
                    token_file,
                    issue_token,
                    username,
                    password,
                    device_name,
                    device_pubkey,
                    totp_secret,
                    totp_code,
                },
            )
            .await
        }
        Command::Doctor => run_doctor(&config).await,
        Command::Migrate => run_migrate(&config).await,
        Command::Backup { out } => run_backup(&config, out).await,
        Command::Restore { file, sha256, yes } => run_restore(&config, file, sha256, yes).await,
        Command::Version => {
            println!("countimo-server {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}
