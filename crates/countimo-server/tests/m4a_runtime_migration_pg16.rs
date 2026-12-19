//! PG16 integration: Phase 4-A safe migration (pre-migration backup gate).

use std::sync::Arc;

use countimo_server::backup::BackupManager;
use countimo_server::migration::{pending_migrations, run_migrations_with_prebackup};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    PgPoolOptions::new()
        .max_connections(4)
        .connect(&db_url)
        .await
        .expect("connect PostgreSQL 16")
}

fn replace_db_name(url: &str, new_db: &str) -> String {
    let (base, _) = url.rsplit_once('/').expect("url has database path");
    format!("{base}/{new_db}")
}

#[tokio::test]
async fn pending_migrations_are_backed_up_before_apply_and_blocked_on_backup_failure() {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let admin_pool = setup_pool().await;
    let suffix = &Uuid::new_v4().simple().to_string()[..8];

    // --- Happy path: fresh database has pending migrations, backup created first ---
    let scratch_db = format!("countimo_m4a_{suffix}");
    let scratch_url = replace_db_name(&db_url, &scratch_db);
    sqlx::query(&format!(
        "DROP DATABASE IF EXISTS \"{scratch_db}\" WITH (FORCE)"
    ))
    .execute(&admin_pool)
    .await
    .unwrap();
    sqlx::query(&format!("CREATE DATABASE \"{scratch_db}\" OWNER countimo"))
        .execute(&admin_pool)
        .await
        .unwrap();

    let scratch_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&scratch_url)
        .await
        .unwrap();
    let pending_before = pending_migrations(&scratch_pool).await.unwrap();
    assert!(
        !pending_before.is_empty(),
        "database baru harus punya migrasi tertunda"
    );

    let backup_dir = std::env::temp_dir().join(format!("countimo_m4a_backup_{suffix}"));
    let outcome = run_migrations_with_prebackup(
        &scratch_pool,
        &scratch_url,
        &backup_dir,
        Arc::new(BackupManager::auto_detect()),
    )
    .await
    .unwrap();
    assert_eq!(outcome.pending_before, pending_before.len());
    assert_eq!(outcome.applied, pending_before.len());
    let artifact = outcome.backup.expect("backup pra-migrasi wajib dibuat");
    assert_eq!(artifact.sha256_hex.len(), 64);
    assert!(std::path::Path::new(&artifact.file_path).exists());
    assert!(
        pending_migrations(&scratch_pool).await.unwrap().is_empty(),
        "tidak boleh ada migrasi tertunda setelah apply"
    );
    let table_exists: bool =
        sqlx::query_scalar("SELECT to_regclass('public.meta_doctype_manifest') IS NOT NULL")
            .fetch_one(&scratch_pool)
            .await
            .unwrap();
    assert!(table_exists);
    scratch_pool.close().await;
    let _ = tokio::fs::remove_dir_all(&backup_dir).await;

    // --- Failure path: backup failure blocks migrations entirely ---
    let blocked_db = format!("countimo_m4a_block_{suffix}");
    let blocked_url = replace_db_name(&db_url, &blocked_db);
    sqlx::query(&format!(
        "DROP DATABASE IF EXISTS \"{blocked_db}\" WITH (FORCE)"
    ))
    .execute(&admin_pool)
    .await
    .unwrap();
    sqlx::query(&format!("CREATE DATABASE \"{blocked_db}\" OWNER countimo"))
        .execute(&admin_pool)
        .await
        .unwrap();

    let blocked_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&blocked_url)
        .await
        .unwrap();
    let blocker_file = std::env::temp_dir().join(format!("countimo_m4a_blocker_{suffix}"));
    tokio::fs::write(&blocker_file, b"not a directory")
        .await
        .unwrap();
    let invalid_backup_dir = blocker_file.join("subdir");
    let failed = run_migrations_with_prebackup(
        &blocked_pool,
        &blocked_url,
        &invalid_backup_dir,
        Arc::new(BackupManager::auto_detect()),
    )
    .await;
    assert!(
        failed.is_err(),
        "kegagalan backup harus membatalkan migrasi"
    );
    let company_table: bool =
        sqlx::query_scalar("SELECT to_regclass('public.doc_company') IS NOT NULL")
            .fetch_one(&blocked_pool)
            .await
            .unwrap();
    assert!(
        !company_table,
        "migrasi tidak boleh berjalan ketika backup gagal"
    );
    let still_pending = pending_migrations(&blocked_pool).await.unwrap();
    assert!(!still_pending.is_empty());
    blocked_pool.close().await;
    let _ = tokio::fs::remove_file(&blocker_file).await;

    sqlx::query(&format!(
        "DROP DATABASE IF EXISTS \"{scratch_db}\" WITH (FORCE)"
    ))
    .execute(&admin_pool)
    .await
    .unwrap();
    sqlx::query(&format!(
        "DROP DATABASE IF EXISTS \"{blocked_db}\" WITH (FORCE)"
    ))
    .execute(&admin_pool)
    .await
    .unwrap();
}
