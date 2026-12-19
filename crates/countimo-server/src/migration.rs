//! Safe migration orchestration: detect pending migrations and back up PostgreSQL
//! before applying any schema change.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use sqlx::PgPool;

use crate::ServerError;
use crate::backup::{BackupArtifact, BackupManager};

#[derive(Debug, Clone, Serialize)]
pub struct MigrationOutcome {
    pub pending_before: usize,
    pub applied: usize,
    pub backup: Option<BackupArtifact>,
}

/// Returns pending migration labels in deterministic version order.
pub async fn pending_migrations(pool: &PgPool) -> Result<Vec<String>, ServerError> {
    let table_exists: bool =
        sqlx::query_scalar("SELECT to_regclass('public._sqlx_migrations') IS NOT NULL")
            .fetch_one(pool)
            .await?;
    let applied: HashSet<i64> = if table_exists {
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success = TRUE")
            .fetch_all(pool)
            .await?
            .into_iter()
            .collect()
    } else {
        HashSet::new()
    };
    let migrator = sqlx::migrate!("../../migrations");
    Ok(migrator
        .migrations
        .iter()
        .filter(|migration| !applied.contains(&migration.version))
        .map(|migration| format!("{:04}_{}", migration.version, migration.description))
        .collect())
}

/// Backs up the database when migrations are pending, then applies all migrations.
/// If the backup fails, migrations are not attempted.
pub async fn run_migrations_with_prebackup(
    pool: &PgPool,
    database_url: &str,
    backup_dir: &Path,
    backup_manager: Arc<BackupManager>,
) -> Result<MigrationOutcome, ServerError> {
    let pending = pending_migrations(pool).await?;
    if pending.is_empty() {
        crate::run_migrations(pool)
            .await
            .map_err(|err| ServerError::Internal(format!("migrasi database gagal: {err}")))?;
        return Ok(MigrationOutcome {
            pending_before: 0,
            applied: 0,
            backup: None,
        });
    }

    let artifact = backup_manager
        .create_backup(database_url, backup_dir)
        .await?;
    match crate::run_migrations(pool).await {
        Ok(()) => Ok(MigrationOutcome {
            pending_before: pending.len(),
            applied: pending.len(),
            backup: Some(artifact),
        }),
        Err(err) => Err(ServerError::Internal(format!(
            "migrasi database gagal setelah backup '{}' (sha256 {}): {err}",
            artifact.file_path, artifact.sha256_hex
        ))),
    }
}
