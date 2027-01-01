use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use countimo_metadata::{MetadataRegistry, SafeExpr};

pub mod audit;
pub mod error;
pub mod rust_gen;
pub mod sql_gen;
pub mod ui_gen;

pub use audit::{AuditReport, DoctypeAuditEntry};
pub use error::{CodegenError, DriftReport};

/// Hand-authored migrations (1A RBAC + Phase 2 indexes/assets) intentionally excluded from codegen drift checks.
pub const NON_CODEGEN_MIGRATIONS: &[&str] = &[
    "migrations/0002_sys_auth_rbac.sql",
    "migrations/0003_seed_rbac_defaults.sql",
    "migrations/0041_phase2_indexes_and_assets.sql",
    "migrations/0042_bom_operation_rate_presence.sql",
    "migrations/0043_device_registration_codes.sql",
    "migrations/0044_security_pin.sql",
    "migrations/0045_production_tracking.sql",
    "migrations/0046_agent_hub.sql",
    "migrations/0047_rebrand_nomia_labels.sql",
    "migrations/0048_rbac_tier1_operational_roles.sql",
    "migrations/0049_company_setup_blueprint.sql",
    "migrations/0050_perf_indexes.sql",
    "migrations/0051_auth_security_hardening.sql",
    "migrations/0052_rls_and_db_hardening.sql",
    "migrations/0053_reaudit_db_fixes.sql",
];

fn count_exprs(expr: &Option<SafeExpr>) -> (usize, usize) {
    match expr {
        None => (0, 0),
        Some(SafeExpr::UnsupportedHook { .. }) => (1, 1),
        Some(_) => (1, 0),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodegenOutput {
    pub files: BTreeMap<String, String>,
    pub audit: AuditReport,
}

/// Pure deterministic generator: converts validated Clean-Room specs into PostgreSQL DDL,
/// Rust manifest constants, React manifest/glossary JSON, and audit report without touching disk.
pub fn generate_all(registry: &MetadataRegistry) -> Result<CodegenOutput, CodegenError> {
    let mut files = BTreeMap::new();

    let sys_core_sql = sql_gen::generate_sys_core_sql();
    files.insert("migrations/0001_sys_core.sql".to_owned(), sys_core_sql);

    let (mod_migrations, sql_stats) = sql_gen::generate_module_migrations(registry)?;
    files.extend(mod_migrations);

    let rust_manifest = rust_gen::generate_rust_manifest(registry);
    files.insert(
        "crates/countimo-metadata/src/generated_manifest.rs".to_owned(),
        rust_manifest,
    );

    let ui_manifest = ui_gen::serialize_ui_manifest(registry)?;
    files.insert(
        "apps/desktop/src/generated/manifest.json".to_owned(),
        ui_manifest,
    );

    let glossary_json = serde_json::to_string_pretty(registry.glossary_file())? + "\n";
    files.insert(
        "apps/desktop/src/generated/glossary.json".to_owned(),
        glossary_json,
    );

    let stats_by_slug: BTreeMap<&str, &sql_gen::SqlTableStats> = sql_stats
        .iter()
        .map(|(slug, st)| (slug.as_str(), st))
        .collect();

    let mut entries = Vec::with_capacity(registry.len());
    let mut physical_table_count = 0usize;
    let mut single_count = 0usize;
    let mut total_fields = 0usize;
    let mut safe_expr_total = 0usize;
    let mut safe_expr_unsupported = 0usize;

    for spec in registry.doctypes() {
        // Build UI schema strictly to audit child-table resolution (do NOT emit 826 bundled JSON files).
        let (_ui_schema, child_inc, child_def) = ui_gen::build_ui_schema(spec, registry);

        let mut dt_expr_total = 0usize;
        let mut dt_expr_unsup = 0usize;
        for f in &spec.fields {
            for e in [
                &f.depends_on,
                &f.mandatory_depends_on,
                &f.read_only_depends_on,
            ] {
                let (t, u) = count_exprs(e);
                dt_expr_total += t;
                dt_expr_unsup += u;
            }
        }

        if spec.is_physical_table() {
            physical_table_count += 1;
        } else {
            single_count += 1;
        }

        let st = stats_by_slug
            .get(spec.slug.as_str())
            .ok_or_else(|| CodegenError::Generation(format!("missing stats for {}", spec.slug)))?;

        total_fields += spec.fields.len();
        safe_expr_total += dt_expr_total;
        safe_expr_unsupported += dt_expr_unsup;

        entries.push(DoctypeAuditEntry {
            slug: spec.slug.clone(),
            name: spec.name.clone(),
            kind: format!("{:?}", spec.kind),
            total_fields: spec.fields.len(),
            sql_columns: st.sql_columns,
            virtual_fields_skipped: st.virtual_fields_skipped,
            child_tables_included: child_inc,
            child_tables_deferred: child_def,
            safe_expr_total: dt_expr_total,
            safe_expr_unsupported: dt_expr_unsup,
        });
    }

    let audit = AuditReport {
        doctype_count: registry.len(),
        physical_table_count,
        single_count,
        total_fields,
        safe_expr_total,
        safe_expr_unsupported,
        entries,
    };

    let audit_json = serde_json::to_string_pretty(&audit)? + "\n";
    files.insert("specs/generated_audit_report.json".to_owned(), audit_json);

    Ok(CodegenOutput { files, audit })
}

pub fn write_outputs(output: &CodegenOutput, out_root: &Path) -> Result<(), CodegenError> {
    for (rel_path, content) in &output.files {
        let full_path = out_root.join(rel_path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).map_err(|source| CodegenError::Io {
                path: parent.display().to_string(),
                source,
            })?;
        }
        fs::write(&full_path, content).map_err(|source| CodegenError::Io {
            path: full_path.display().to_string(),
            source,
        })?;
    }
    Ok(())
}

pub fn check_outputs(output: &CodegenOutput, out_root: &Path) -> Result<(), Vec<DriftReport>> {
    let mut drifts = Vec::new();
    for (rel_path, expected) in &output.files {
        let full_path = out_root.join(rel_path);
        match fs::read_to_string(&full_path) {
            Ok(actual) => {
                if &actual != expected {
                    drifts.push(DriftReport {
                        path: rel_path.clone(),
                        reason: "isi berkas berbeda dengan output generator terbaru".to_owned(),
                    });
                }
            }
            Err(err) => {
                drifts.push(DriftReport {
                    path: rel_path.clone(),
                    reason: format!("berkas tidak dapat dibaca: {err}"),
                });
            }
        }
    }

    // Ensure no stale `migrations/*.sql` files exist outside codegen output + 1A RBAC migrations
    let mig_dir = out_root.join("migrations");
    if let Ok(entries) = fs::read_dir(&mig_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("sql") {
                continue;
            }
            if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                let rel = format!("migrations/{file_name}");
                if NON_CODEGEN_MIGRATIONS.contains(&rel.as_str()) {
                    continue;
                }
                if !output.files.contains_key(&rel) {
                    drifts.push(DriftReport {
                        path: rel,
                        reason: "berkas migrasi usang harus dihapus".to_owned(),
                    });
                }
            }
        }
    }

    // Ensure no legacy bundled `apps/desktop/src/generated/schemas/*.json` files remain
    let schemas_dir = out_root.join("apps/desktop/src/generated/schemas");
    if let Ok(entries) = fs::read_dir(&schemas_dir) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|s| s.to_str()) == Some("json") {
                drifts.push(DriftReport {
                    path: format!(
                        "apps/desktop/src/generated/schemas/{}",
                        entry.file_name().to_string_lossy()
                    ),
                    reason: "skema statis fase 0 tidak boleh dibundel lagi (gunakan lazy loader)"
                        .to_owned(),
                });
            }
        }
    }

    if drifts.is_empty() {
        Ok(())
    } else {
        Err(drifts)
    }
}
