use countimo_codegen::{check_outputs, generate_all, write_outputs};
use countimo_metadata::MetadataRegistry;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn load_active_registry() -> MetadataRegistry {
    let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    MetadataRegistry::load_from_dir(&specs_dir).expect("load specs/")
}

#[test]
fn codegen_is_deterministic_and_covers_all_826_active_doctypes() {
    let reg = load_active_registry();
    let out_a = generate_all(&reg).expect("first generate_all");
    let out_b = generate_all(&reg).expect("second generate_all");

    assert_eq!(out_a, out_b, "output codegen harus 100% deterministik");
    assert_eq!(out_a.audit.doctype_count, 826);
    assert_eq!(out_a.audit.physical_table_count, 760);
    assert_eq!(out_a.audit.single_count, 66); // 62 Single + 4 Virtual
    assert_eq!(out_a.audit.total_fields, 14_145);

    for entry in &out_a.audit.entries {
        assert_eq!(
            entry.child_tables_deferred, 0,
            "child_tables_deferred harus 0 pada {}",
            entry.slug
        );
    }

    // Must NOT emit 0002_spike_50.sql or bundled apps/desktop/src/generated/schemas/*.json
    assert!(!out_a.files.contains_key("migrations/0002_spike_50.sql"));
    assert!(
        !out_a
            .files
            .keys()
            .any(|k| k.starts_with("apps/desktop/src/generated/schemas/"))
    );

    assert!(out_a.files.contains_key("migrations/0001_sys_core.sql"));
    let mod_migrations: Vec<&String> = out_a
        .files
        .keys()
        .filter(|k| k.starts_with("migrations/00") && k.contains("_mod_"))
        .collect();
    assert_eq!(
        mod_migrations.len(),
        31,
        "harus ada tepat 31 berkas migrasi per-modul (0010..0040)"
    );
    assert!(out_a.files.contains_key("migrations/0010_mod_accounts.sql"));
    assert!(out_a.files.contains_key("migrations/0040_mod_workflow.sql"));

    assert!(
        out_a
            .files
            .contains_key("apps/desktop/src/generated/manifest.json")
    );
    assert!(
        out_a
            .files
            .contains_key("apps/desktop/src/generated/glossary.json")
    );
}

#[test]
fn generated_sql_enforces_rls_grants_unique_columns_and_63_byte_idents() {
    let reg = load_active_registry();
    let out = generate_all(&reg).expect("generate_all");

    let mut total_create_tables = 0usize;
    let mut total_rls_tables = 0usize;

    for (path, ddl) in &out.files {
        if !path.starts_with("migrations/00") || !path.contains("_mod_") {
            continue;
        }
        total_create_tables += ddl.matches("CREATE TABLE IF NOT EXISTS ").count();
        total_rls_tables += ddl.matches("ENABLE ROW LEVEL SECURITY;").count();

        // Every CREATE TABLE block must have strictly unique column names
        for block in ddl.split("CREATE TABLE IF NOT EXISTS ").skip(1) {
            let body = block
                .split_once('(')
                .and_then(|(_, rest)| rest.rsplit_once(");"))
                .map(|(inner, _)| inner)
                .expect("valid CREATE TABLE body");
            let mut seen_cols = HashSet::new();
            for line in body.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with('"')
                    && let Some(col_name) =
                        trimmed.strip_prefix('"').and_then(|s| s.split('"').next())
                {
                    assert!(
                        seen_cols.insert(col_name.to_owned()),
                        "duplikasi kolom SQL {col_name:?} dalam {path}:\n{block}"
                    );
                }
            }
        }

        // All generated PostgreSQL index names must fit <= 63 bytes
        for line in ddl.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed
                .strip_prefix("CREATE INDEX IF NOT EXISTS \"")
                .or_else(|| trimmed.strip_prefix("CREATE UNIQUE INDEX IF NOT EXISTS \""))
            {
                let idx_name = rest.split('"').next().expect("index name");
                assert!(
                    idx_name.len() <= 63,
                    "nama indeks melebihi 63 byte PG ({} bytes) di {path}: {}",
                    idx_name.len(),
                    idx_name
                );
            }
        }
    }

    assert_eq!(
        total_create_tables, 760,
        "harus ada tepat 760 CREATE TABLE fisik"
    );
    // 138 physical tables with `company` column + `doc_company` = 139 RLS-enabled tables
    assert_eq!(
        total_rls_tables, 139,
        "harus mengaktifkan FORCE RLS pada 138 tabel berkolom company + doc_company"
    );

    let setup_ddl = out
        .files
        .get("migrations/0035_mod_setup.sql")
        .or_else(|| {
            out.files
                .iter()
                .find(|(k, _)| k.ends_with("_mod_setup.sql"))
                .map(|(_, v)| v)
        })
        .expect("setup module migration");
    assert!(setup_ddl.contains("ALTER TABLE \"doc_company\" ENABLE ROW LEVEL SECURITY;"));
    assert!(setup_ddl.contains("ALTER TABLE \"doc_company\" FORCE ROW LEVEL SECURITY;"));
    assert!(setup_ddl.contains("OR \"name\" = ANY("));
    assert!(
        setup_ddl.contains("IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app')")
    );
}

#[test]
fn check_outputs_ignores_1a_rbac_migrations() {
    let reg = load_active_registry();
    let out = generate_all(&reg).expect("generate_all");
    let tmp = std::env::temp_dir().join(format!("countimo_codegen_check_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    write_outputs(&out, &tmp).expect("write_outputs");

    // Simulate 1A-owned migrations existing alongside codegen migrations
    fs::write(tmp.join("migrations/0002_sys_auth_rbac.sql"), "-- 1A").expect("write 0002");
    fs::write(tmp.join("migrations/0003_seed_rbac_defaults.sql"), "-- 1A").expect("write 0003");

    assert!(
        check_outputs(&out, &tmp).is_ok(),
        "check_outputs wajib mengabaikan migrasi RBAC milik 1A"
    );
    let _ = fs::remove_dir_all(&tmp);
}
