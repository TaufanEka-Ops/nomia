use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use chrono::Utc;
use countimo_rbac::auth_service::{constant_time_eq_str, sha256_hex};
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use uuid::Uuid;

use crate::error::ServerError;

pub type BackupFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, ServerError>> + Send + 'a>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupArtifact {
    pub backup_id: String,
    pub file_path: String,
    pub sha256_hex: String,
    pub size_bytes: u64,
    pub backend_kind: String,
    pub created_at: String,
}

/// Persistence/CLI seam for PostgreSQL dump & restore (`HostPgCliBackend`, `ContainerPgCliBackend`).
pub trait BackupBackend: Send + Sync {
    fn backend_name(&self) -> &'static str;

    fn dump_database<'a>(
        &'a self,
        database_url: &'a str,
        out_path: &'a Path,
    ) -> BackupFuture<'a, ()>;

    fn restore_database<'a>(
        &'a self,
        database_url: &'a str,
        dump_path: &'a Path,
    ) -> BackupFuture<'a, ()>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedPgUrl {
    pub user: Option<String>,
    pub password: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub db_name: Option<String>,
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            )
        {
            out.push(((hi << 4) | lo) as u8);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parses a `postgres://` or `postgresql://` connection URL without external URL dependencies.
pub fn parse_postgres_url(database_url: &str) -> Result<ParsedPgUrl, ServerError> {
    let trimmed = database_url.trim();
    let rest = trimmed
        .strip_prefix("postgres://")
        .or_else(|| trimmed.strip_prefix("postgresql://"))
        .ok_or_else(|| {
            ServerError::Validation(
                "URL basis data harus menggunakan skema postgres:// atau postgresql://".to_owned(),
            )
        })?;

    let without_query = rest.split('?').next().unwrap_or(rest);
    let (authority, raw_db) = match without_query.split_once('/') {
        Some((auth, path)) => (auth, path),
        None => (without_query, ""),
    };

    let db_name = {
        let decoded = percent_decode(raw_db.trim_matches('/'));
        if decoded.is_empty() {
            None
        } else {
            Some(decoded)
        }
    };

    let (userinfo, hostport) = match authority.rsplit_once('@') {
        Some((ui, hp)) => (Some(ui), hp),
        None => (None, authority),
    };

    let (user, password) = match userinfo {
        Some(ui) => match ui.split_once(':') {
            Some((u, p)) => (
                Some(percent_decode(u)).filter(|s| !s.is_empty()),
                Some(percent_decode(p)).filter(|s| !s.is_empty()),
            ),
            None => (Some(percent_decode(ui)).filter(|s| !s.is_empty()), None),
        },
        None => (None, None),
    };

    let (host, port) = if hostport.starts_with('[') {
        if let Some(end_bracket) = hostport.find(']') {
            let h = &hostport[1..end_bracket];
            let after = &hostport[end_bracket + 1..];
            let p = after.strip_prefix(':').and_then(|s| s.parse::<u16>().ok());
            (Some(h.to_owned()).filter(|s| !s.is_empty()), p)
        } else {
            return Err(ServerError::Validation(
                "format host IPv6 pada DATABASE_URL tidak valid".to_owned(),
            ));
        }
    } else if let Some((h, p_str)) = hostport.rsplit_once(':')
        && !p_str.is_empty()
    {
        let p = p_str.parse::<u16>().map_err(|_| {
            ServerError::Validation(format!("port PostgreSQL tidak valid pada URL: {p_str}"))
        })?;
        (Some(h.to_owned()).filter(|s| !s.is_empty()), Some(p))
    } else {
        (Some(hostport.to_owned()).filter(|s| !s.is_empty()), None)
    };

    Ok(ParsedPgUrl {
        user,
        password,
        host,
        port,
        db_name,
    })
}

/// Adapter 1: Native host `pg_dump` / `pg_restore` CLI binaries.
#[derive(Debug, Clone)]
pub struct HostPgCliBackend {
    pub pg_dump_bin: String,
    pub pg_restore_bin: String,
}

impl HostPgCliBackend {
    pub fn build_dump_args(
        &self,
        database_url: &str,
        out_path: &Path,
    ) -> Result<Vec<String>, ServerError> {
        let _ = parse_postgres_url(database_url)?;
        Ok(vec![
            "--format=custom".to_owned(),
            "--no-owner".to_owned(),
            "--no-privileges".to_owned(),
            "--file".to_owned(),
            out_path.display().to_string(),
            database_url.to_owned(),
        ])
    }

    pub fn build_restore_args(
        &self,
        database_url: &str,
        dump_path: &Path,
    ) -> Result<Vec<String>, ServerError> {
        let _ = parse_postgres_url(database_url)?;
        Ok(vec![
            "--clean".to_owned(),
            "--if-exists".to_owned(),
            "--no-owner".to_owned(),
            "--no-privileges".to_owned(),
            "--dbname".to_owned(),
            database_url.to_owned(),
            dump_path.display().to_string(),
        ])
    }
}

impl Default for HostPgCliBackend {
    fn default() -> Self {
        let default_dump = if cfg!(windows) {
            "pg_dump.exe"
        } else {
            "pg_dump"
        };
        let default_restore = if cfg!(windows) {
            "pg_restore.exe"
        } else {
            "pg_restore"
        };
        Self {
            pg_dump_bin: std::env::var("COUNTIMO_PG_DUMP_BIN")
                .unwrap_or_else(|_| default_dump.to_owned()),
            pg_restore_bin: std::env::var("COUNTIMO_PG_RESTORE_BIN")
                .unwrap_or_else(|_| default_restore.to_owned()),
        }
    }
}

impl BackupBackend for HostPgCliBackend {
    fn backend_name(&self) -> &'static str {
        "host_pg_cli"
    }

    fn dump_database<'a>(
        &'a self,
        database_url: &'a str,
        out_path: &'a Path,
    ) -> BackupFuture<'a, ()> {
        Box::pin(async move {
            let parsed = parse_postgres_url(database_url)?;
            let mut cmd = Command::new(&self.pg_dump_bin);
            cmd.args(["--format=custom", "--no-owner", "--no-privileges", "--file"])
                .arg(out_path);
            if let Some(h) = parsed.host.as_deref() {
                cmd.args(["-h", h]);
            }
            if let Some(p) = parsed.port {
                cmd.args(["-p", &p.to_string()]);
            }
            if let Some(u) = parsed.user.as_deref() {
                cmd.args(["-U", u]);
            }
            if let Some(d) = parsed.db_name.as_deref() {
                cmd.args(["-d", d]);
            }
            if let Some(pw) = parsed.password.as_deref() {
                cmd.env("PGPASSWORD", pw);
            }
            let output = cmd
                .output()
                .await
                .map_err(|e| ServerError::Internal(format!("gagal menjalankan pg_dump: {e}")))?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(ServerError::Internal(format!(
                    "pg_dump gagal (exit {:?}): {stderr}",
                    output.status.code()
                )));
            }
            Ok(())
        })
    }

    fn restore_database<'a>(
        &'a self,
        database_url: &'a str,
        dump_path: &'a Path,
    ) -> BackupFuture<'a, ()> {
        Box::pin(async move {
            let parsed = parse_postgres_url(database_url)?;
            let mut cmd = Command::new(&self.pg_restore_bin);
            cmd.args(["--clean", "--if-exists", "--no-owner", "--no-privileges"]);
            if let Some(h) = parsed.host.as_deref() {
                cmd.args(["-h", h]);
            }
            if let Some(p) = parsed.port {
                cmd.args(["-p", &p.to_string()]);
            }
            if let Some(u) = parsed.user.as_deref() {
                cmd.args(["-U", u]);
            }
            if let Some(d) = parsed.db_name.as_deref() {
                cmd.args(["-d", d]);
            }
            cmd.arg(dump_path);
            if let Some(pw) = parsed.password.as_deref() {
                cmd.env("PGPASSWORD", pw);
            }
            let output = cmd
                .output()
                .await
                .map_err(|e| ServerError::Internal(format!("gagal menjalankan pg_restore: {e}")))?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                if restore_stderr_is_pg17_on_pg16_compat(&stderr) {
                    return Ok(());
                }
                return Err(ServerError::Internal(format!(
                    "pg_restore gagal (exit {:?}): {stderr}",
                    output.status.code()
                )));
            }
            Ok(())
        })
    }
}

/// `pg_dump` 17 emits `SET transaction_timeout = 0;` even for a PostgreSQL 16 server,
/// which PG16 rejects while restoring the remaining TOC successfully. Treat that
/// single compatibility warning as a successful restore.
fn restore_stderr_is_pg17_on_pg16_compat(stderr: &str) -> bool {
    let mut saw_timeout = false;
    for line in stderr.lines() {
        if !line.contains("ERROR:") {
            continue;
        }
        if line.contains("unrecognized configuration parameter \"transaction_timeout\"") {
            saw_timeout = true;
        } else {
            return false;
        }
    }
    saw_timeout
}

/// Adapter 2: Containerized `podman exec countimo-pg16 pg_dump` / `pg_restore` fallback.
#[derive(Debug, Clone)]
pub struct ContainerPgCliBackend {
    pub container_engine: String,
    pub container_name: String,
    pub db_user: String,
    pub db_name: String,
}

fn is_local_container_host(host: Option<&str>) -> bool {
    matches!(
        host,
        None | Some("") | Some("127.0.0.1") | Some("localhost") | Some("::1")
    )
}

impl ContainerPgCliBackend {
    pub fn build_dump_args(&self, database_url: &str) -> Result<Vec<String>, ServerError> {
        let parsed = parse_postgres_url(database_url)?;
        let user = parsed.user.unwrap_or_else(|| self.db_user.clone());
        let db = parsed.db_name.unwrap_or_else(|| self.db_name.clone());

        let mut args = vec!["exec".to_owned()];
        if parsed.password.is_some() {
            args.push("-e".to_owned());
            args.push("PGPASSWORD".to_owned());
        }
        args.push(self.container_name.clone());
        args.extend([
            "pg_dump".to_owned(),
            "--format=custom".to_owned(),
            "--no-owner".to_owned(),
            "--no-privileges".to_owned(),
        ]);
        if !is_local_container_host(parsed.host.as_deref()) {
            if let Some(h) = parsed.host {
                args.push("-h".to_owned());
                args.push(h);
            }
            if let Some(p) = parsed.port {
                args.push("-p".to_owned());
                args.push(p.to_string());
            }
        }
        args.extend(["-U".to_owned(), user, "-d".to_owned(), db]);
        Ok(args)
    }

    pub fn build_restore_args(&self, database_url: &str) -> Result<Vec<String>, ServerError> {
        let parsed = parse_postgres_url(database_url)?;
        let user = parsed.user.unwrap_or_else(|| self.db_user.clone());
        let db = parsed.db_name.unwrap_or_else(|| self.db_name.clone());

        let mut args = vec!["exec".to_owned(), "-i".to_owned()];
        if parsed.password.is_some() {
            args.push("-e".to_owned());
            args.push("PGPASSWORD".to_owned());
        }
        args.push(self.container_name.clone());
        args.extend([
            "pg_restore".to_owned(),
            "--clean".to_owned(),
            "--if-exists".to_owned(),
            "--no-owner".to_owned(),
            "--no-privileges".to_owned(),
        ]);
        if !is_local_container_host(parsed.host.as_deref()) {
            if let Some(h) = parsed.host {
                args.push("-h".to_owned());
                args.push(h);
            }
            if let Some(p) = parsed.port {
                args.push("-p".to_owned());
                args.push(p.to_string());
            }
        }
        args.extend(["-U".to_owned(), user, "-d".to_owned(), db]);
        Ok(args)
    }
}

impl Default for ContainerPgCliBackend {
    fn default() -> Self {
        Self {
            container_engine: std::env::var("COUNTIMO_CONTAINER_ENGINE")
                .unwrap_or_else(|_| "podman".to_owned()),
            container_name: std::env::var("COUNTIMO_PG_CONTAINER")
                .unwrap_or_else(|_| "countimo-pg16".to_owned()),
            db_user: std::env::var("COUNTIMO_PG_USER").unwrap_or_else(|_| "countimo".to_owned()),
            db_name: std::env::var("COUNTIMO_PG_DB").unwrap_or_else(|_| "countimo_dev".to_owned()),
        }
    }
}

impl BackupBackend for ContainerPgCliBackend {
    fn backend_name(&self) -> &'static str {
        "container_pg_cli"
    }

    fn dump_database<'a>(
        &'a self,
        database_url: &'a str,
        out_path: &'a Path,
    ) -> BackupFuture<'a, ()> {
        Box::pin(async move {
            let parsed = parse_postgres_url(database_url)?;
            let args = self.build_dump_args(database_url)?;
            let mut cmd = Command::new(&self.container_engine);
            cmd.args(&args);
            if let Some(pw) = parsed.password.as_deref() {
                cmd.env("PGPASSWORD", pw);
            }
            let output = cmd.output().await.map_err(|e| {
                ServerError::Internal(format!(
                    "gagal menjalankan {} exec pg_dump: {e}",
                    self.container_engine
                ))
            })?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(ServerError::Internal(format!(
                    "container pg_dump gagal (exit {:?}): {stderr}",
                    output.status.code()
                )));
            }

            tokio::fs::write(out_path, &output.stdout)
                .await
                .map_err(|e| ServerError::Internal(format!("gagal menulis berkas backup: {e}")))?;
            Ok(())
        })
    }

    fn restore_database<'a>(
        &'a self,
        database_url: &'a str,
        dump_path: &'a Path,
    ) -> BackupFuture<'a, ()> {
        Box::pin(async move {
            let parsed = parse_postgres_url(database_url)?;
            let args = self.build_restore_args(database_url)?;
            let bytes = tokio::fs::read(dump_path)
                .await
                .map_err(|e| ServerError::Internal(format!("gagal membaca berkas backup: {e}")))?;

            let mut cmd = Command::new(&self.container_engine);
            cmd.args(&args)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped());
            if let Some(pw) = parsed.password.as_deref() {
                cmd.env("PGPASSWORD", pw);
            }
            let mut child = cmd.spawn().map_err(|e| {
                ServerError::Internal(format!(
                    "gagal menjalankan {} exec pg_restore: {e}",
                    self.container_engine
                ))
            })?;

            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(&bytes).await.map_err(|e| {
                    ServerError::Internal(format!("gagal mengirim dump ke stdin pg_restore: {e}"))
                })?;
                drop(stdin);
            }

            let output = child.wait_with_output().await.map_err(|e| {
                ServerError::Internal(format!("gagal menunggu container pg_restore: {e}"))
            })?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(ServerError::Internal(format!(
                    "container pg_restore gagal (exit {:?}): {stderr}",
                    output.status.code()
                )));
            }
            Ok(())
        })
    }
}

/// Adapter 3: Offline test-only adapter recording dumps/restores deterministically.
#[cfg(test)]
#[derive(Debug, Default, Clone)]
pub struct FakeBackupBackend {
    pub payload: Vec<u8>,
}

#[cfg(test)]
impl FakeBackupBackend {
    pub fn new(payload: Vec<u8>) -> Self {
        Self { payload }
    }
}

#[cfg(test)]
impl BackupBackend for FakeBackupBackend {
    fn backend_name(&self) -> &'static str {
        "fake_offline"
    }

    fn dump_database<'a>(
        &'a self,
        _database_url: &'a str,
        out_path: &'a Path,
    ) -> BackupFuture<'a, ()> {
        Box::pin(async move {
            tokio::fs::write(out_path, &self.payload)
                .await
                .map_err(|e| ServerError::Internal(format!("fake dump io error: {e}")))?;
            Ok(())
        })
    }

    fn restore_database<'a>(
        &'a self,
        _database_url: &'a str,
        dump_path: &'a Path,
    ) -> BackupFuture<'a, ()> {
        Box::pin(async move {
            let bytes = tokio::fs::read(dump_path)
                .await
                .map_err(|e| ServerError::Internal(format!("fake restore io error: {e}")))?;
            if bytes.is_empty() {
                return Err(ServerError::Validation(
                    "berkas backup kosong tidak dapat di-restore".to_owned(),
                ));
            }
            Ok(())
        })
    }
}

fn command_exists(bin: &str) -> bool {
    let candidate = Path::new(bin);
    if candidate.is_absolute() {
        #[cfg(windows)]
        if !candidate.exists() && candidate.extension().is_none() {
            return candidate.with_extension("exe").exists();
        }
        return candidate.exists();
    }
    std::env::var_os("PATH")
        .map(|paths| {
            std::env::split_paths(&paths).any(|dir| {
                let full = dir.join(bin);
                #[cfg(windows)]
                if !full.exists() && Path::new(bin).extension().is_none() {
                    return full.with_extension("exe").exists();
                }
                full.exists()
            })
        })
        .unwrap_or(false)
}

/// Deep module managing PostgreSQL backup/restore and cryptographic SHA-256 verification.
#[derive(Clone)]
pub struct BackupManager {
    backend: Arc<dyn BackupBackend>,
}

impl Default for BackupManager {
    fn default() -> Self {
        Self::auto_detect()
    }
}

impl std::fmt::Debug for BackupManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BackupManager")
            .field("backend", &self.backend.backend_name())
            .finish()
    }
}

impl BackupManager {
    pub fn new(backend: Arc<dyn BackupBackend>) -> Self {
        Self { backend }
    }

    /// Selects `HostPgCliBackend` when `pg_dump` exists in PATH/env, otherwise `ContainerPgCliBackend`.
    pub fn auto_detect() -> Self {
        let host = HostPgCliBackend::default();
        if command_exists(&host.pg_dump_bin) && command_exists(&host.pg_restore_bin) {
            Self::new(Arc::new(host))
        } else {
            Self::new(Arc::new(ContainerPgCliBackend::default()))
        }
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend.backend_name()
    }

    pub async fn create_backup(
        &self,
        database_url: &str,
        out_dir: &Path,
    ) -> Result<BackupArtifact, ServerError> {
        tokio::fs::create_dir_all(out_dir)
            .await
            .map_err(|e| ServerError::Internal(format!("gagal membuat direktori backup: {e}")))?;

        let now = Utc::now();
        let backup_id = Uuid::new_v4().to_string();
        let filename = format!(
            "countimo_backup_{}_{}.dump",
            now.format("%Y%m%dT%H%M%SZ"),
            &backup_id[..8]
        );
        let dump_path: PathBuf = out_dir.join(&filename);

        self.backend.dump_database(database_url, &dump_path).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dump_path, std::fs::Permissions::from_mode(0o600));
        }

        let bytes = tokio::fs::read(&dump_path)
            .await
            .map_err(|e| ServerError::Internal(format!("gagal membaca hasil backup: {e}")))?;
        let sha256 = sha256_hex(&bytes);
        let size_bytes = bytes.len() as u64;

        let sidecar_path = out_dir.join(format!("{filename}.sha256"));
        tokio::fs::write(&sidecar_path, format!("{sha256}  {filename}\n"))
            .await
            .map_err(|e| ServerError::Internal(format!("gagal menulis checksum sha256: {e}")))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&sidecar_path, std::fs::Permissions::from_mode(0o600));
        }

        Ok(BackupArtifact {
            backup_id,
            file_path: dump_path.display().to_string(),
            sha256_hex: sha256,
            size_bytes,
            backend_kind: self.backend.backend_name().to_owned(),
            created_at: now.to_rfc3339(),
        })
    }

    pub async fn verify_checksum(
        &self,
        dump_path: &Path,
        expected_sha256_hex: &str,
    ) -> Result<String, ServerError> {
        let bytes = tokio::fs::read(dump_path)
            .await
            .map_err(|e| ServerError::NotFound(format!("berkas backup tidak ditemukan: {e}")))?;
        let actual_hex = sha256_hex(&bytes);
        let expected_norm = expected_sha256_hex.trim().to_ascii_lowercase();
        if !constant_time_eq_str(&actual_hex, &expected_norm) {
            return Err(ServerError::Validation(format!(
                "checksum SHA-256 tidak cocok (diharapkan {expected_norm}, aktual {actual_hex})"
            )));
        }
        Ok(actual_hex)
    }

    pub async fn restore_backup(
        &self,
        database_url: &str,
        dump_path: &Path,
        expected_sha256_hex: &str,
    ) -> Result<(), ServerError> {
        self.verify_checksum(dump_path, expected_sha256_hex).await?;
        self.backend
            .restore_database(database_url, dump_path)
            .await?;
        Ok(())
    }
}

/// Ensures `target` resolves strictly inside `base_dir` (blocking `..` and symlink traversal).
pub fn resolve_path_within_dir(base_dir: &Path, target: &Path) -> Result<PathBuf, ServerError> {
    let base_canon = std::fs::canonicalize(base_dir).map_err(|_| {
        ServerError::Validation(
            "direktori backup dasar tidak ditemukan atau tidak valid".to_owned(),
        )
    })?;
    let candidate = if target.is_absolute() {
        target.to_path_buf()
    } else {
        base_canon.join(target)
    };
    let target_canon = std::fs::canonicalize(&candidate)
        .map_err(|_| ServerError::NotFound("berkas/direktori backup tidak ditemukan".to_owned()))?;
    if !target_canon.starts_with(&base_canon) {
        return Err(ServerError::Forbidden(
            "akses path di luar direktori backup resmi ditolak".to_owned(),
        ));
    }
    Ok(target_canon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fake_backup_and_sha256_verification_rejects_tampering() {
        let dir = std::env::temp_dir().join(format!("countimo_backup_test_{}", Uuid::new_v4()));
        let backend = Arc::new(FakeBackupBackend::new(
            b"PGDMP-COUNTIMO-TEST-PAYLOAD".to_vec(),
        ));
        let mgr = BackupManager::new(backend);

        let artifact = mgr
            .create_backup("postgres://local/test", &dir)
            .await
            .expect("create backup");
        assert_eq!(artifact.backend_kind, "fake_offline");
        assert_eq!(artifact.sha256_hex.len(), 64);

        let dump_path = Path::new(&artifact.file_path);
        mgr.restore_backup("postgres://local/test", dump_path, &artifact.sha256_hex)
            .await
            .expect("restore with matching sha256");

        // Tamper dump file -> SHA-256 verification MUST reject restore
        tokio::fs::write(dump_path, b"TAMPERED-BYTES")
            .await
            .unwrap();
        let err = mgr
            .restore_backup("postgres://local/test", dump_path, &artifact.sha256_hex)
            .await
            .unwrap_err();
        assert!(matches!(err, ServerError::Validation(_)));

        // Path traversal outside backup dir MUST be rejected
        assert!(resolve_path_within_dir(&dir, Path::new("../../etc/passwd")).is_err());

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[test]
    fn parse_postgres_url_handles_full_encoded_and_minimal_urls() {
        let full = parse_postgres_url(
            "postgres://ops_user:p%40ss%23word@127.0.0.1:5433/countimo_scratch?sslmode=disable",
        )
        .expect("parse full url");
        assert_eq!(full.user.as_deref(), Some("ops_user"));
        assert_eq!(full.password.as_deref(), Some("p@ss#word"));
        assert_eq!(full.host.as_deref(), Some("127.0.0.1"));
        assert_eq!(full.port, Some(5433));
        assert_eq!(full.db_name.as_deref(), Some("countimo_scratch"));

        let ipv6 = parse_postgres_url("postgresql://admin@[::1]:5434/prod_db").expect("parse ipv6");
        assert_eq!(ipv6.user.as_deref(), Some("admin"));
        assert_eq!(ipv6.password, None);
        assert_eq!(ipv6.host.as_deref(), Some("::1"));
        assert_eq!(ipv6.port, Some(5434));
        assert_eq!(ipv6.db_name.as_deref(), Some("prod_db"));

        let minimal = parse_postgres_url("postgres://localhost/").expect("parse minimal");
        assert_eq!(minimal.user, None);
        assert_eq!(minimal.password, None);
        assert_eq!(minimal.host.as_deref(), Some("localhost"));
        assert_eq!(minimal.port, None);
        assert_eq!(minimal.db_name, None);

        assert!(matches!(
            parse_postgres_url("mysql://localhost/db"),
            Err(ServerError::Validation(_))
        ));
    }

    #[test]
    fn container_and_host_backends_build_cli_args_from_database_url() {
        let container = ContainerPgCliBackend {
            container_engine: "podman".to_owned(),
            container_name: "countimo-pg16".to_owned(),
            db_user: "fallback_user".to_owned(),
            db_name: "fallback_db".to_owned(),
        };

        let dump_args = container
            .build_dump_args("postgres://custom_user:s3cr3t@127.0.0.1:5433/scratch_db")
            .expect("dump args");
        assert_eq!(
            dump_args,
            vec![
                "exec",
                "-e",
                "PGPASSWORD",
                "countimo-pg16",
                "pg_dump",
                "--format=custom",
                "--no-owner",
                "--no-privileges",
                "-U",
                "custom_user",
                "-d",
                "scratch_db",
            ]
        );

        let restore_remote = container
            .build_restore_args("postgres://admin@db.internal:6432/restore_target")
            .expect("restore remote args");
        assert_eq!(
            restore_remote,
            vec![
                "exec",
                "-i",
                "countimo-pg16",
                "pg_restore",
                "--clean",
                "--if-exists",
                "--no-owner",
                "--no-privileges",
                "-h",
                "db.internal",
                "-p",
                "6432",
                "-U",
                "admin",
                "-d",
                "restore_target",
            ]
        );

        let fallback_args = container
            .build_dump_args("postgres://localhost")
            .expect("fallback args");
        assert_eq!(
            fallback_args,
            vec![
                "exec",
                "countimo-pg16",
                "pg_dump",
                "--format=custom",
                "--no-owner",
                "--no-privileges",
                "-U",
                "fallback_user",
                "-d",
                "fallback_db",
            ]
        );

        let host = HostPgCliBackend::default();
        let host_dump = host
            .build_dump_args(
                "postgres://countimo:pw@127.0.0.1:5433/countimo_dev",
                Path::new("/tmp/a.dump"),
            )
            .expect("host dump");
        assert_eq!(
            host_dump,
            vec![
                "--format=custom",
                "--no-owner",
                "--no-privileges",
                "--file",
                "/tmp/a.dump",
                "postgres://countimo:pw@127.0.0.1:5433/countimo_dev",
            ]
        );

        let host_restore = host
            .build_restore_args(
                "postgres://countimo:pw@127.0.0.1:5433/scratch_db",
                Path::new("/tmp/a.dump"),
            )
            .expect("host restore");
        assert_eq!(
            host_restore,
            vec![
                "--clean",
                "--if-exists",
                "--no-owner",
                "--no-privileges",
                "--dbname",
                "postgres://countimo:pw@127.0.0.1:5433/scratch_db",
                "/tmp/a.dump",
            ]
        );
    }
}
