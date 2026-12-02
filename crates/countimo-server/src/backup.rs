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

/// Persistence/CLI seam for PostgreSQL dump & restore (`HostPgCliBackend`, `ContainerPgCliBackend`, `FakeBackupBackend`).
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

/// Adapter 1: Native host `pg_dump` / `pg_restore` CLI binaries.
#[derive(Debug, Clone)]
pub struct HostPgCliBackend {
    pub pg_dump_bin: String,
    pub pg_restore_bin: String,
}

impl Default for HostPgCliBackend {
    fn default() -> Self {
        Self {
            pg_dump_bin: std::env::var("COUNTIMO_PG_DUMP_BIN")
                .unwrap_or_else(|_| "pg_dump".to_owned()),
            pg_restore_bin: std::env::var("COUNTIMO_PG_RESTORE_BIN")
                .unwrap_or_else(|_| "pg_restore".to_owned()),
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
            let output = Command::new(&self.pg_dump_bin)
                .arg("--format=custom")
                .arg("--no-owner")
                .arg("--no-privileges")
                .arg("--file")
                .arg(out_path)
                .arg(database_url)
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
            let output = Command::new(&self.pg_restore_bin)
                .arg("--clean")
                .arg("--if-exists")
                .arg("--no-owner")
                .arg("--no-privileges")
                .arg("--dbname")
                .arg(database_url)
                .arg(dump_path)
                .output()
                .await
                .map_err(|e| {
                    ServerError::Internal(format!("gagal menjalankan pg_restore: {e}"))
                })?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(ServerError::Internal(format!(
                    "pg_restore gagal (exit {:?}): {stderr}",
                    output.status.code()
                )));
            }
            Ok(())
        })
    }
}

/// Adapter 2: Containerized `podman exec countimo-pg16 pg_dump` / `pg_restore` fallback.
#[derive(Debug, Clone)]
pub struct ContainerPgCliBackend {
    pub container_engine: String,
    pub container_name: String,
    pub db_user: String,
    pub db_name: String,
}

impl Default for ContainerPgCliBackend {
    fn default() -> Self {
        Self {
            container_engine: std::env::var("COUNTIMO_CONTAINER_ENGINE")
                .unwrap_or_else(|_| "podman".to_owned()),
            container_name: std::env::var("COUNTIMO_PG_CONTAINER")
                .unwrap_or_else(|_| "countimo-pg16".to_owned()),
            db_user: std::env::var("COUNTIMO_PG_USER")
                .unwrap_or_else(|_| "countimo".to_owned()),
            db_name: std::env::var("COUNTIMO_PG_DB")
                .unwrap_or_else(|_| "countimo_dev".to_owned()),
        }
    }
}

impl BackupBackend for ContainerPgCliBackend {
    fn backend_name(&self) -> &'static str {
        "container_pg_cli"
    }

    fn dump_database<'a>(
        &'a self,
        _database_url: &'a str,
        out_path: &'a Path,
    ) -> BackupFuture<'a, ()> {
        Box::pin(async move {
            let output = Command::new(&self.container_engine)
                .args([
                    "exec",
                    &self.container_name,
                    "pg_dump",
                    "--format=custom",
                    "--no-owner",
                    "--no-privileges",
                    "-U",
                    &self.db_user,
                    "-d",
                    &self.db_name,
                ])
                .output()
                .await
                .map_err(|e| {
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
        _database_url: &'a str,
        dump_path: &'a Path,
    ) -> BackupFuture<'a, ()> {
        Box::pin(async move {
            let bytes = tokio::fs::read(dump_path)
                .await
                .map_err(|e| ServerError::Internal(format!("gagal membaca berkas backup: {e}")))?;

            let mut child = Command::new(&self.container_engine)
                .args([
                    "exec",
                    "-i",
                    &self.container_name,
                    "pg_restore",
                    "--clean",
                    "--if-exists",
                    "--no-owner",
                    "--no-privileges",
                    "-U",
                    &self.db_user,
                    "-d",
                    &self.db_name,
                ])
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .map_err(|e| {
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

/// Adapter 3: Offline test adapter recording dumps/restores deterministically.
#[derive(Debug, Default, Clone)]
pub struct FakeBackupBackend {
    pub payload: Vec<u8>,
}

impl FakeBackupBackend {
    pub fn new(payload: Vec<u8>) -> Self {
        Self { payload }
    }
}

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
    if Path::new(bin).is_absolute() {
        return Path::new(bin).exists();
    }
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(bin).exists()))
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

        let bytes = tokio::fs::read(&dump_path)
            .await
            .map_err(|e| ServerError::Internal(format!("gagal membaca hasil backup: {e}")))?;
        let sha256 = sha256_hex(&bytes);
        let size_bytes = bytes.len() as u64;

        let sidecar_path = out_dir.join(format!("{filename}.sha256"));
        tokio::fs::write(&sidecar_path, format!("{sha256}  {filename}\n"))
            .await
            .map_err(|e| ServerError::Internal(format!("gagal menulis checksum sha256: {e}")))?;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fake_backup_and_sha256_verification_rejects_tampering() {
        let dir = std::env::temp_dir().join(format!("countimo_backup_test_{}", Uuid::new_v4()));
        let backend = Arc::new(FakeBackupBackend::new(b"PGDMP-COUNTIMO-TEST-PAYLOAD".to_vec()));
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

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }
}
