use std::collections::{HashMap, HashSet};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use countimo_metadata::{DoctypeSpec, EntityKind};
use countimo_rbac::{AuthorizedTx, PolicyGate, RlsCompiler};
use countimo_types::{DoctypeSlug, PermissionAction};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::{Postgres, QueryBuilder, Row, Transaction};

use crate::AppState;
use crate::auth_routes::ApiV1Principal;
use crate::authz;
use crate::autoname::generate_doc_name;
use crate::crud::insert_physical_row;
use crate::error::ServerError;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/trees/{slug}", get(http_get_tree))
        .route("/api/v1/trees/{slug}/nodes", post(http_insert_node))
        .route("/api/v1/trees/{slug}/move", post(http_move_node))
        .route("/api/v1/trees/{slug}/rebuild", post(http_rebuild_tree))
}

#[derive(Debug, Deserialize)]
pub struct TreeQuery {
    pub parent: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MoveNodeRequest {
    pub name: String,
    pub new_parent: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InsertNodeRequest {
    #[serde(flatten)]
    pub fields: Map<String, Value>,
}

/// Deep module for all 14 Nested-Set Trees (`Account`, `Company`, `Cost Center`,
/// `Customer Group`, `Department`, `Employee`, `Item Group`, `Location`,
/// `Quality Procedure`, `Sales Person`, `Supplier Group`, `Task`, `Territory`, `Warehouse`).
pub struct TreeEngine;

impl TreeEngine {
    pub fn resolve_tree_spec<'a>(
        state: &'a AppState,
        slug_str: &str,
    ) -> Result<(&'a DoctypeSpec, String), ServerError> {
        let slug =
            DoctypeSlug::parse(slug_str).map_err(|e| ServerError::NotFound(e.to_string()))?;
        let spec = state.registry.get(slug.as_str()).ok_or_else(|| {
            ServerError::NotFound(format!("DocType '{slug_str}' tidak ditemukan"))
        })?;
        if spec.kind != EntityKind::Tree {
            return Err(ServerError::Validation(format!(
                "DocType '{}' bukan entitas pohon (Nested-Set Tree)",
                spec.name
            )));
        }
        let parent_col = Self::parent_column(spec);
        Ok((spec, parent_col))
    }

    pub fn parent_column(spec: &DoctypeSpec) -> String {
        spec.tree_parent_field
            .clone()
            .unwrap_or_else(|| format!("parent_{}", spec.slug))
    }

    async fn lock_tree(tx: &mut Transaction<'_, Postgres>, slug: &str) -> Result<(), ServerError> {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
            .bind(format!("tree:{slug}"))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Allocates `(lft, rgt)` for a new tree node under `parent_name` (or as a new root when `None`)
    /// inside an advisory-locked transaction, shifting existing intervals atomically.
    pub async fn insert_node(
        tx: &mut Transaction<'_, Postgres>,
        spec: &DoctypeSpec,
        name: &str,
        parent_name: Option<&str>,
    ) -> Result<(i32, i32), ServerError> {
        if spec.kind != EntityKind::Tree {
            return Err(ServerError::Validation(format!(
                "{} bukan entitas pohon",
                spec.name
            )));
        }
        Self::lock_tree(tx, &spec.slug).await?;

        let table = format!("doc_{}", spec.slug);
        let parent_clean = parent_name.map(str::trim).filter(|s| !s.is_empty());

        if let Some(p) = parent_clean {
            if p == name {
                return Err(ServerError::Validation(
                    "siklus pohon terdeteksi: node tidak boleh menjadi induk dirinya sendiri"
                        .to_owned(),
                ));
            }
            let parent_row = sqlx::query(&format!(
                "SELECT \"lft\", \"rgt\", \"is_group\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
            ))
            .bind(p)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| {
                ServerError::NotFound(format!("induk pohon '{p}' tidak ditemukan pada {}", spec.label_id))
            })?;

            let mut parent_rgt: i32 = parent_row.get("rgt");
            let parent_lft: i32 = parent_row.get("lft");
            let parent_is_group: bool = parent_row.get("is_group");

            if parent_lft == 0 && parent_rgt == 0 {
                Self::rebuild_tree_locked(tx, spec).await?;
                let refreshed = sqlx::query(&format!(
                    "SELECT \"rgt\" FROM \"{table}\" WHERE \"name\" = $1"
                ))
                .bind(p)
                .fetch_one(&mut **tx)
                .await?;
                parent_rgt = refreshed.get("rgt");
            }

            if !parent_is_group {
                sqlx::query(&format!(
                    "UPDATE \"{table}\" SET \"is_group\" = TRUE WHERE \"name\" = $1"
                ))
                .bind(p)
                .execute(&mut **tx)
                .await?;
            }

            sqlx::query(&format!(
                "UPDATE \"{table}\" SET \"rgt\" = \"rgt\" + 2 WHERE \"rgt\" >= $1"
            ))
            .bind(parent_rgt)
            .execute(&mut **tx)
            .await?;

            sqlx::query(&format!(
                "UPDATE \"{table}\" SET \"lft\" = \"lft\" + 2 WHERE \"lft\" > $1"
            ))
            .bind(parent_rgt)
            .execute(&mut **tx)
            .await?;

            Ok((parent_rgt, parent_rgt + 1))
        } else {
            let max_rgt: i32 = sqlx::query(&format!(
                "SELECT COALESCE(MAX(\"rgt\"), 0) FROM \"{table}\""
            ))
            .fetch_one(&mut **tx)
            .await?
            .get(0);
            Ok((max_rgt + 1, max_rgt + 2))
        }
    }

    /// Re-parents `node_name` to `new_parent` with full cycle detection and atomic `lft`/`rgt` rebuild.
    pub async fn move_node(
        tx: &mut Transaction<'_, Postgres>,
        spec: &DoctypeSpec,
        node_name: &str,
        new_parent: Option<&str>,
    ) -> Result<usize, ServerError> {
        if spec.kind != EntityKind::Tree {
            return Err(ServerError::Validation(format!(
                "{} bukan entitas pohon",
                spec.name
            )));
        }
        Self::lock_tree(tx, &spec.slug).await?;

        let table = format!("doc_{}", spec.slug);
        let parent_col = Self::parent_column(spec);
        let clean_parent = new_parent.map(str::trim).filter(|s| !s.is_empty());

        let node_row = sqlx::query(&format!(
            "SELECT \"lft\", \"rgt\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
        ))
        .bind(node_name)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| {
            ServerError::NotFound(format!(
                "node '{}' tidak ditemukan pada {}",
                node_name, spec.label_id
            ))
        })?;
        let node_lft: i32 = node_row.get("lft");
        let node_rgt: i32 = node_row.get("rgt");

        if let Some(p) = clean_parent {
            if p == node_name {
                return Err(ServerError::Validation(
                    "siklus pohon terdeteksi: tidak dapat memindahkan node ke dirinya sendiri"
                        .to_owned(),
                ));
            }
            let target_row = sqlx::query(&format!(
                "SELECT \"lft\", \"rgt\", \"is_group\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
            ))
            .bind(p)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| {
                ServerError::NotFound(format!(
                    "induk tujuan '{p}' tidak ditemukan pada {}",
                    spec.label_id
                ))
            })?;

            let p_lft: i32 = target_row.get("lft");
            let p_rgt: i32 = target_row.get("rgt");
            let p_is_group: bool = target_row.get("is_group");

            if node_lft > 0 && node_rgt > node_lft && p_lft >= node_lft && p_rgt <= node_rgt {
                return Err(ServerError::Validation(format!(
                    "siklus pohon terdeteksi: '{p}' adalah turunan dari '{node_name}'"
                )));
            }

            if !p_is_group {
                sqlx::query(&format!(
                    "UPDATE \"{table}\" SET \"is_group\" = TRUE WHERE \"name\" = $1"
                ))
                .bind(p)
                .execute(&mut **tx)
                .await?;
            }
        }

        sqlx::query(&format!(
            "UPDATE \"{table}\" SET \"{parent_col}\" = $1, \"modified\" = NOW() WHERE \"name\" = $2"
        ))
        .bind(clean_parent)
        .bind(node_name)
        .execute(&mut **tx)
        .await?;

        Self::rebuild_tree_locked(tx, spec).await
    }

    /// Recomputes `lft`/`rgt` across the whole tree under `pg_advisory_xact_lock`, failing on cycles.
    pub async fn rebuild_tree(
        tx: &mut Transaction<'_, Postgres>,
        spec: &DoctypeSpec,
    ) -> Result<usize, ServerError> {
        if spec.kind != EntityKind::Tree {
            return Err(ServerError::Validation(format!(
                "{} bukan entitas pohon",
                spec.name
            )));
        }
        Self::lock_tree(tx, &spec.slug).await?;
        Self::rebuild_tree_locked(tx, spec).await
    }

    async fn rebuild_tree_locked(
        tx: &mut Transaction<'_, Postgres>,
        spec: &DoctypeSpec,
    ) -> Result<usize, ServerError> {
        let table = format!("doc_{}", spec.slug);
        let parent_col = Self::parent_column(spec);

        let rows = sqlx::query(&format!(
            "SELECT \"name\", \"{parent_col}\" FROM \"{table}\" ORDER BY \"name\" ASC FOR UPDATE"
        ))
        .fetch_all(&mut **tx)
        .await?;

        let mut all_names: Vec<String> = Vec::with_capacity(rows.len());
        let mut parent_of: HashMap<String, Option<String>> = HashMap::with_capacity(rows.len());
        for row in &rows {
            let name: String = row.get("name");
            let parent: Option<String> = row
                .get::<Option<String>, _>(parent_col.as_str())
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());
            all_names.push(name.clone());
            parent_of.insert(name, parent);
        }

        let existing: HashSet<&str> = all_names.iter().map(String::as_str).collect();
        let mut children_of: HashMap<Option<String>, Vec<String>> = HashMap::new();

        for name in &all_names {
            let parent_key = parent_of
                .get(name)
                .and_then(|opt| opt.as_ref())
                .filter(|p| existing.contains(p.as_str()))
                .cloned();
            if parent_key.as_deref() == Some(name.as_str()) {
                return Err(ServerError::Validation(format!(
                    "siklus pohon terdeteksi pada '{name}'"
                )));
            }
            children_of
                .entry(parent_key)
                .or_default()
                .push(name.clone());
        }

        // Cycle detection across parent pointers
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum StateMark {
            Visiting,
            Done,
        }
        let mut marks: HashMap<&str, StateMark> = HashMap::with_capacity(all_names.len());
        for start in &all_names {
            if marks.contains_key(start.as_str()) {
                continue;
            }
            let mut chain: Vec<&str> = Vec::new();
            let mut cur: Option<&str> = Some(start.as_str());
            while let Some(node) = cur {
                match marks.get(node) {
                    Some(StateMark::Done) => break,
                    Some(StateMark::Visiting) => {
                        return Err(ServerError::Validation(format!(
                            "siklus pohon terdeteksi melibatkan '{node}'"
                        )));
                    }
                    None => {
                        marks.insert(node, StateMark::Visiting);
                        chain.push(node);
                        cur = parent_of
                            .get(node)
                            .and_then(|o| o.as_deref())
                            .filter(|p| existing.contains(p));
                    }
                }
            }
            for visited in chain {
                marks.insert(visited, StateMark::Done);
            }
        }

        // Iterative DFS to assign contiguous lft/rgt intervals
        let mut names_out: Vec<String> = Vec::with_capacity(all_names.len());
        let mut lfts_out: Vec<i32> = Vec::with_capacity(all_names.len());
        let mut rgts_out: Vec<i32> = Vec::with_capacity(all_names.len());
        let mut counter: i32 = 1;

        enum Frame<'a> {
            Enter(&'a str),
            Exit(&'a str, i32),
        }

        let roots = children_of.get(&None).cloned().unwrap_or_default();
        let mut stack: Vec<Frame<'_>> = Vec::with_capacity(all_names.len() * 2);
        for r in roots.iter().rev() {
            // Leak-free indexing via name slice from `all_names`
            if let Some(pos) = all_names.iter().position(|n| n == r) {
                stack.push(Frame::Enter(all_names[pos].as_str()));
            }
        }

        while let Some(frame) = stack.pop() {
            match frame {
                Frame::Enter(node) => {
                    let lft = counter;
                    counter += 1;
                    stack.push(Frame::Exit(node, lft));
                    if let Some(kids) = children_of.get(&Some(node.to_owned())) {
                        for k in kids.iter().rev() {
                            if let Some(pos) = all_names.iter().position(|n| n == k) {
                                stack.push(Frame::Enter(all_names[pos].as_str()));
                            }
                        }
                    }
                }
                Frame::Exit(node, lft) => {
                    let rgt = counter;
                    counter += 1;
                    names_out.push(node.to_owned());
                    lfts_out.push(lft);
                    rgts_out.push(rgt);
                }
            }
        }

        let count = names_out.len();
        if count > 0 {
            sqlx::query(&format!(
                "UPDATE \"{table}\" AS t SET \"lft\" = v.\"lft\", \"rgt\" = v.\"rgt\" \
                 FROM UNNEST($1::text[], $2::int4[], $3::int4[]) AS v(\"name\", \"lft\", \"rgt\") \
                 WHERE t.\"name\" = v.\"name\""
            ))
            .bind(&names_out)
            .bind(&lfts_out)
            .bind(&rgts_out)
            .execute(&mut **tx)
            .await?;
        }

        Ok(count)
    }
}

async fn http_get_tree(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<TreeQuery>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let (spec, parent_col) = TreeEngine::resolve_tree_spec(&state, &slug)?;
    let perm =
        authz::authorize_doctype_action(&state, &principal, spec, PermissionAction::Read).await?;
    let scopes = authz::load_user_permission_scopes(&state, &principal).await?;

    let mut auth_tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let table = format!("doc_{}", spec.slug);
    let title_col = spec.title_field.as_deref().filter(|t| {
        spec.fields
            .iter()
            .any(|f| f.fieldname == *t && !f.is_virtual && f.fieldtype.sql_column_type().is_some())
    });

    let title_select = title_col
        .map(|tc| format!(", CAST(\"{tc}\" AS TEXT) AS \"_title\""))
        .unwrap_or_default();

    let mut qb: QueryBuilder<'_, Postgres> = QueryBuilder::new(format!(
        "SELECT \"name\", \"{parent_col}\", \"is_group\", \"lft\", \"rgt\"{title_select} FROM \"{table}\" WHERE 1=1"
    ));

    RlsCompiler::push_and_rls_where(&mut qb, &principal, spec, perm.if_owner_only, &scopes);

    if let Some(parent_val) = query
        .parent
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        qb.push(format!(" AND \"{parent_col}\" = "));
        qb.push_bind(parent_val.to_owned());
    }

    qb.push(" ORDER BY \"lft\" ASC, \"name\" ASC");
    let rows = qb.build().fetch_all(&mut **auth_tx.tx_mut()).await?;

    auth_tx.commit().await?;

    let mut nodes = Vec::with_capacity(rows.len());
    for row in &rows {
        let name: String = row.get("name");
        let title: String = if title_col.is_some() {
            row.try_get::<Option<String>, _>("_title")
                .ok()
                .flatten()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| name.clone())
        } else {
            name.clone()
        };
        nodes.push(json!({
            "name": name,
            "title": title,
            "parent": row.get::<Option<String>, _>(parent_col.as_str()),
            "is_group": row.get::<bool, _>("is_group"),
            "lft": row.get::<i32, _>("lft"),
            "rgt": row.get::<i32, _>("rgt"),
        }));
    }

    Ok(Json(json!({
        "doctype": spec.slug,
        "name": spec.name,
        "label_id": spec.label_id,
        "parent_field": parent_col,
        "nodes": nodes,
    })))
}

async fn http_insert_node(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<InsertNodeRequest>,
) -> Result<(StatusCode, Json<Value>), ServerError> {
    let (spec, parent_col) = TreeEngine::resolve_tree_spec(&state, &slug)?;
    let perm =
        authz::authorize_doctype_action(&state, &principal, spec, PermissionAction::Create).await?;

    let mut payload = req.fields;
    RlsCompiler::check_writable_fields(&payload, spec, perm.max_writable_permlevel)?;
    authz::enforce_authorization_rules(&state, &principal, spec, &payload, None).await?;
    let scopes = authz::load_user_permission_scopes(&state, &principal).await?;

    let mut auth_tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let name = generate_doc_name(auth_tx.tx_mut(), spec, &payload).await?;
    let parent_val = payload
        .get(&parent_col)
        .or_else(|| payload.get("parent"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    if let Some(ref p) = parent_val {
        let table = format!("doc_{}", spec.slug);
        let parent_exists: bool = sqlx::query_scalar(&format!(
            "SELECT EXISTS(SELECT 1 FROM \"{table}\" WHERE \"name\" = $1)"
        ))
        .bind(p)
        .fetch_one(&mut **auth_tx.tx_mut())
        .await?;
        if !parent_exists {
            return Err(ServerError::NotFound(format!(
                "induk pohon '{p}' tidak ditemukan pada {}",
                spec.label_id
            )));
        }
        authz::verify_row_rls_access(
            auth_tx.tx_mut(),
            &principal,
            spec,
            p,
            false,
            &scopes,
            "induk pohon berada di luar cakupan User Permission akun Anda",
        )
        .await?;
    }

    let (lft, rgt) =
        TreeEngine::insert_node(auth_tx.tx_mut(), spec, &name, parent_val.as_deref()).await?;

    payload.insert("lft".to_owned(), json!(lft));
    payload.insert("rgt".to_owned(), json!(rgt));
    if let Some(p) = parent_val {
        payload.insert(parent_col.clone(), json!(p));
    }

    insert_physical_row(
        auth_tx.tx_mut(),
        spec,
        &name,
        &payload,
        &principal.user_id,
        None,
        state.auth_service.cipher(),
    )
    .await?;

    authz::verify_row_rls_access(
        auth_tx.tx_mut(),
        &principal,
        spec,
        &name,
        perm.if_owner_only,
        &scopes,
        "node pohon baru berada di luar cakupan User Permission akun Anda",
    )
    .await?;

    auth_tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "name": name,
            "lft": lft,
            "rgt": rgt,
            "parent_field": parent_col,
        })),
    ))
}

async fn http_move_node(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<MoveNodeRequest>,
) -> Result<Json<Value>, ServerError> {
    let (spec, _) = TreeEngine::resolve_tree_spec(&state, &slug)?;
    let perm =
        authz::authorize_doctype_action(&state, &principal, spec, PermissionAction::Write).await?;
    let scopes = authz::load_user_permission_scopes(&state, &principal).await?;

    let node_name = req.name.trim();
    let new_parent_clean = req
        .new_parent
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let mut auth_tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let table = format!("doc_{}", spec.slug);
    let node_exists: bool = sqlx::query_scalar(&format!(
        "SELECT EXISTS(SELECT 1 FROM \"{table}\" WHERE \"name\" = $1)"
    ))
    .bind(node_name)
    .fetch_one(&mut **auth_tx.tx_mut())
    .await?;
    if !node_exists {
        return Err(ServerError::NotFound(format!(
            "node '{node_name}' tidak ditemukan pada {}",
            spec.label_id
        )));
    }
    authz::verify_row_rls_access(
        auth_tx.tx_mut(),
        &principal,
        spec,
        node_name,
        perm.if_owner_only,
        &scopes,
        "node ini tidak dapat dipindahkan karena berada di luar cakupan User Permission / kepemilikan",
    )
    .await?;

    if let Some(np) = new_parent_clean {
        let parent_exists: bool = sqlx::query_scalar(&format!(
            "SELECT EXISTS(SELECT 1 FROM \"{table}\" WHERE \"name\" = $1)"
        ))
        .bind(np)
        .fetch_one(&mut **auth_tx.tx_mut())
        .await?;
        if !parent_exists {
            return Err(ServerError::NotFound(format!(
                "induk tujuan '{np}' tidak ditemukan pada {}",
                spec.label_id
            )));
        }
        authz::verify_row_rls_access(
            auth_tx.tx_mut(),
            &principal,
            spec,
            np,
            false,
            &scopes,
            "induk tujuan berada di luar cakupan User Permission akun Anda",
        )
        .await?;
    }

    let count = TreeEngine::move_node(auth_tx.tx_mut(), spec, node_name, new_parent_clean).await?;
    auth_tx.commit().await?;

    Ok(Json(json!({
        "moved": node_name,
        "new_parent": req.new_parent,
        "rebuilt_nodes": count,
    })))
}

async fn http_rebuild_tree(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let (spec, _) = TreeEngine::resolve_tree_spec(&state, &slug)?;
    PolicyGate::require_tier0(&principal)?;
    authz::authorize_doctype_action(&state, &principal, spec, PermissionAction::Write).await?;

    let mut auth_tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let count = TreeEngine::rebuild_tree(auth_tx.tx_mut(), spec).await?;
    auth_tx.commit().await?;

    Ok(Json(json!({
        "doctype": spec.slug,
        "rebuilt_nodes": count,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use countimo_metadata::MetadataRegistry;
    use countimo_rbac::RbacError;
    use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
    use std::path::Path;

    #[test]
    fn tier4_auditor_can_read_tree_specs_but_is_denied_create_and_write() {
        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let reg = MetadataRegistry::load_from_dir(&specs_dir).expect("load specs");
        let auditor = AuthPrincipal {
            auth_account_id: "acc-t4".to_owned(),
            user_id: "auditor@umkm.id".to_owned(),
            username: "auditor".to_owned(),
            tier: UserTier::Tier4Auditor,
            device_id: "dev-t4".to_owned(),
            session_id: "sess-t4".to_owned(),
            roles: vec![
                "All".to_owned(),
                "Analytics".to_owned(),
                "Desk User".to_owned(),
                "Employee".to_owned(),
                "Flow User".to_owned(),
                "Prepared Report User".to_owned(),
                "Auditor".to_owned(),
            ],
            module_profile: None,
            allowed_companies: vec!["PT Demo".to_owned()],
            ai_policy: AiAccountPolicy::default(),
        };

        for slug in ["account", "warehouse", "cost_center"] {
            let spec = reg.get(slug).expect(slug);
            assert!(
                matches!(
                    PolicyGate::enforce_doctype(
                        &auditor,
                        spec,
                        PermissionAction::Create,
                        &[],
                        None
                    ),
                    Err(RbacError::Forbidden(_))
                ),
                "Tier 4 Auditor must be denied Create on {slug}"
            );
            assert!(
                matches!(
                    PolicyGate::enforce_doctype(&auditor, spec, PermissionAction::Write, &[], None),
                    Err(RbacError::Forbidden(_))
                ),
                "Tier 4 Auditor must be denied Write on {slug}"
            );
        }
    }
}
