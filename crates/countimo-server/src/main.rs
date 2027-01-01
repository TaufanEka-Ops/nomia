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
    /// Mengenkripsi ulang secrets legacy plaintext (TOTP, SMTP, Webhook) ke format AEAD `v1:`.
    EncryptSecrets,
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
    let password = if let Some(pw) = args.password {
        tracing::warn!(
            "penggunaan --password pada argumen CLI tidak disarankan; gunakan env COUNTIMO_BOOTSTRAP_PASSWORD"
        );
        pw
    } else {
        std::env::var("COUNTIMO_BOOTSTRAP_PASSWORD")
            .ok()
            .filter(|v| !v.is_empty())
            .ok_or("set env COUNTIMO_BOOTSTRAP_PASSWORD (disarankan) atau argumen --password saat menjalankan CLI bootstrap")?
    };
    let device_name = args
        .device_name
        .unwrap_or_else(|| "PC Server Lokal".to_owned());
    let device_pubkey = args
        .device_pubkey
        .ok_or("argumen --device-pubkey (Ed25519 base64) wajib diisi")?;

    let totp_secret_opt = args.totp_secret.or_else(|| {
        std::env::var("COUNTIMO_BOOTSTRAP_TOTP_SECRET")
            .ok()
            .filter(|v| !v.is_empty())
    });
    let (secret_b32, code) = match (totp_secret_opt, args.totp_code) {
        (Some(secret), Some(code)) => (secret, code),
        _ => {
            let enroll = auth.generate_totp_enrollment(&username)?;
            println!("COUNTIMO_TOTP_URL={}", enroll.otpauth_url);
            println!("COUNTIMO_TOTP_SECRET={}", enroll.secret_base32);
            return Err(
                "set COUNTIMO_BOOTSTRAP_TOTP_SECRET dan --totp-code hasil aplikasi authenticator untuk menyelesaikan bootstrap"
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
        let specs_pk = std::env::var("COUNTIMO_SPECS_PUBLIC_KEY_HEX").ok();
        match MetadataRegistry::load_auto(&config.specs_dir, specs_pk.as_deref()) {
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

async fn run_encrypt_secrets(config: &RuntimeConfig) -> Result<(), Box<dyn std::error::Error>> {
    use countimo_rbac::{PURPOSE_DOC_PASSWORD, PURPOSE_TOTP, PURPOSE_WEBHOOK_SECRET, SecretCipher};
    use sqlx::Row;

    let cipher = SecretCipher::from_env_checked()?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&config.database_url)
        .await?;

    let mut migrated_totp = 0usize;
    let totp_rows = sqlx::query(
        "SELECT \"auth_account_id\"::text AS \"id\", \"totp_secret_enc\" FROM \"sys_auth_account\" WHERE \"totp_secret_enc\" IS NOT NULL",
    )
    .fetch_all(&pool)
    .await?;
    for row in totp_rows {
        let id: String = row.try_get("id")?;
        let raw: String = row.try_get("totp_secret_enc")?;
        if !SecretCipher::is_encrypted(&raw) && !raw.trim().is_empty() {
            let enc = cipher.encrypt_str(PURPOSE_TOTP, raw.trim())?;
            sqlx::query(
                "UPDATE \"sys_auth_account\" SET \"totp_secret_enc\" = $1 WHERE \"auth_account_id\" = $2::uuid",
            )
            .bind(enc)
            .bind(id)
            .execute(&pool)
            .await?;
            migrated_totp += 1;
        }
    }

    let mut migrated_email = 0usize;
    let mut rls_tx = pool.begin().await?;
    sqlx::query("SELECT set_config('countimo.bypass_rls', 'on', true)")
        .execute(&mut *rls_tx)
        .await?;
    if let Ok(email_rows) = sqlx::query(
        "SELECT \"name\", \"password\" FROM \"doc_email_account\" WHERE \"password\" IS NOT NULL",
    )
    .fetch_all(&mut *rls_tx)
    .await
    {
        for row in email_rows {
            let name: String = row.try_get("name")?;
            let raw: Vec<u8> = row.try_get("password")?;
            if !raw.is_empty() && !std::str::from_utf8(&raw).is_ok_and(SecretCipher::is_encrypted) {
                let enc = cipher.encrypt(PURPOSE_DOC_PASSWORD, &raw)?;
                sqlx::query(
                    "UPDATE \"doc_email_account\" SET \"password\" = $1 WHERE \"name\" = $2",
                )
                .bind(enc.into_bytes())
                .bind(name)
                .execute(&mut *rls_tx)
                .await?;
                migrated_email += 1;
            }
        }
    }

    let mut migrated_webhook = 0usize;
    if let Ok(wh_rows) = sqlx::query(
        "SELECT \"name\", \"webhook_secret\" FROM \"doc_webhook\" WHERE \"webhook_secret\" IS NOT NULL",
    )
    .fetch_all(&mut *rls_tx)
    .await
    {
        for row in wh_rows {
            let name: String = row.try_get("name")?;
            let raw: Vec<u8> = row.try_get("webhook_secret")?;
            if !raw.is_empty()
                && !std::str::from_utf8(&raw).is_ok_and(SecretCipher::is_encrypted)
            {
                let enc = cipher.encrypt(PURPOSE_WEBHOOK_SECRET, &raw)?;
                sqlx::query("UPDATE \"doc_webhook\" SET \"webhook_secret\" = $1 WHERE \"name\" = $2")
                    .bind(enc.into_bytes())
                    .bind(name)
                    .execute(&mut *rls_tx)
                    .await?;
                migrated_webhook += 1;
            }
        }
    }
    rls_tx.commit().await?;

    println!(
        "Enkripsi secrets selesai: TOTP={migrated_totp}, Email={migrated_email}, Webhook={migrated_webhook}"
    );
    Ok(())
}

async fn run_serve(config: &RuntimeConfig) -> Result<(), Box<dyn std::error::Error>> {
    // Fail-fast key validation before binding or encrypting any persistent DB secrets.
    let _cipher = countimo_rbac::SecretCipher::from_env_checked()?;
    #[cfg(not(debug_assertions))]
    {
        let signing_raw = std::env::var("COUNTIMO_SERVER_SIGNING_KEY_HEX").unwrap_or_default();
        let signing_bytes = hex::decode(signing_raw.trim()).ok();
        if signing_bytes.as_ref().is_none_or(|b| b.len() != 32) {
            return Err(
                "COUNTIMO_SERVER_SIGNING_KEY_HEX wajib diisi (64 karakter hex / 32 byte) pada build produksi"
                    .into(),
            );
        }
    }
    let specs_pk = std::env::var("COUNTIMO_SPECS_PUBLIC_KEY_HEX").ok();
    let registry = Arc::new(MetadataRegistry::load_auto(
        &config.specs_dir,
        specs_pk.as_deref(),
    )?);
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
    if let Err(err) = state.auth_service.hydrate_session_gate().await {
        tracing::warn!(error = %err, "gagal menghidrasi SessionGate dari database saat startup");
    }
    if !state.auth_store.get_bootstrap_state().await?.is_locked
        && state.auth_store.count_tier0_accounts().await? == 0
        && let Ok(_token) = state
            .auth_service
            .issue_setup_token(config.setup_token_file.as_deref())
            .await
    {
        if let Some(ref path) = config.setup_token_file {
            tracing::warn!(
                token_file = %path.display(),
                "Tier 0 Admin Server belum di-bootstrap. One-Time Setup Token telah ditulis ke berkas mode 0600 (tidak dicetak ke log)."
            );
        } else {
            tracing::warn!(
                "Tier 0 Admin Server belum di-bootstrap. Jalankan `countimo-server bootstrap --issue-token` atau set COUNTIMO_SETUP_TOKEN_FILE untuk mendapatkan One-Time Setup Token."
            );
        }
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
    config.validate_tls_binding()?;
    let mut license_expired = false;
    let require_license = std::env::var("COUNTIMO_REQUIRE_LICENSE")
        .ok()
        .is_some_and(|v| matches!(v.trim(), "1" | "true" | "TRUE"));
    let lic_path_opt = std::env::var("COUNTIMO_LICENSE_PATH")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    if require_license && lic_path_opt.is_none() {
        return Err(
            "COUNTIMO_REQUIRE_LICENSE=true tetapi COUNTIMO_LICENSE_PATH belum dikonfigurasi".into(),
        );
    }
    if let Some(lic_path) = lic_path_opt {
        let env_pk = std::env::var("COUNTIMO_LICENSE_PUBLIC_KEY_HEX").ok();
        let pubkey_hex = countimo_rbac::resolve_license_verifying_key_hex(env_pk.as_deref())
            .ok_or(
                "kunci publik lisensi Ed25519 tidak tersedia (embed NOMIA_EMBEDDED_LICENSE_PUBKEY_HEX atau set COUNTIMO_LICENSE_PUBLIC_KEY_HEX)",
            )?;
        let raw = std::fs::read_to_string(&lic_path)?;
        let verified = countimo_rbac::verify_license_json(&raw, &pubkey_hex, chrono::Utc::now())?;
        match verified.status {
            countimo_rbac::LicenseStatus::Valid => {
                tracing::info!(
                    org = %verified.payload.org_name,
                    max_devices = verified.payload.max_active_devices,
                    expires_at = %verified.payload.expires_at,
                    "lisensi Nomia terverifikasi"
                );
            }
            countimo_rbac::LicenseStatus::GracePeriod { days_remaining } => {
                tracing::warn!(
                    org = %verified.payload.org_name,
                    days_remaining,
                    "lisensi Nomia dalam masa tenggang — harap segera perpanjang"
                );
            }
            countimo_rbac::LicenseStatus::Expired => {
                license_expired = true;
                tracing::error!(
                    org = %verified.payload.org_name,
                    "lisensi Nomia telah kedaluwarsa melewati masa tenggang; mode BACA-SAJA diaktifkan"
                );
            }
        }
    }
    if license_expired {
        state
            .license_read_only
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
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
        Command::EncryptSecrets => run_encrypt_secrets(&config).await,
        Command::Version => {
            println!("countimo-server {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}
