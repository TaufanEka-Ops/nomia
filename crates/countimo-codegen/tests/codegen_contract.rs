use countimo_codegen::generate_all;
use countimo_metadata::MetadataRegistry;
use std::collections::HashSet;
use std::path::Path;

fn load_spike_registry() -> MetadataRegistry {
    let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    MetadataRegistry::load_from_dir(&specs_dir).expect("load specs/")
}

#[test]
fn codegen_is_deterministic_and_covers_all_50_spike_doctypes() {
    let reg = load_spike_registry();
    let out_a = generate_all(&reg).expect("first generate_all");
    let out_b = generate_all(&reg).expect("second generate_all");

    assert_eq!(out_a, out_b, "output codegen harus 100% deterministik");
    assert_eq!(out_a.audit.doctype_count, 50);
    assert_eq!(out_a.audit.physical_table_count, 48);
    assert_eq!(out_a.audit.single_count, 2);
    assert_eq!(out_a.audit.total_fields, 3429);

    for dt in reg.doctypes() {
        let schema_key = format!("apps/desktop/src/generated/schemas/{}.json", dt.slug);
        assert!(
            out_a.files.contains_key(&schema_key),
            "UI schema hilang untuk {}",
            dt.slug
        );
    }
    assert!(out_a.files.contains_key("migrations/0001_sys_core.sql"));
    assert!(out_a.files.contains_key("migrations/0002_spike_50.sql"));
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
fn generated_sql_avoids_pitfalls_duplicates_reserved_words_virtuals_and_long_idents() {
    let reg = load_spike_registry();
    let out = generate_all(&reg).expect("generate_all");
    let ddl = out
        .files
        .get("migrations/0002_spike_50.sql")
        .expect("0002_spike_50.sql");

    let create_table_count = ddl.matches("CREATE TABLE IF NOT EXISTS ").count();
    assert_eq!(
        create_table_count, 48,
        "harus ada tepat 48 CREATE TABLE fisik"
    );

    // Reserved keywords must be double-quoted; Table fields (`references`) must NOT emit SQL columns
    assert!(ddl.contains("\"user\" VARCHAR(140)"));
    assert!(!ddl.contains("\"references\" "));

    // Virtual fields must NOT be emitted as SQL columns
    assert!(
        !ddl.contains("\"last_scanned_warehouse\""),
        "virtual field last_scanned_warehouse tidak boleh masuk DDL"
    );
    assert!(
        !ddl.contains("\"active_sessions\""),
        "virtual Table field tidak boleh masuk DDL"
    );

    // Every CREATE TABLE block must have strictly unique column names (no duplicate lft/rgt or amended_from)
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
                && let Some(col_name) = trimmed.strip_prefix('"').and_then(|s| s.split('"').next())
            {
                assert!(
                    seen_cols.insert(col_name.to_owned()),
                    "duplikasi kolom SQL {col_name:?} dalam blok:\n{block}"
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
                "nama indeks melebihi 63 byte PG ({} bytes): {}",
                idx_name.len(),
                idx_name
            );
        }
    }
}
