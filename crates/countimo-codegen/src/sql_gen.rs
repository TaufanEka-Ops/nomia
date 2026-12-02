use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

use countimo_metadata::{DoctypeSpec, EntityKind, FieldSpec, FieldType, MetadataRegistry};
use countimo_types::DoctypeSlug;
use sha2::{Digest, Sha256};

use crate::error::CodegenError;

#[derive(Debug, Clone)]
pub struct SqlTableStats {
    pub sql_columns: usize,
    pub virtual_fields_skipped: usize,
}

/// Formats a PostgreSQL identifier guaranteed to fit within `NAMEDATALEN - 1` (63 bytes)
/// using a deterministic 8-char SHA-256 suffix when truncated.
pub fn pg_ident(prefix: &str, parts: &[&str]) -> String {
    let mut raw = String::from(prefix);
    for p in parts {
        raw.push('_');
        raw.push_str(p);
    }
    if raw.len() <= 63 {
        return raw;
    }
    let digest = Sha256::digest(raw.as_bytes());
    let hash_hex = format!(
        "{:02x}{:02x}{:02x}{:02x}",
        digest[0], digest[1], digest[2], digest[3]
    );
    let prefix_len = 54.min(raw.len());
    let cut = &raw[..prefix_len];
    format!("{cut}_{hash_hex}")
}

pub fn module_slug(module: &str) -> String {
    let mut out = String::with_capacity(module.len());
    let mut prev_underscore = false;
    for ch in module.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_underscore = false;
        } else if !prev_underscore && !out.is_empty() {
            out.push('_');
            prev_underscore = true;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    out
}

fn escape_sql_str(val: &str) -> String {
    val.replace('\'', "''")
}

fn is_text_sql_type(sql_type: &str) -> bool {
    sql_type.starts_with("VARCHAR") || sql_type == "TEXT"
}

fn format_column_def(field: &FieldSpec) -> Option<(String, &'static str)> {
    let base_type = field.fieldtype.sql_column_type()?;
    let mut def = format!("\"{}\" {base_type}", field.fieldname);
    if field.fieldtype == FieldType::Select
        && field.fieldname != "naming_series"
        && !field.options.select_options.is_empty()
    {
        let allowed: Vec<String> = field
            .options
            .select_options
            .iter()
            .map(|o| format!("'{}'", escape_sql_str(o)))
            .collect();
        let _ = write!(
            def,
            " CHECK (\"{}\" IS NULL OR \"{}\" = '' OR \"{}\" IN ({}))",
            field.fieldname,
            field.fieldname,
            field.fieldname,
            allowed.join(", ")
        );
    }
    Some((def, base_type))
}

pub fn generate_sys_core_sql() -> String {
    r#"-- Countimo Clean-Room Migration 0001: System Core Tables
-- Generated deterministically by countimo-codegen (do not edit by hand).

CREATE TABLE IF NOT EXISTS "sys_singles" (
    "doctype" VARCHAR(140) NOT NULL,
    "field" VARCHAR(140) NOT NULL,
    "value" TEXT,
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    PRIMARY KEY ("doctype", "field")
);

CREATE TABLE IF NOT EXISTS "sys_series" (
    "name" VARCHAR(140) PRIMARY KEY,
    "current" BIGINT NOT NULL DEFAULT 0,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "meta_custom_field" (
    "name" VARCHAR(140) PRIMARY KEY,
    "dt" VARCHAR(140) NOT NULL,
    "fieldname" VARCHAR(140) NOT NULL,
    "fieldtype" VARCHAR(64) NOT NULL,
    "label_id" VARCHAR(255) NOT NULL,
    "options" JSONB NOT NULL DEFAULT '{}'::jsonb,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "meta_property_setter" (
    "name" VARCHAR(140) PRIMARY KEY,
    "doc_type" VARCHAR(140) NOT NULL,
    "field_name" VARCHAR(140),
    "property" VARCHAR(140) NOT NULL,
    "value" TEXT,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "meta_doctype_manifest" (
    "slug" VARCHAR(55) PRIMARY KEY,
    "name" VARCHAR(140) NOT NULL UNIQUE,
    "kind" VARCHAR(32) NOT NULL,
    "table_name" VARCHAR(140),
    "field_count" INTEGER NOT NULL,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE
            "sys_singles",
            "sys_series",
            "meta_custom_field",
            "meta_property_setter",
            "meta_doctype_manifest"
        TO "countimo_app";
    END IF;
END $$;
"#
    .to_owned()
}

pub type ModuleMigrationsOutput = (BTreeMap<String, String>, Vec<(String, SqlTableStats)>);

/// Deterministic per-module PostgreSQL migrations (`0010_mod_<module>.sql .. 0040_mod_<module>.sql`)
/// covering all 826 active DocTypes across 31 modules, with `ENABLE/FORCE ROW LEVEL SECURITY`
/// on `doc_company` and every physical table carrying a `company` column.
pub fn generate_module_migrations(
    registry: &MetadataRegistry,
) -> Result<ModuleMigrationsOutput, CodegenError> {
    let mut by_module: BTreeMap<String, (&str, Vec<&DoctypeSpec>)> = BTreeMap::new();
    for spec in registry.doctypes() {
        let mslug = module_slug(&spec.module);
        by_module
            .entry(mslug)
            .or_insert_with(|| (spec.module.as_str(), Vec::new()))
            .1
            .push(spec);
    }

    let mut migration_files = BTreeMap::new();
    let mut stats = Vec::with_capacity(registry.len());

    for (idx, (mslug, (module_name, specs))) in by_module.into_iter().enumerate() {
        let seq = 10 + idx;
        let rel_path = format!("migrations/{seq:04}_mod_{mslug}.sql");

        let mut physical_count = 0usize;
        let mut single_count = 0usize;
        let mut virtual_count = 0usize;
        for s in &specs {
            match s.kind {
                EntityKind::Single => single_count += 1,
                EntityKind::Virtual => virtual_count += 1,
                _ => physical_count += 1,
            }
        }

        let mut out = format!(
            "-- Countimo Clean-Room Migration {seq:04}: Module {module_name} ({physical_count} physical, {single_count} single, {virtual_count} virtual)\n\
             -- Generated deterministically by countimo-codegen (do not edit by hand).\n\n"
        );

        let mut physical_tables_in_mod: Vec<String> = Vec::with_capacity(physical_count);

        for spec in specs {
            let slug = DoctypeSlug::parse(&spec.slug)
                .map_err(|err| CodegenError::Generation(err.to_string()))?;

            if !spec.is_physical_table() {
                let kind_str = if spec.kind == EntityKind::Single {
                    "single"
                } else {
                    "virtual"
                };
                let _ = writeln!(
                    out,
                    "-- [{kind_str}] {} ({}) stored in sys_singles / virtual provider",
                    spec.name, spec.slug
                );
                let _ = writeln!(
                    out,
                    "INSERT INTO \"meta_doctype_manifest\" (\"slug\", \"name\", \"kind\", \"table_name\", \"field_count\")\n\
                     VALUES ('{}', '{}', '{kind_str}', NULL, {})\n\
                     ON CONFLICT (\"slug\") DO UPDATE SET \"name\" = EXCLUDED.\"name\", \"kind\" = EXCLUDED.\"kind\", \"table_name\" = NULL, \"field_count\" = EXCLUDED.\"field_count\", \"updated_at\" = NOW();\n",
                    escape_sql_str(slug.as_str()),
                    escape_sql_str(&spec.name),
                    spec.fields.len(),
                );
                stats.push((
                    spec.slug.clone(),
                    SqlTableStats {
                        sql_columns: 0,
                        virtual_fields_skipped: spec.fields.iter().filter(|f| f.is_virtual).count(),
                    },
                ));
                continue;
            }

            let table_name = slug.table_name();
            let table_stats = emit_physical_table(&mut out, spec, &table_name);
            physical_tables_in_mod.push(table_name.clone());

            let kind_str = match spec.kind {
                EntityKind::Document => "document",
                EntityKind::Submittable => "submittable",
                EntityKind::ChildTable => "child_table",
                EntityKind::Tree => "tree",
                EntityKind::Single | EntityKind::Virtual => unreachable!(),
            };
            let _ = writeln!(
                out,
                "INSERT INTO \"meta_doctype_manifest\" (\"slug\", \"name\", \"kind\", \"table_name\", \"field_count\")\n\
                 VALUES ('{}', '{}', '{kind_str}', '{}', {})\n\
                 ON CONFLICT (\"slug\") DO UPDATE SET \"name\" = EXCLUDED.\"name\", \"kind\" = EXCLUDED.\"kind\", \"table_name\" = EXCLUDED.\"table_name\", \"field_count\" = EXCLUDED.\"field_count\", \"updated_at\" = NOW();\n",
                escape_sql_str(slug.as_str()),
                escape_sql_str(&spec.name),
                escape_sql_str(&table_name),
                spec.fields.len(),
            );
            stats.push((spec.slug.clone(), table_stats));
        }

        if !physical_tables_in_mod.is_empty() {
            let quoted_tables: Vec<String> = physical_tables_in_mod
                .iter()
                .map(|t| format!("\"{t}\""))
                .collect();
            let _ = writeln!(
                out,
                "DO $$\n\
                 BEGIN\n\
                 \x20   IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN\n\
                 \x20       GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE {} TO \"countimo_app\";\n\
                 \x20   END IF;\n\
                 END $$;",
                quoted_tables.join(", ")
            );
        }

        migration_files.insert(rel_path, out);
    }

    Ok((migration_files, stats))
}

fn has_physical_company_column(spec: &DoctypeSpec) -> bool {
    spec.fields.iter().any(|f| {
        f.fieldname == "company" && !f.is_virtual && f.fieldtype.sql_column_type().is_some()
    })
}

fn emit_physical_table(out: &mut String, spec: &DoctypeSpec, table_name: &str) -> SqlTableStats {
    let mut cols: Vec<String> = vec![
        "\"name\" VARCHAR(140) PRIMARY KEY".to_owned(),
        "\"creation\" TIMESTAMPTZ NOT NULL DEFAULT NOW()".to_owned(),
        "\"modified\" TIMESTAMPTZ NOT NULL DEFAULT NOW()".to_owned(),
        "\"modified_by\" VARCHAR(140) NOT NULL DEFAULT 'system'".to_owned(),
        "\"owner\" VARCHAR(140) NOT NULL DEFAULT 'system'".to_owned(),
        "\"docstatus\" SMALLINT NOT NULL DEFAULT 0".to_owned(),
        "\"idx\" INTEGER NOT NULL DEFAULT 0".to_owned(),
    ];
    let mut emitted: HashSet<String> = [
        "name",
        "creation",
        "modified",
        "modified_by",
        "owner",
        "docstatus",
        "idx",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();

    let mut constraints: Vec<String> = Vec::new();
    let mut indexes: Vec<String> = Vec::new();

    if spec.kind == EntityKind::Submittable {
        constraints.push("CHECK (\"docstatus\" IN (0, 1, 2))".to_owned());
        cols.push("\"amended_from\" VARCHAR(140)".to_owned());
        emitted.insert("amended_from".to_owned());
        let idx_am = pg_ident("idx", &[&spec.slug, "amended_from"]);
        indexes.push(format!(
            "CREATE INDEX IF NOT EXISTS \"{idx_am}\" ON \"{table_name}\" (\"amended_from\");"
        ));
    }

    if spec.kind == EntityKind::ChildTable {
        for (col, sql_ty) in [
            ("parent", "VARCHAR(140) NOT NULL"),
            ("parenttype", "VARCHAR(140) NOT NULL"),
            ("parentfield", "VARCHAR(140) NOT NULL"),
        ] {
            if emitted.insert(col.to_owned()) {
                cols.push(format!("\"{col}\" {sql_ty}"));
            }
        }
        let idx_parent = pg_ident("idx", &[&spec.slug, "parent_lookup"]);
        indexes.push(format!(
            "CREATE INDEX IF NOT EXISTS \"{idx_parent}\" ON \"{table_name}\" (\"parenttype\", \"parent\", \"parentfield\", \"idx\");"
        ));
    }

    if spec.kind == EntityKind::Tree {
        for (col, sql_ty) in [
            ("lft", "INTEGER NOT NULL DEFAULT 0"),
            ("rgt", "INTEGER NOT NULL DEFAULT 0"),
            ("is_group", "BOOLEAN NOT NULL DEFAULT FALSE"),
        ] {
            if emitted.insert(col.to_owned()) {
                cols.push(format!("\"{col}\" {sql_ty}"));
            }
        }
        let idx_nsm = pg_ident("idx", &[&spec.slug, "lft_rgt"]);
        indexes.push(format!(
            "CREATE INDEX IF NOT EXISTS \"{idx_nsm}\" ON \"{table_name}\" (\"lft\", \"rgt\");"
        ));
        if let Some(ref parent_col) = spec.tree_parent_field {
            if emitted.insert(parent_col.clone()) {
                cols.push(format!("\"{parent_col}\" VARCHAR(140)"));
            }
            let idx_p = pg_ident("idx", &[&spec.slug, parent_col]);
            indexes.push(format!(
                "CREATE INDEX IF NOT EXISTS \"{idx_p}\" ON \"{table_name}\" (\"{parent_col}\");"
            ));
        }
    }

    let mut virtual_skipped = 0usize;
    let mut dynamic_links: Vec<(&str, &str)> = Vec::new();

    for field in &spec.fields {
        if field.is_virtual {
            virtual_skipped += 1;
            continue;
        }
        if emitted.contains(&field.fieldname) {
            continue;
        }
        let Some((col_def, sql_base_type)) = format_column_def(field) else {
            continue;
        };
        emitted.insert(field.fieldname.clone());
        cols.push(col_def);

        if field.fieldtype == FieldType::Link {
            let idx_name = pg_ident("idx", &[&spec.slug, &field.fieldname]);
            indexes.push(format!(
                "CREATE INDEX IF NOT EXISTS \"{idx_name}\" ON \"{table_name}\" (\"{}\");",
                field.fieldname
            ));
        } else if field.fieldtype == FieldType::DynamicLink
            && let Some(ref ptr) = field.options.dynamic_link_pointer
        {
            dynamic_links.push((ptr.as_str(), field.fieldname.as_str()));
        }

        if field.unique {
            let uq_name = pg_ident("uq", &[&spec.slug, &field.fieldname]);
            let pred = if is_text_sql_type(sql_base_type) {
                format!(
                    "WHERE \"{}\" IS NOT NULL AND \"{}\" <> ''",
                    field.fieldname, field.fieldname
                )
            } else {
                format!("WHERE \"{}\" IS NOT NULL", field.fieldname)
            };
            indexes.push(format!(
                "CREATE UNIQUE INDEX IF NOT EXISTS \"{uq_name}\" ON \"{table_name}\" (\"{}\") {pred};",
                field.fieldname
            ));
        }
    }

    for (ptr, col) in dynamic_links {
        if emitted.contains(ptr) {
            let idx_name = pg_ident("idx", &[&spec.slug, ptr, col]);
            indexes.push(format!(
                "CREATE INDEX IF NOT EXISTS \"{idx_name}\" ON \"{table_name}\" (\"{ptr}\", \"{col}\");"
            ));
        }
    }

    let sql_columns = cols.len();
    cols.extend(constraints);

    let _ = writeln!(out, "-- DocType: {} ({})", spec.name, spec.label_id);
    let _ = writeln!(out, "CREATE TABLE IF NOT EXISTS \"{table_name}\" (");
    let _ = writeln!(out, "    {}", cols.join(",\n    "));
    let _ = writeln!(out, ");");
    for idx in indexes {
        let _ = writeln!(out, "{idx}");
    }

    // Hybrid PostgreSQL Native RLS on `doc_company` (`name`) and every physical table with `company` column
    let rls_col = if spec.slug == "company" {
        Some("name")
    } else if has_physical_company_column(spec) {
        Some("company")
    } else {
        None
    };

    if let Some(col) = rls_col {
        let _ = writeln!(
            out,
            "ALTER TABLE \"{table_name}\" ENABLE ROW LEVEL SECURITY;\n\
             ALTER TABLE \"{table_name}\" FORCE ROW LEVEL SECURITY;\n\
             DROP POLICY IF EXISTS \"company_isolation\" ON \"{table_name}\";\n\
             CREATE POLICY \"company_isolation\" ON \"{table_name}\"\n\
             \x20   USING (\n\
             \x20       current_setting('countimo.bypass_rls', true) = 'on'\n\
             \x20       OR \"{col}\" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))\n\
             \x20   )\n\
             \x20   WITH CHECK (\n\
             \x20       current_setting('countimo.bypass_rls', true) = 'on'\n\
             \x20       OR \"{col}\" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))\n\
             \x20   );"
        );
    }

    let _ = writeln!(out);

    SqlTableStats {
        sql_columns,
        virtual_fields_skipped: virtual_skipped,
    }
}
