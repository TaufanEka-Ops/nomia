use countimo_metadata::{DoctypeSpec, FieldType};
use countimo_types::AuthPrincipal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sqlx::{Postgres, QueryBuilder};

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

/// Structured RLS filter clause compiled by [`RlsCompiler`] and bound safely via [`QueryBuilder`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RlsClause {
    OwnerEquals(String),
    AlwaysFalse,
    ScopeColumnIn {
        columns: Vec<String>,
        tree_slug: Option<String>,
        values: Vec<String>,
    },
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
    /// Compiles structured RLS clauses (`if_owner_only` + applicable `UserPermissionScope`s).
    /// Decision 2A: Tier 0 bypasses all `User Permission` and `if_owner` filters.
    pub fn compile_clauses(
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        if_owner_only: bool,
        scopes: &[UserPermissionScope],
    ) -> Vec<RlsClause> {
        if principal.tier.is_admin_server() {
            return Vec::new();
        }

        let mut clauses = Vec::new();
        if if_owner_only {
            clauses.push(RlsClause::OwnerEquals(principal.user_id.clone()));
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
                clauses.push(RlsClause::AlwaysFalse);
                continue;
            }

            let tree_slug = if !scope.hide_descendants {
                tree_slug_for(&scope.allow_doctype).map(str::to_owned)
            } else {
                None
            };

            clauses.push(RlsClause::ScopeColumnIn {
                columns: target_cols,
                tree_slug,
                values: scope.for_values.clone(),
            });
        }

        clauses
    }

    /// Appends compiled `clauses` directly to `qb` using `QueryBuilder::push_bind`, ensuring
    /// `$1..$N` placeholders never collide with subsequent `ILIKE` / `LIMIT` / `OFFSET` binds.
    /// Returns `true` when at least one clause was appended.
    pub fn push_where_clauses<'a>(
        qb: &mut QueryBuilder<'a, Postgres>,
        clauses: &[RlsClause],
    ) -> bool {
        if clauses.is_empty() {
            return false;
        }
        for (clause_idx, clause) in clauses.iter().enumerate() {
            if clause_idx > 0 {
                qb.push(" AND ");
            }
            match clause {
                RlsClause::OwnerEquals(user_id) => {
                    qb.push("\"owner\" = ");
                    qb.push_bind(user_id.clone());
                }
                RlsClause::AlwaysFalse => {
                    qb.push("1 = 0");
                }
                RlsClause::ScopeColumnIn {
                    columns,
                    tree_slug,
                    values,
                } => {
                    if columns.len() > 1 {
                        qb.push("(");
                    }
                    for (col_idx, col) in columns.iter().enumerate() {
                        if col_idx > 0 {
                            qb.push(" OR ");
                        }
                        if let Some(slug) = tree_slug {
                            qb.push(format!(
                                "\"{col}\" IN (SELECT t.\"name\" FROM \"doc_{slug}\" t INNER JOIN \"doc_{slug}\" p ON t.\"lft\" >= p.\"lft\" AND t.\"rgt\" <= p.\"rgt\" WHERE p.\"name\" IN ("
                            ));
                        } else {
                            qb.push(format!("\"{col}\" IN ("));
                        }
                        for (val_idx, val) in values.iter().enumerate() {
                            if val_idx > 0 {
                                qb.push(", ");
                            }
                            qb.push_bind(val.clone());
                        }
                        if tree_slug.is_some() {
                            qb.push("))");
                        } else {
                            qb.push(")");
                        }
                    }
                    if columns.len() > 1 {
                        qb.push(")");
                    }
                }
            }
        }
        true
    }

    /// Compiles and appends `" AND (<rls>)"` directly onto a `QueryBuilder`.
    pub fn push_and_rls_where<'a>(
        qb: &mut QueryBuilder<'a, Postgres>,
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        if_owner_only: bool,
        scopes: &[UserPermissionScope],
    ) -> bool {
        let clauses = Self::compile_clauses(principal, spec, if_owner_only, scopes);
        if clauses.is_empty() {
            return false;
        }
        qb.push(" AND (");
        Self::push_where_clauses(qb, &clauses);
        qb.push(")");
        true
    }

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
        let rls_clauses = Self::compile_clauses(principal, spec, if_owner_only, scopes);
        if rls_clauses.is_empty() {
            return CompiledRlsPredicate::default();
        }

        let mut sql_clauses: Vec<String> = Vec::with_capacity(rls_clauses.len());
        let mut bind_values: Vec<String> = Vec::new();
        let mut param_idx = start_param_index.max(1);

        for clause in rls_clauses {
            match clause {
                RlsClause::OwnerEquals(user_id) => {
                    sql_clauses.push(format!("\"owner\" = ${param_idx}"));
                    bind_values.push(user_id);
                    param_idx += 1;
                }
                RlsClause::AlwaysFalse => {
                    sql_clauses.push("1 = 0".to_owned());
                }
                RlsClause::ScopeColumnIn {
                    columns,
                    tree_slug,
                    values,
                } => {
                    let mut placeholders = Vec::with_capacity(values.len());
                    for val in values {
                        placeholders.push(format!("${param_idx}"));
                        bind_values.push(val);
                        param_idx += 1;
                    }
                    let in_list = placeholders.join(", ");

                    let mut col_exprs = Vec::with_capacity(columns.len());
                    for col in columns {
                        if let Some(ref slug) = tree_slug {
                            col_exprs.push(format!(
                                "\"{col}\" IN (SELECT t.\"name\" FROM \"doc_{slug}\" t INNER JOIN \"doc_{slug}\" p ON t.\"lft\" >= p.\"lft\" AND t.\"rgt\" <= p.\"rgt\" WHERE p.\"name\" IN ({in_list}))"
                            ));
                        } else {
                            col_exprs.push(format!("\"{col}\" IN ({in_list})"));
                        }
                    }

                    if col_exprs.len() == 1 {
                        sql_clauses.push(col_exprs.into_iter().next().unwrap());
                    } else {
                        sql_clauses.push(format!("({})", col_exprs.join(" OR ")));
                    }
                }
            }
        }

        CompiledRlsPredicate {
            sql_where_fragment: sql_clauses.join(" AND "),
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

#[cfg(test)]
mod tests {
    use super::*;
    use countimo_metadata::{
        AreaNav, AutonameMode, AutonameRule, EntityKind, FieldOptions, FieldSpec,
    };
    use countimo_types::{AiAccountPolicy, UserTier};

    fn test_spec() -> DoctypeSpec {
        DoctypeSpec {
            slug: "stock_entry".to_owned(),
            name: "Stock Entry".to_owned(),
            label_id: "Mutasi Stok".to_owned(),
            module: "Stock".to_owned(),
            area_nav: AreaNav::Persediaan,
            kind: EntityKind::Submittable,
            autoname: AutonameRule {
                mode: AutonameMode::NamingSeries,
                pattern: None,
                field: None,
                series_options: vec![],
            },
            tree_parent_field: None,
            title_field: None,
            search_fields: vec![],
            summary_hint_id: String::new(),
            glossary_key: None,
            is_virtual_doctype: false,
            permissions: vec![],
            fields: vec![
                FieldSpec {
                    fieldname: "company".to_owned(),
                    fieldtype: FieldType::Link,
                    label_id: "Perusahaan".to_owned(),
                    glossary_key: None,
                    hint_awam: None,
                    show_inline_helper: false,
                    options: FieldOptions {
                        link_target: Some("Company".to_owned()),
                        ..Default::default()
                    },
                    default_value: None,
                    reqd: true,
                    unique: false,
                    read_only: false,
                    hidden: false,
                    allow_on_submit: false,
                    in_list_view: false,
                    in_standard_filter: false,
                    is_virtual: false,
                    is_custom_overlay: false,
                    permlevel: 0,
                    fetch_from: None,
                    depends_on: None,
                    mandatory_depends_on: None,
                    read_only_depends_on: None,
                },
                FieldSpec {
                    fieldname: "from_warehouse".to_owned(),
                    fieldtype: FieldType::Link,
                    label_id: "Gudang Asal".to_owned(),
                    glossary_key: None,
                    hint_awam: None,
                    show_inline_helper: false,
                    options: FieldOptions {
                        link_target: Some("Warehouse".to_owned()),
                        ..Default::default()
                    },
                    default_value: None,
                    reqd: false,
                    unique: false,
                    read_only: false,
                    hidden: false,
                    allow_on_submit: false,
                    in_list_view: false,
                    in_standard_filter: false,
                    is_virtual: false,
                    is_custom_overlay: false,
                    permlevel: 0,
                    fetch_from: None,
                    depends_on: None,
                    mandatory_depends_on: None,
                    read_only_depends_on: None,
                },
                FieldSpec {
                    fieldname: "to_warehouse".to_owned(),
                    fieldtype: FieldType::Link,
                    label_id: "Gudang Tujuan".to_owned(),
                    glossary_key: None,
                    hint_awam: None,
                    show_inline_helper: false,
                    options: FieldOptions {
                        link_target: Some("Warehouse".to_owned()),
                        ..Default::default()
                    },
                    default_value: None,
                    reqd: false,
                    unique: false,
                    read_only: false,
                    hidden: false,
                    allow_on_submit: false,
                    in_list_view: false,
                    in_standard_filter: false,
                    is_virtual: false,
                    is_custom_overlay: false,
                    permlevel: 0,
                    fetch_from: None,
                    depends_on: None,
                    mandatory_depends_on: None,
                    read_only_depends_on: None,
                },
            ],
        }
    }

    #[test]
    fn query_builder_binds_multi_clause_rls_plus_search_limit_offset_without_placeholder_collision()
    {
        let principal = AuthPrincipal {
            auth_account_id: "acc-1".to_owned(),
            user_id: "staf@umkm.id".to_owned(),
            username: "staf".to_owned(),
            tier: UserTier::Tier3Staff,
            device_id: "dev-1".to_owned(),
            session_id: "sess-1".to_owned(),
            roles: vec!["Stock User".to_owned()],
            module_profile: None,
            allowed_companies: vec!["PT Demo".to_owned()],
            ai_policy: AiAccountPolicy::default(),
        };
        let spec = test_spec();
        let scopes = vec![
            UserPermissionScope {
                allow_doctype: "Warehouse".to_owned(),
                for_values: vec!["Gudang Pusat".to_owned(), "Gudang Timur".to_owned()],
                applicable_for: Some("Stock Entry".to_owned()),
                hide_descendants: false,
            },
            UserPermissionScope {
                allow_doctype: "Company".to_owned(),
                for_values: vec!["PT Demo".to_owned()],
                applicable_for: None,
                hide_descendants: true,
            },
        ];

        let mut qb: QueryBuilder<'_, Postgres> =
            QueryBuilder::new("SELECT \"name\" FROM \"doc_stock_entry\" WHERE 1=1");
        let appended = RlsCompiler::push_and_rls_where(&mut qb, &principal, &spec, true, &scopes);
        assert!(appended);
        qb.push(" AND \"name\" ILIKE ");
        qb.push_bind("%STE%".to_owned());
        qb.push(" LIMIT ");
        qb.push_bind(25i64);
        qb.push(" OFFSET ");
        qb.push_bind(50i64);

        let sql = qb.sql();
        // owner=$1, Warehouse ($2,$3) on from_warehouse AND ($4,$5) on to_warehouse, Company ($6), ILIKE $7, LIMIT $8, OFFSET $9
        assert!(sql.contains("\"owner\" = $1"), "sql: {sql}");
        assert!(sql.contains("WHERE p.\"name\" IN ($2, $3)"), "sql: {sql}");
        assert!(sql.contains("WHERE p.\"name\" IN ($4, $5)"), "sql: {sql}");
        assert!(sql.contains("\"company\" IN ($6)"), "sql: {sql}");
        assert!(sql.contains("\"name\" ILIKE $7"), "sql: {sql}");
        assert!(sql.contains("LIMIT $8 OFFSET $9"), "sql: {sql}");
    }
}
