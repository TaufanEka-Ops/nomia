use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::field_type::FieldType;
use crate::registry::MetadataRegistry;
use crate::safe_expr::SafeExpr;
use crate::spec::{
    AreaNav, AutonameRule, DoctypeSpec, EntityKind, FetchFromRule, FieldOptions, FieldSpec,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiManifestEntry {
    pub slug: String,
    pub name: String,
    pub label_id: String,
    pub module: String,
    pub area_nav: AreaNav,
    pub kind: EntityKind,
    pub field_count: usize,
    pub summary_hint_id: String,
    pub glossary_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiFieldSchema {
    pub fieldname: String,
    pub fieldtype: FieldType,
    pub widget: String,
    pub label_id: String,
    pub glossary_key: Option<String>,
    pub hint_awam: Option<String>,
    pub show_inline_helper: bool,
    pub options: FieldOptions,
    pub child_status: Option<String>,
    pub child_schema_slug: Option<String>,
    pub default_value: Option<String>,
    pub reqd: bool,
    pub unique: bool,
    pub read_only: bool,
    pub hidden: bool,
    pub allow_on_submit: bool,
    pub is_virtual: bool,
    pub is_custom_overlay: bool,
    #[serde(default)]
    pub permlevel: u32,
    pub fetch_from: Option<FetchFromRule>,
    pub depends_on: Option<SafeExpr>,
    pub mandatory_depends_on: Option<SafeExpr>,
    pub read_only_depends_on: Option<SafeExpr>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiColumnSchema {
    pub id: String,
    pub fields: Vec<UiFieldSchema>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiSectionSchema {
    pub id: String,
    pub label_id: String,
    pub glossary_key: Option<String>,
    pub depends_on: Option<SafeExpr>,
    pub hidden: bool,
    pub columns: Vec<UiColumnSchema>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiTabSchema {
    pub id: String,
    pub label_id: String,
    pub depends_on: Option<SafeExpr>,
    pub hidden: bool,
    pub sections: Vec<UiSectionSchema>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiListColumn {
    pub fieldname: String,
    pub label_id: String,
    pub fieldtype: FieldType,
    pub glossary_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiDoctypeSchema {
    pub slug: String,
    pub name: String,
    pub label_id: String,
    pub module: String,
    pub area_nav: AreaNav,
    pub kind: EntityKind,
    pub autoname: AutonameRule,
    pub tree_parent_field: Option<String>,
    pub title_field: Option<String>,
    pub search_fields: Vec<String>,
    pub summary_hint_id: String,
    pub glossary_key: Option<String>,
    pub list_columns: Vec<UiListColumn>,
    pub standard_filters: Vec<UiListColumn>,
    pub tabs: Vec<UiTabSchema>,
}

fn to_ui_field(field: &FieldSpec, registry: &MetadataRegistry) -> (UiFieldSchema, bool, bool) {
    let mut child_status = None;
    let mut child_schema_slug = None;
    let mut inc = false;
    let mut def = false;

    if field.fieldtype.is_child_table() {
        if let Some(ref child_name) = field.options.child_doctype {
            if let Some(child_spec) = registry.get_by_name(child_name) {
                child_status = Some("included".to_owned());
                child_schema_slug = Some(child_spec.slug.clone());
                inc = true;
            } else {
                child_status = Some("deferred".to_owned());
                def = true;
            }
        } else {
            child_status = Some("deferred".to_owned());
            def = true;
        }
    }

    (
        UiFieldSchema {
            fieldname: field.fieldname.clone(),
            fieldtype: field.fieldtype,
            widget: field.fieldtype.ui_widget_kind().to_owned(),
            label_id: field.label_id.clone(),
            glossary_key: field.glossary_key.clone(),
            hint_awam: field.hint_awam.clone(),
            show_inline_helper: field.show_inline_helper,
            options: field.options.clone(),
            child_status,
            child_schema_slug,
            default_value: field.default_value.clone(),
            reqd: field.reqd,
            unique: field.unique,
            read_only: field.read_only,
            hidden: field.hidden,
            allow_on_submit: field.allow_on_submit,
            is_virtual: field.is_virtual,
            is_custom_overlay: field.is_custom_overlay,
            permlevel: field.permlevel,
            fetch_from: field.fetch_from.clone(),
            depends_on: field.depends_on.clone(),
            mandatory_depends_on: field.mandatory_depends_on.clone(),
            read_only_depends_on: field.read_only_depends_on.clone(),
        },
        inc,
        def,
    )
}

pub fn build_ui_schema(
    spec: &DoctypeSpec,
    registry: &MetadataRegistry,
) -> (UiDoctypeSchema, usize, usize) {
    let mut tabs: Vec<UiTabSchema> = Vec::new();
    let mut child_inc = 0usize;
    let mut child_def = 0usize;

    let ensure_tab = |tabs: &mut Vec<UiTabSchema>| -> usize {
        if tabs.is_empty() {
            tabs.push(UiTabSchema {
                id: "tab_utama".to_owned(),
                label_id: "Informasi Utama".to_owned(),
                depends_on: None,
                hidden: false,
                sections: Vec::new(),
            });
        }
        tabs.len() - 1
    };

    let ensure_section = |tab: &mut UiTabSchema| -> usize {
        if tab.sections.is_empty() {
            tab.sections.push(UiSectionSchema {
                id: "sec_utama".to_owned(),
                label_id: String::new(),
                glossary_key: None,
                depends_on: None,
                hidden: false,
                columns: vec![UiColumnSchema {
                    id: "col_0".to_owned(),
                    fields: Vec::new(),
                }],
            });
        }
        tab.sections.len() - 1
    };

    for field in &spec.fields {
        match field.fieldtype {
            FieldType::TabBreak => {
                tabs.push(UiTabSchema {
                    id: field.fieldname.clone(),
                    label_id: field.label_id.clone(),
                    depends_on: field.depends_on.clone(),
                    hidden: field.hidden,
                    sections: Vec::new(),
                });
            }
            FieldType::SectionBreak => {
                let ti = ensure_tab(&mut tabs);
                tabs[ti].sections.push(UiSectionSchema {
                    id: field.fieldname.clone(),
                    label_id: if field.label_id == "Bagian" {
                        String::new()
                    } else {
                        field.label_id.clone()
                    },
                    glossary_key: field.glossary_key.clone(),
                    depends_on: field.depends_on.clone(),
                    hidden: field.hidden,
                    columns: vec![UiColumnSchema {
                        id: format!("{}_col_0", field.fieldname),
                        fields: Vec::new(),
                    }],
                });
            }
            FieldType::ColumnBreak => {
                let ti = ensure_tab(&mut tabs);
                let si = ensure_section(&mut tabs[ti]);
                let next_idx = tabs[ti].sections[si].columns.len();
                tabs[ti].sections[si].columns.push(UiColumnSchema {
                    id: format!("{}_col_{next_idx}", field.fieldname),
                    fields: Vec::new(),
                });
            }
            _ => {
                let ti = ensure_tab(&mut tabs);
                let si = ensure_section(&mut tabs[ti]);
                let ci = tabs[ti].sections[si].columns.len() - 1;
                let (ui_field, inc, def) = to_ui_field(field, registry);
                if inc {
                    child_inc += 1;
                }
                if def {
                    child_def += 1;
                }
                tabs[ti].sections[si].columns[ci].fields.push(ui_field);
            }
        }
    }

    let mut list_columns: Vec<UiListColumn> = spec
        .fields
        .iter()
        .filter(|f| {
            f.in_list_view
                && !f.fieldtype.is_layout_only()
                && !f.fieldtype.is_child_table()
                && !f.is_virtual
        })
        .take(6)
        .map(|f| UiListColumn {
            fieldname: f.fieldname.clone(),
            label_id: f.label_id.clone(),
            fieldtype: f.fieldtype,
            glossary_key: f.glossary_key.clone(),
        })
        .collect();

    if list_columns.is_empty() {
        list_columns = spec
            .fields
            .iter()
            .filter(|f| {
                !f.fieldtype.is_layout_only() && !f.fieldtype.is_child_table() && !f.is_virtual
            })
            .take(4)
            .map(|f| UiListColumn {
                fieldname: f.fieldname.clone(),
                label_id: f.label_id.clone(),
                fieldtype: f.fieldtype,
                glossary_key: f.glossary_key.clone(),
            })
            .collect();
    }

    let standard_filters: Vec<UiListColumn> = spec
        .fields
        .iter()
        .filter(|f| {
            f.in_standard_filter
                && !f.fieldtype.is_layout_only()
                && !f.fieldtype.is_child_table()
                && !f.is_virtual
        })
        .map(|f| UiListColumn {
            fieldname: f.fieldname.clone(),
            label_id: f.label_id.clone(),
            fieldtype: f.fieldtype,
            glossary_key: f.glossary_key.clone(),
        })
        .collect();

    (
        UiDoctypeSchema {
            slug: spec.slug.clone(),
            name: spec.name.clone(),
            label_id: spec.label_id.clone(),
            module: spec.module.clone(),
            area_nav: spec.area_nav,
            kind: spec.kind,
            autoname: spec.autoname.clone(),
            tree_parent_field: spec.tree_parent_field.clone(),
            title_field: spec.title_field.clone(),
            search_fields: spec.search_fields.clone(),
            summary_hint_id: spec.summary_hint_id.clone(),
            glossary_key: spec.glossary_key.clone(),
            list_columns,
            standard_filters,
            tabs,
        },
        child_inc,
        child_def,
    )
}

pub fn build_manifest_entries(registry: &MetadataRegistry) -> Vec<UiManifestEntry> {
    registry
        .doctypes()
        .map(|spec| UiManifestEntry {
            slug: spec.slug.clone(),
            name: spec.name.clone(),
            label_id: spec.label_id.clone(),
            module: spec.module.clone(),
            area_nav: spec.area_nav,
            kind: spec.kind,
            field_count: spec.fields.len(),
            summary_hint_id: spec.summary_hint_id.clone(),
            glossary_key: spec.glossary_key.clone(),
        })
        .collect()
}

/// Applies `permlevel` read/write projections onto a `UiDoctypeSchema` and computes a strong SHA-256 ETag.
pub fn project_ui_schema_with_permlevel(
    schema: &mut UiDoctypeSchema,
    max_readable_permlevel: u32,
    max_writable_permlevel: u32,
) {
    for tab in &mut schema.tabs {
        for sec in &mut tab.sections {
            for col in &mut sec.columns {
                col.fields.retain(|f| f.permlevel <= max_readable_permlevel);
                for f in &mut col.fields {
                    if f.permlevel > max_writable_permlevel {
                        f.read_only = true;
                    }
                }
            }
        }
    }
    let readable_names: std::collections::HashSet<&str> = schema
        .tabs
        .iter()
        .flat_map(|t| t.sections.iter())
        .flat_map(|s| s.columns.iter())
        .flat_map(|c| c.fields.iter())
        .map(|f| f.fieldname.as_str())
        .collect();
    schema
        .list_columns
        .retain(|c| readable_names.contains(c.fieldname.as_str()));
    schema
        .standard_filters
        .retain(|c| readable_names.contains(c.fieldname.as_str()));
}

pub fn compute_schema_etag(schema: &UiDoctypeSchema) -> String {
    let bytes = serde_json::to_vec(schema).unwrap_or_default();
    let digest = Sha256::digest(&bytes);
    let mut hex = String::with_capacity(34);
    hex.push('"');
    for b in &digest[..16] {
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
    }
    hex.push('"');
    hex
}
