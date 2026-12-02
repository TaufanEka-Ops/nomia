use countimo_metadata::{DoctypeSpec, FieldType};
use countimo_types::AuthPrincipal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::RbacError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserPermissionScope {
    pub allow_doctype: String,
    pub for_values: Vec<String>,
    pub applicable_for: Option<String>,
    pub hide_descendants: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompiledRlsPredicate {
    pub sql_where_fragment: String,
    pub bind_values: Vec<String>,
}

const TREE_DOCTYPES: &[(&str, &str)] = &[
    ("Account", "account"),
    ("Company", "company"),
    ("Cost Center", "cost_center"),
    ("Customer Group", "customer_group"),
    ("Department", "department"),
    ("Employee", "employee"),
    ("Item Group", "item_group"),
    ("Location", "location"),
    ("Quality Procedure", "quality_procedure"),
    ("Sales Person", "sales_person"),
    ("Supplier Group", "supplier_group"),
    ("Task", "task"),
    ("Territory", "territory"),
    ("Warehouse", "warehouse"),
];

fn tree_slug_for(allow_doctype: &str) -> Option<&'static str> {
    TREE_DOCTYPES
        .iter()
        .find(|(name, _)| *name == allow_doctype)
        .map(|(_, slug)| *slug)
}

fn target_columns_for_scope(spec: &DoctypeSpec, allow_doctype: &str) -> Vec<String> {
    if spec.name == allow_doctype {
        return vec!["name".to_owned()];
    }

    let mut cols = Vec::new();
    for field in &spec.fields {
        if field.is_virtual || field.fieldtype.sql_column_type().is_none() {
            continue;
        }
        if field.fieldtype == FieldType::Link
            && field.options.link_target.as_deref() == Some(allow_doctype)
            && !cols.contains(&field.fieldname)
        {
            cols.push(field.fieldname.clone());
        }
    }

    if cols.is_empty() {
        let fallback = match allow_doctype {
            "Company" => Some("company"),
            "Branch" => Some("branch"),
            "Warehouse" => Some("warehouse"),
            "Cost Center" => Some("cost_center"),
            "Territory" => Some("territory"),
            "Customer" => Some("customer"),
            "Supplier" => Some("supplier"),
            _ => None,
        };
        if let Some(col_name) = fallback
            && spec
                .fields
                .iter()
                .any(|f| !f.is_virtual && f.fieldname == col_name)
        {
            cols.push(col_name.to_owned());
        }
    }

    cols
}

/// Compiles parameterized `WHERE` clauses (`User Permission`, `lft..rgt` tree expansion, `if_owner`)
/// and field-level `permlevel` redaction/write-blocking (`S1A-2`).
#[derive(Debug, Default, Clone)]
pub struct RlsCompiler;

impl RlsCompiler {
    pub fn compile_where(
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        if_owner_only: bool,
        scopes: &[UserPermissionScope],
    ) -> CompiledRlsPredicate {
        Self::compile_where_with_offset(principal, spec, if_owner_only, scopes, 1)
    }

    pub fn compile_where_with_offset(
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        if_owner_only: bool,
        scopes: &[UserPermissionScope],
        start_param_index: usize,
    ) -> CompiledRlsPredicate {
        // Decision 2A: Tier 0 bypasses all User Permission & if_owner filters.
        if principal.tier.is_admin_server() {
            return CompiledRlsPredicate::default();
        }

        let mut clauses: Vec<String> = Vec::new();
        let mut bind_values: Vec<String> = Vec::new();
        let mut param_idx = start_param_index.max(1);

        if if_owner_only {
            clauses.push(format!("\"owner\" = ${param_idx}"));
            bind_values.push(principal.user_id.clone());
            param_idx += 1;
        }

        for scope in scopes {
            if let Some(ref target_dt) = scope.applicable_for
                && !target_dt.is_empty()
                && target_dt != &spec.name
            {
                continue;
            }

            let target_cols = target_columns_for_scope(spec, &scope.allow_doctype);
            if target_cols.is_empty() {
                continue;
            }

            if scope.for_values.is_empty() {
                clauses.push("1 = 0".to_owned());
                continue;
            }

            let tree_slug = if !scope.hide_descendants {
                tree_slug_for(&scope.allow_doctype)
            } else {
                None
            };

            let mut placeholders = Vec::with_capacity(scope.for_values.len());
            for val in &scope.for_values {
                placeholders.push(format!("${param_idx}"));
                bind_values.push(val.clone());
                param_idx += 1;
            }
            let in_list = placeholders.join(", ");

            let mut col_exprs = Vec::with_capacity(target_cols.len());
            for col in target_cols {
                if let Some(slug) = tree_slug {
                    col_exprs.push(format!(
                        "\"{col}\" IN (SELECT t.\"name\" FROM \"doc_{slug}\" t INNER JOIN \"doc_{slug}\" p ON t.\"lft\" >= p.\"lft\" AND t.\"rgt\" <= p.\"rgt\" WHERE p.\"name\" IN ({in_list}))"
                    ));
                } else {
                    col_exprs.push(format!("\"{col}\" IN ({in_list})"));
                }
            }

            if col_exprs.len() == 1 {
                clauses.push(col_exprs.into_iter().next().unwrap());
            } else {
                clauses.push(format!("({})", col_exprs.join(" OR ")));
            }
        }

        CompiledRlsPredicate {
            sql_where_fragment: clauses.join(" AND "),
            bind_values,
        }
    }

    /// Removes fields whose `permlevel` exceeds `max_readable_permlevel` from read JSON payloads.
    pub fn redact_document_fields(
        doc: &mut Map<String, Value>,
        spec: &DoctypeSpec,
        max_readable_permlevel: u32,
    ) {
        if max_readable_permlevel == u32::MAX {
            return;
        }
        for field in &spec.fields {
            if field.permlevel > max_readable_permlevel {
                doc.remove(&field.fieldname);
            }
        }
    }

    /// Rejects write payloads that mutate fields above `max_writable_permlevel`.
    pub fn check_writable_fields(
        payload: &Map<String, Value>,
        spec: &DoctypeSpec,
        max_writable_permlevel: u32,
    ) -> Result<(), RbacError> {
        if max_writable_permlevel == u32::MAX {
            return Ok(());
        }
        for field in &spec.fields {
            if field.permlevel > max_writable_permlevel && payload.contains_key(&field.fieldname) {
                return Err(RbacError::Forbidden(format!(
                    "kolom '{}' (permlevel {}) terkunci untuk peran Anda (maks permlevel {})",
                    field.fieldname, field.permlevel, max_writable_permlevel
                )));
            }
        }
        Ok(())
    }
}
