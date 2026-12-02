use std::collections::HashSet;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use countimo_metadata::{
    DocPermSpec, DoctypeSpec, EntityKind, FieldSpec, FieldType, MetadataRegistry, UiDoctypeSchema,
    build_manifest_entries, build_ui_schema, compute_schema_etag, project_ui_schema_with_permlevel,
};
use countimo_rbac::{AuthorizedTx, RlsCompiler, UserPermissionScope};
use countimo_types::{AuthPrincipal, DoctypeSlug, KillSwitchState, PermissionAction};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, QueryBuilder, Row, Transaction};

use crate::AppState;
use crate::auth_routes::ApiV1Principal;
use crate::error::ServerError;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/boot", get(http_get_boot))
        .route("/api/v1/meta/doctypes/{slug}", get(http_get_meta_doctype))
        .route("/api/v1/docs/{slug}/link-search", get(http_link_search))
}

#[derive(Debug, Deserialize)]
pub struct LinkSearchQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

/// Provider interface for the 4 standalone Virtual DocTypes (`Bulk Transaction Log`, `RQ Job`,
/// `RQ Worker`, `Recorder`).
pub trait VirtualDocProvider: Send + Sync {
    fn list_virtual(&self, spec: &DoctypeSpec, q: Option<&str>) -> Vec<Value>;
    fn get_virtual(&self, spec: &DoctypeSpec, name: &str) -> Option<Value>;
}

#[derive(Debug, Default, Clone)]
pub struct LiveVirtualDocProvider;

impl VirtualDocProvider for LiveVirtualDocProvider {
    fn list_virtual(&self, spec: &DoctypeSpec, q: Option<&str>) -> Vec<Value> {
        let now = chrono::Utc::now().to_rfc3339();
        let items = match spec.slug.as_str() {
            "rq_worker" => vec![json!({
                "name": "countimo-worker:main",
                "worker_name": "countimo-worker:main",
                "status": "idle",
                "queue": "default",
                "last_heartbeat": now,
                "pid": std::process::id(),
            })],
            "rq_job" => vec![json!({
                "name": "job-health-check",
                "job_name": "Pemeliharaan Indeks Metadata",
                "status": "finished",
                "queue": "default",
                "enqueued_at": now,
            })],
            "recorder" => vec![json!({
                "name": "rec-server-status",
                "path": "/api/v1/boot",
                "method": "GET",
                "duration": 1,
                "time": now,
            })],
            "bulk_transaction_log" => vec![json!({
                "name": "BTL-SYSTEM-001",
                "date": chrono::Utc::now().date_naive().to_string(),
                "status": "Completed",
                "succeeded": 0,
                "failed": 0,
            })],
            _ => Vec::new(),
        };

        let q_low = q.map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
        match q_low {
            Some(pat) => items
                .into_iter()
                .filter(|item| item.to_string().to_lowercase().contains(&pat))
                .collect(),
            None => items,
        }
    }

    fn get_virtual(&self, spec: &DoctypeSpec, name: &str) -> Option<Value> {
        self.list_virtual(spec, None)
            .into_iter()
            .find(|item| item.get("name").and_then(Value::as_str) == Some(name))
    }
}

/// Effective RBAC permissions for a `DoctypeSpec` (Custom DocPerm overrides DocPerm when present).
#[derive(Debug, Clone)]
pub struct EffectivePermSummary {
    pub allowed_read: bool,
    pub allowed_write: bool,
    pub allowed_create: bool,
    pub allowed_delete: bool,
    pub allowed_submit: bool,
    pub if_owner_only: bool,
    pub max_readable_permlevel: u32,
    pub max_writable_permlevel: u32,
}

impl EffectivePermSummary {
    pub fn allow_all() -> Self {
        Self {
            allowed_read: true,
            allowed_write: true,
            allowed_create: true,
            allowed_delete: true,
            allowed_submit: true,
            if_owner_only: false,
            max_readable_permlevel: u32::MAX,
            max_writable_permlevel: u32::MAX,
        }
    }

    pub fn can_perform(&self, action: PermissionAction) -> bool {
        match action {
            PermissionAction::Read | PermissionAction::Select => self.allowed_read,
            PermissionAction::Write => self.allowed_write,
            PermissionAction::Create => self.allowed_create,
            PermissionAction::Delete => self.allowed_delete,
            PermissionAction::Submit | PermissionAction::Cancel | PermissionAction::Amend => {
                self.allowed_submit
            }
            _ => self.allowed_read,
        }
    }
}

pub struct BootService;

impl BootService {
    pub async fn load_blocked_modules(
        pool: &PgPool,
        principal: &AuthPrincipal,
    ) -> Result<HashSet<String>, ServerError> {
        if principal.tier.is_admin_server() {
            return Ok(HashSet::new());
        }
        let Some(ref profile) = principal.module_profile else {
            return Ok(HashSet::new());
        };
        let profile = profile.trim();
        if profile.is_empty() {
            return Ok(HashSet::new());
        }
        let rows = sqlx::query(
            r#"SELECT "module" FROM "doc_block_module" WHERE "parenttype" = 'Module Profile' AND "parent" = $1"#,
        )
        .bind(profile)
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        Ok(rows
            .into_iter()
            .filter_map(|r| r.try_get::<Option<String>, _>("module").ok().flatten())
            .filter(|m| !m.trim().is_empty())
            .collect())
    }

    pub async fn load_custom_docperms(
        pool: &PgPool,
        doctype_name: &str,
    ) -> Vec<DocPermSpec> {
        let rows = sqlx::query(
            r#"SELECT "role", "permlevel", "if_owner", "read", "write", "create", "delete",
                      "submit", "cancel", "amend", "report", "export", "import", "print",
                      "email", "select", "share"
               FROM "doc_custom_docperm"
               WHERE "parent" = $1"#,
        )
        .bind(doctype_name)
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        rows.into_iter()
            .filter_map(|r| {
                let role: Option<String> = r.try_get("role").ok().flatten();
                let role = role?;
                Some(DocPermSpec {
                    role,
                    permlevel: r.try_get::<i64, _>("permlevel").unwrap_or(0).max(0) as u32,
                    if_owner: r.try_get::<bool, _>("if_owner").unwrap_or(false),
                    read: r.try_get::<bool, _>("read").unwrap_or(false),
                    write: r.try_get::<bool, _>("write").unwrap_or(false),
                    create: r.try_get::<bool, _>("create").unwrap_or(false),
                    delete: r.try_get::<bool, _>("delete").unwrap_or(false),
                    submit: r.try_get::<bool, _>("submit").unwrap_or(false),
                    cancel: r.try_get::<bool, _>("cancel").unwrap_or(false),
                    amend: r.try_get::<bool, _>("amend").unwrap_or(false),
                    report: r.try_get::<bool, _>("report").unwrap_or(false),
                    export: r.try_get::<bool, _>("export").unwrap_or(false),
                    import: r.try_get::<bool, _>("import").unwrap_or(false),
                    print: r.try_get::<bool, _>("print").unwrap_or(false),
                    email: r.try_get::<bool, _>("email").unwrap_or(false),
                    select: r.try_get::<bool, _>("select").unwrap_or(false),
                    share: r.try_get::<bool, _>("share").unwrap_or(false),
                })
            })
            .collect()
    }

    pub fn evaluate_perms_for_spec(
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        custom_overrides: &[DocPermSpec],
        blocked_modules: &HashSet<String>,
    ) -> EffectivePermSummary {
        if principal.tier.is_admin_server() {
            return EffectivePermSummary::allow_all();
        }
        if blocked_modules.contains(&spec.module) {
            return EffectivePermSummary {
                allowed_read: false,
                allowed_write: false,
                allowed_create: false,
                allowed_delete: false,
                allowed_submit: false,
                if_owner_only: true,
                max_readable_permlevel: 0,
                max_writable_permlevel: 0,
            };
        }

        // Decision 2C: Custom DocPerm fully overrides DocPerm when >= 1 override exists for this DocType.
        let rules = if !custom_overrides.is_empty() {
            custom_overrides
        } else {
            &spec.permissions
        };

        let mut summary = EffectivePermSummary {
            allowed_read: false,
            allowed_write: false,
            allowed_create: false,
            allowed_delete: false,
            allowed_submit: false,
            if_owner_only: true,
            max_readable_permlevel: 0,
            max_writable_permlevel: 0,
        };

        let mut matched_lvl0 = false;
        for perm in rules {
            let holds_role = perm.role == "All" || principal.roles.iter().any(|r| r == &perm.role);
            if !holds_role {
                continue;
            }
            if perm.permlevel == 0 {
                if perm.read || perm.select {
                    summary.allowed_read = true;
                    matched_lvl0 = true;
                    if !perm.if_owner {
                        summary.if_owner_only = false;
                    }
                }
                if perm.write {
                    summary.allowed_write = true;
                }
                if perm.create {
                    summary.allowed_create = true;
                }
                if perm.delete {
                    summary.allowed_delete = true;
                }
                if perm.submit {
                    summary.allowed_submit = true;
                }
            } else {
                if perm.read && perm.permlevel > summary.max_readable_permlevel {
                    summary.max_readable_permlevel = perm.permlevel;
                }
                if perm.write && perm.permlevel > summary.max_writable_permlevel {
                    summary.max_writable_permlevel = perm.permlevel;
                }
            }
        }

        if !matched_lvl0 {
            summary.if_owner_only = false;
        }
        summary
    }

    pub async fn load_user_permission_scopes(
        tx: &mut Transaction<'_, Postgres>,
        principal: &AuthPrincipal,
    ) -> Vec<UserPermissionScope> {
        if principal.tier.is_admin_server() {
            return Vec::new();
        }
        let rows = sqlx::query(
            r#"SELECT "allow", "for_value", "applicable_for", "apply_to_all_doctypes", "hide_descendants"
               FROM "doc_user_permission"
               WHERE "user" = $1"#,
        )
        .bind(&principal.user_id)
        .fetch_all(&mut **tx)
        .await
        .unwrap_or_default();

        let mut grouped: std::collections::BTreeMap<(String, Option<String>, bool), Vec<String>> =
            std::collections::BTreeMap::new();
        for row in rows {
            let allow: Option<String> = row.try_get("allow").ok().flatten();
            let for_val: Option<String> = row.try_get("for_value").ok().flatten();
            let apply_all: bool = row.try_get::<bool, _>("apply_to_all_doctypes").unwrap_or(true);
            let applicable_for: Option<String> = if apply_all {
                None
            } else {
                row.try_get("applicable_for").ok().flatten().filter(|s: &String| !s.is_empty())
            };
            let hide_desc: bool = row.try_get::<bool, _>("hide_descendants").unwrap_or(false);
            if let (Some(a), Some(v)) = (allow, for_val) {
                grouped
                    .entry((a, applicable_for, hide_desc))
                    .or_default()
                    .push(v);
            }
        }

        grouped
            .into_iter()
            .map(|((allow_doctype, applicable_for, hide_descendants), for_values)| {
                UserPermissionScope {
                    allow_doctype,
                    for_values,
                    applicable_for,
                    hide_descendants,
                }
            })
            .collect()
    }

    pub async fn build_boot_payload(
        pool: &PgPool,
        registry: &MetadataRegistry,
        principal: &AuthPrincipal,
        kill_switch: KillSwitchState,
    ) -> Result<Value, ServerError> {
        let blocked_modules = Self::load_blocked_modules(pool, principal).await?;

        let mut allowed_doctype_names: HashSet<String> = HashSet::new();
        for spec in registry.doctypes() {
            let custom = if principal.tier.is_admin_server() {
                Vec::new()
            } else {
                Self::load_custom_docperms(pool, &spec.name).await
            };
            let perm = Self::evaluate_perms_for_spec(principal, spec, &custom, &blocked_modules);
            if perm.allowed_read || spec.kind == EntityKind::ChildTable && !blocked_modules.contains(&spec.module) {
                allowed_doctype_names.insert(spec.name.clone());
            }
        }

        let manifest: Vec<_> = build_manifest_entries(registry)
            .into_iter()
            .filter(|m| allowed_doctype_names.contains(&m.name))
            .collect();

        let mut allowed_modules_set: HashSet<String> = HashSet::new();
        for m in &manifest {
            allowed_modules_set.insert(m.module.clone());
        }
        let mut allowed_modules: Vec<String> = allowed_modules_set.into_iter().collect();
        allowed_modules.sort();

        let sidebars: Vec<_> = registry
            .sidebars()
            .iter()
            .filter(|sb| !blocked_modules.contains(&sb.module))
            .cloned()
            .collect();

        let workspaces: Vec<_> = registry
            .workspaces()
            .iter()
            .filter(|ws| !blocked_modules.contains(&ws.module))
            .cloned()
            .collect();

        Ok(json!({
            "principal": principal,
            "manifest": manifest,
            "glossary": registry.glossary_file().terms,
            "sidebars": sidebars,
            "workspaces": workspaces,
            "allowed_modules": allowed_modules,
            "kill_switch": kill_switch,
        }))
    }

    pub async fn build_merged_ui_schema(
        pool: &PgPool,
        registry: &MetadataRegistry,
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
    ) -> Result<(UiDoctypeSchema, String), ServerError> {
        let blocked = Self::load_blocked_modules(pool, principal).await?;
        let custom = if principal.tier.is_admin_server() {
            Vec::new()
        } else {
            Self::load_custom_docperms(pool, &spec.name).await
        };
        let perm = Self::evaluate_perms_for_spec(principal, spec, &custom, &blocked);
        if !perm.allowed_read && spec.kind != EntityKind::ChildTable {
            return Err(ServerError::Forbidden(format!(
                "akses baca metadata '{}' ditolak untuk peran Anda",
                spec.label_id
            )));
        }

        let mut merged = spec.clone();

        // Merge runtime `meta_custom_field` overlays
        let cf_rows = sqlx::query(
            r#"SELECT "fieldname", "fieldtype", "label_id", "options" FROM "meta_custom_field" WHERE "dt" = $1 ORDER BY "created_at" ASC, "name" ASC"#,
        )
        .bind(&spec.name)
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        for row in cf_rows {
            let fieldname: String = row.get("fieldname");
            let ft_str: String = row.get("fieldtype");
            let label_id: String = row.get("label_id");
            let opts_val: Value = row.get("options");
            if let Ok(fieldtype) = serde_json::from_value::<FieldType>(Value::String(ft_str))
                && !merged.fields.iter().any(|f| f.fieldname == fieldname)
            {
                let mut fspec = FieldSpec {
                    fieldname,
                    fieldtype,
                    label_id,
                    glossary_key: None,
                    hint_awam: None,
                    show_inline_helper: false,
                    options: serde_json::from_value(opts_val).unwrap_or_default(),
                    default_value: None,
                    reqd: false,
                    unique: false,
                    read_only: false,
                    hidden: false,
                    allow_on_submit: false,
                    in_list_view: false,
                    in_standard_filter: false,
                    is_virtual: false,
                    is_custom_overlay: true,
                    permlevel: 0,
                    fetch_from: None,
                    depends_on: None,
                    mandatory_depends_on: None,
                    read_only_depends_on: None,
                };
                if let Some(obj) = row.get::<Value, _>("options").as_object() {
                    if let Some(r) = obj.get("reqd").and_then(Value::as_bool) {
                        fspec.reqd = r;
                    }
                    if let Some(ro) = obj.get("read_only").and_then(Value::as_bool) {
                        fspec.read_only = ro;
                    }
                    if let Some(pl) = obj.get("permlevel").and_then(Value::as_u64) {
                        fspec.permlevel = pl as u32;
                    }
                }
                merged.fields.push(fspec);
            }
        }

        // Merge runtime `meta_property_setter` overrides
        let ps_rows = sqlx::query(
            r#"SELECT "field_name", "property", "value" FROM "meta_property_setter" WHERE "doc_type" = $1 ORDER BY "created_at" ASC, "name" ASC"#,
        )
        .bind(&spec.name)
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        for row in ps_rows {
            let field_name: Option<String> = row.get("field_name");
            let property: String = row.get("property");
            let val: Option<String> = row.get("value");
            let Some(fname) = field_name else {
                continue;
            };
            let Some(target_field) = merged.fields.iter_mut().find(|f| f.fieldname == fname) else {
                continue;
            };
            let raw_val = val.as_deref().unwrap_or("");
            let as_bool = raw_val == "1" || raw_val.eq_ignore_ascii_case("true");
            match property.as_str() {
                "hidden" => target_field.hidden = as_bool,
                "read_only" => target_field.read_only = as_bool,
                "reqd" => target_field.reqd = as_bool,
                "allow_on_submit" => target_field.allow_on_submit = as_bool,
                "in_list_view" => target_field.in_list_view = as_bool,
                "in_standard_filter" => target_field.in_standard_filter = as_bool,
                "label_id" | "label" if !raw_val.is_empty() => {
                    target_field.label_id = raw_val.to_owned();
                }
                "default" | "default_value" => {
                    target_field.default_value = val.clone();
                }
                "permlevel" => {
                    if let Ok(pl) = raw_val.parse::<u32>() {
                        target_field.permlevel = pl;
                    }
                }
                _ => {}
            }
        }

        let (mut ui_schema, _, _) = build_ui_schema(&merged, registry);
        project_ui_schema_with_permlevel(
            &mut ui_schema,
            perm.max_readable_permlevel,
            perm.max_writable_permlevel,
        );
        let etag = compute_schema_etag(&ui_schema);
        Ok((ui_schema, etag))
    }
}

async fn http_get_boot(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let payload = BootService::build_boot_payload(
        &state.pool,
        &state.registry,
        &principal,
        KillSwitchState::default(),
    )
    .await?;
    Ok(Json(payload))
}

async fn http_get_meta_doctype(
    State(state): State<AppState>,
    Path(slug_str): Path<String>,
    headers: HeaderMap,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Response, ServerError> {
    let slug = DoctypeSlug::parse(&slug_str).map_err(|e| ServerError::NotFound(e.to_string()))?;
    let spec = state
        .registry
        .get(slug.as_str())
        .ok_or_else(|| ServerError::NotFound(format!("DocType '{slug_str}' tidak ditemukan")))?;

    let (ui_schema, etag) =
        BootService::build_merged_ui_schema(&state.pool, &state.registry, &principal, spec).await?;

    if let Some(inm) = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
    {
        let normalized = inm.trim().strip_prefix("W/").unwrap_or(inm.trim());
        if normalized == etag || inm.trim() == "*" {
            let mut resp_headers = HeaderMap::new();
            if let Ok(val) = HeaderValue::from_str(&etag) {
                resp_headers.insert(header::ETAG, val);
            }
            return Ok((StatusCode::NOT_MODIFIED, resp_headers).into_response());
        }
    }

    let mut resp_headers = HeaderMap::new();
    if let Ok(val) = HeaderValue::from_str(&etag) {
        resp_headers.insert(header::ETAG, val);
    }
    resp_headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, must-revalidate"),
    );

    Ok((StatusCode::OK, resp_headers, Json(ui_schema)).into_response())
}

async fn http_link_search(
    State(state): State<AppState>,
    Path(slug_str): Path<String>,
    Query(query): Query<LinkSearchQuery>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let slug = DoctypeSlug::parse(&slug_str).map_err(|e| ServerError::NotFound(e.to_string()))?;
    let spec = state
        .registry
        .get(slug.as_str())
        .ok_or_else(|| ServerError::NotFound(format!("DocType '{slug_str}' tidak ditemukan")))?;

    let blocked = BootService::load_blocked_modules(&state.pool, &principal).await?;
    let custom = if principal.tier.is_admin_server() {
        Vec::new()
    } else {
        BootService::load_custom_docperms(&state.pool, &spec.name).await
    };
    let perm = BootService::evaluate_perms_for_spec(&principal, spec, &custom, &blocked);
    if !perm.allowed_read {
        return Err(ServerError::Forbidden(format!(
            "akses pencarian tautan '{}' ditolak",
            spec.label_id
        )));
    }

    if spec.kind == EntityKind::Virtual {
        let provider = LiveVirtualDocProvider;
        let results: Vec<Value> = provider
            .list_virtual(spec, query.q.as_deref())
            .into_iter()
            .filter_map(|v| {
                let name = v.get("name").and_then(Value::as_str)?.to_owned();
                Some(json!({
                    "value": name,
                    "label": name,
                    "description": spec.label_id,
                }))
            })
            .collect();
        return Ok(Json(json!({ "results": results })));
    }

    if spec.kind == EntityKind::Single {
        return Ok(Json(json!({
            "results": [{
                "value": spec.name,
                "label": spec.label_id,
                "description": spec.module,
            }]
        })));
    }

    let mut auth_tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let scopes = BootService::load_user_permission_scopes(auth_tx.tx_mut(), &principal).await;
    let rls = RlsCompiler::compile_where(&principal, spec, perm.if_owner_only, &scopes);

    let table = format!("doc_{}", spec.slug);
    let title_col = spec.title_field.as_deref().filter(|t| {
        spec.fields
            .iter()
            .any(|f| f.fieldname == *t && !f.is_virtual && f.fieldtype.sql_column_type().is_some())
    });
    let select_cols = match title_col {
        Some(tc) => format!("\"name\", CAST(\"{tc}\" AS TEXT) AS \"_title\""),
        None => "\"name\"".to_owned(),
    };

    let limit = query.limit.unwrap_or(20).clamp(1, 50);
    let q_pat = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let mut qb: QueryBuilder<'_, Postgres> =
        QueryBuilder::new(format!("SELECT {select_cols} FROM \"{table}\" WHERE 1=1"));

    if !rls.sql_where_fragment.trim().is_empty() {
        qb.push(" AND (");
        qb.push(&rls.sql_where_fragment);
        qb.push(")");
    }

    if let Some(ref pat) = q_pat {
        if let Some(tc) = title_col {
            qb.push(" AND (\"name\" ILIKE ");
            qb.push_bind(pat.clone());
            qb.push(format!(" OR CAST(\"{tc}\" AS TEXT) ILIKE "));
            qb.push_bind(pat.clone());
            qb.push(")");
        } else {
            qb.push(" AND \"name\" ILIKE ");
            qb.push_bind(pat.clone());
        }
    }

    qb.push(" ORDER BY \"modified\" DESC, \"name\" ASC LIMIT ");
    qb.push_bind(limit);

    let rows = qb.build().fetch_all(&mut **auth_tx.tx_mut()).await?;
    auth_tx.commit().await?;

    let mut results = Vec::with_capacity(rows.len());
    for row in &rows {
        let name: String = row.get("name");
        let label = if title_col.is_some() {
            row.try_get::<Option<String>, _>("_title")
                .ok()
                .flatten()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| name.clone())
        } else {
            name.clone()
        };
        results.push(json!({
            "value": name,
            "label": label,
            "description": spec.label_id,
        }));
    }

    Ok(Json(json!({ "results": results })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use countimo_types::{AiAccountPolicy, UserTier};
    use std::path::Path;

    fn sample_principal(tier: UserTier, roles: Vec<&str>) -> AuthPrincipal {
        AuthPrincipal {
            auth_account_id: "acc-1".to_owned(),
            user_id: "staf@umkm.id".to_owned(),
            username: "staf".to_owned(),
            tier,
            device_id: "dev-1".to_owned(),
            session_id: "sess-1".to_owned(),
            roles: roles.into_iter().map(str::to_owned).collect(),
            module_profile: None,
            allowed_companies: vec!["PT Contoh".to_owned()],
            ai_policy: AiAccountPolicy::default(),
        }
    }

    #[test]
    fn custom_docperm_fully_overrides_default_docperm_and_module_profile_blocks() {
        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let reg = MetadataRegistry::load_from_dir(&specs_dir).expect("load specs");
        let si = reg.get("sales_invoice").expect("sales_invoice");

        let accounts_user = sample_principal(UserTier::Tier3Staff, vec!["Accounts User"]);
        let blocked = HashSet::new();
        let default_perm = BootService::evaluate_perms_for_spec(&accounts_user, si, &[], &blocked);
        assert!(default_perm.allowed_read);

        // Full override excluding Accounts User blocks read
        let override_only_accounts_mgr = vec![DocPermSpec {
            role: "Accounts Manager".to_owned(),
            permlevel: 0,
            read: true,
            write: true,
            ..Default::default()
        }];
        let overridden = BootService::evaluate_perms_for_spec(
            &accounts_user,
            si,
            &override_only_accounts_mgr,
            &blocked,
        );
        assert!(!overridden.allowed_read);

        // Module Profile blocking Accounts denies access even with role
        let mut blocked_acc = HashSet::new();
        blocked_acc.insert("Accounts".to_owned());
        let mod_blocked =
            BootService::evaluate_perms_for_spec(&accounts_user, si, &[], &blocked_acc);
        assert!(!mod_blocked.allowed_read);
    }

    #[test]
    fn virtual_doc_provider_serves_all_four_standalone_virtual_doctypes() {
        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let reg = MetadataRegistry::load_from_dir(&specs_dir).expect("load specs");
        let provider = LiveVirtualDocProvider;
        for slug in ["bulk_transaction_log", "rq_job", "rq_worker", "recorder"] {
            let spec = reg.get(slug).expect(slug);
            let items = provider.list_virtual(spec, None);
            assert!(!items.is_empty(), "{slug} virtual list should not be empty");
            let first_name = items[0]["name"].as_str().expect("virtual doc name");
            assert!(provider.get_virtual(spec, first_name).is_some());
        }
    }
}
