//! Workflow state machine routes (`Tahap 3-D`).
//!
//! Evaluates `doc_workflow_transition` from the active `doc_workflow` for a target document,
//! enforcing RBAC roles, `allow_self_approval`, and `SafeExpr` conditions without unsafe eval.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use countimo_metadata::{DoctypeSpec, EntityKind, EvalContext, ExprKind, SafeExpr};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, DoctypeSlug, PermissionAction};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::authz;

const SYSTEM_COLUMNS: &[&str] = &[
    "name",
    "creation",
    "modified",
    "modified_by",
    "owner",
    "docstatus",
    "idx",
    "amended_from",
    "parent",
    "parenttype",
    "parentfield",
];

/// Router for workflow transition listing and application.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/workflows/{slug}/{name}/transitions",
            get(list_transitions),
        )
        .route(
            "/api/v1/workflows/{slug}/{name}/apply",
            post(apply_transition),
        )
}

#[derive(Debug, Deserialize)]
struct ApplyTransitionRequest {
    action: String,
}

#[derive(Debug, Clone)]
struct WorkflowRow {
    name: String,
    workflow_state_field: Option<String>,
}

#[derive(Debug, Clone)]
struct WorkflowStateConfig {
    doc_status: Option<String>,
    update_field: Option<String>,
    update_value: Option<String>,
}

#[derive(Debug, Clone)]
struct TransitionRow {
    state: Option<String>,
    action: Option<String>,
    next_state: Option<String>,
    allowed: Option<String>,
    allow_self_approval: bool,
    condition: Option<String>,
}

fn resolve_spec<'a>(state: &'a AppState, slug: &str) -> Result<&'a DoctypeSpec, ServerError> {
    let parsed = DoctypeSlug::parse(slug).map_err(|e| ServerError::NotFound(e.to_string()))?;
    let spec = state
        .registry
        .get(parsed.as_str())
        .ok_or_else(|| ServerError::NotFound(format!("DocType '{slug}' tidak ditemukan")))?;
    if !spec.is_physical_table() {
        return Err(ServerError::Validation(format!(
            "alur persetujuan tidak mendukung DocType '{}'",
            spec.name
        )));
    }
    Ok(spec)
}

fn is_valid_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

async fn column_exists(
    conn: &mut PgConnection,
    table: &str,
    column: &str,
) -> Result<bool, ServerError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(\
            SELECT 1 FROM information_schema.columns \
            WHERE table_schema = ANY(current_schemas(false)) \
              AND table_name = $1 AND column_name = $2)",
    )
    .bind(table)
    .bind(column)
    .fetch_one(&mut *conn)
    .await?;
    Ok(exists)
}

fn role_allowed(principal: &AuthPrincipal, allowed: Option<&str>) -> bool {
    let Some(required) = allowed.map(str::trim).filter(|role| !role.is_empty()) else {
        return true;
    };
    principal
        .roles
        .iter()
        .any(|role| role == required || role == "System Manager")
}

fn self_approval_allowed(
    allow_self_approval: bool,
    doc: &Map<String, Value>,
    principal: &AuthPrincipal,
) -> bool {
    if allow_self_approval {
        return true;
    }
    doc.get("owner")
        .and_then(Value::as_str)
        .is_none_or(|owner| owner != principal.user_id)
}

fn evaluate_condition(
    condition: Option<&str>,
    doc: &Map<String, Value>,
    principal: &AuthPrincipal,
) -> Result<bool, String> {
    let Some(raw) = condition.map(str::trim).filter(|c| !c.is_empty()) else {
        return Ok(true);
    };
    let expr: SafeExpr = serde_json::from_str(raw)
        .map_err(|err| format!("kondisi transisi bukan ekspresi SafeExpr yang valid: {err}"))?;
    let docstatus = doc.get("docstatus").and_then(Value::as_i64).unwrap_or(0) as i16;
    let ctx = EvalContext {
        doc,
        parent: None,
        parent_doctype: None,
        is_local: false,
        docstatus,
        current_user: Some(principal.user_id.as_str()),
    };
    Ok(expr.evaluate(ExprKind::Visibility, &ctx))
}

async fn load_active_workflow(
    conn: &mut PgConnection,
    doctype_name: &str,
) -> Result<Option<WorkflowRow>, ServerError> {
    let row = sqlx::query(
        "SELECT name, workflow_state_field \
         FROM doc_workflow \
         WHERE document_type = $1 AND is_active = TRUE \
         ORDER BY modified DESC, name ASC LIMIT 1",
    )
    .bind(doctype_name)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|r| WorkflowRow {
        name: r.try_get("name").unwrap_or_default(),
        workflow_state_field: r.try_get("workflow_state_field").unwrap_or(None),
    }))
}

async fn resolve_current_state(
    conn: &mut PgConnection,
    workflow: &WorkflowRow,
    spec: &DoctypeSpec,
    table: &str,
    doc_name: &str,
    doc: &Map<String, Value>,
) -> Result<Option<String>, ServerError> {
    let state_field = workflow
        .workflow_state_field
        .as_deref()
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .unwrap_or("workflow_state");

    if let Some(value) = doc
        .get(state_field)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Ok(Some(value.to_owned()));
    }

    if is_valid_identifier(state_field) && column_exists(conn, table, state_field).await? {
        let value: Option<String> = sqlx::query_scalar(&format!(
            "SELECT CAST(\"{state_field}\" AS TEXT) FROM \"{table}\" WHERE \"name\" = $1"
        ))
        .bind(doc_name)
        .fetch_optional(&mut *conn)
        .await?
        .flatten();
        if let Some(value) = value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()) {
            return Ok(Some(value));
        }
    }

    let initial: Option<String> = sqlx::query_scalar(
        "SELECT state FROM doc_workflow_document_state \
         WHERE parent = $1 AND state IS NOT NULL AND state <> '' \
         ORDER BY idx ASC, name ASC LIMIT 1",
    )
    .bind(&workflow.name)
    .fetch_optional(&mut *conn)
    .await?
    .flatten();
    let _ = spec;
    Ok(initial)
}

async fn load_transitions(
    conn: &mut PgConnection,
    workflow_name: &str,
    current_state: &str,
) -> Result<Vec<TransitionRow>, ServerError> {
    let rows = sqlx::query(
        "SELECT state, action, next_state, allowed, allow_self_approval, condition \
         FROM doc_workflow_transition \
         WHERE parent = $1 AND state = $2 \
         ORDER BY idx ASC, name ASC",
    )
    .bind(workflow_name)
    .bind(current_state)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| TransitionRow {
            state: row.try_get("state").unwrap_or(None),
            action: row.try_get("action").unwrap_or(None),
            next_state: row.try_get("next_state").unwrap_or(None),
            allowed: row.try_get("allowed").unwrap_or(None),
            allow_self_approval: row.try_get("allow_self_approval").unwrap_or(false),
            condition: row.try_get("condition").unwrap_or(None),
        })
        .collect())
}

async fn load_state_config(
    conn: &mut PgConnection,
    workflow_name: &str,
    state: &str,
) -> Result<Option<WorkflowStateConfig>, ServerError> {
    let row = sqlx::query(
        "SELECT doc_status, update_field, update_value \
         FROM doc_workflow_document_state \
         WHERE parent = $1 AND state = $2 \
         ORDER BY idx ASC, name ASC LIMIT 1",
    )
    .bind(workflow_name)
    .bind(state)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|r| WorkflowStateConfig {
        doc_status: r.try_get("doc_status").unwrap_or(None),
        update_field: r.try_get("update_field").unwrap_or(None),
        update_value: r.try_get("update_value").unwrap_or(None),
    }))
}

/// `GET /api/v1/workflows/{slug}/{name}/transitions` — allowed transitions for the current user.
async fn list_transitions(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(&state, &slug)?;
    let perm =
        authz::authorize_doctype_action(&state, &principal, spec, PermissionAction::Read).await?;
    let scopes = authz::load_user_permission_scopes(&state, &principal).await?;

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let table = format!("doc_{}", spec.slug);
    let cols = crate::crud::select_column_list(spec);
    let row = sqlx::query(&format!(
        "SELECT {cols} FROM \"{table}\" WHERE \"name\" = $1"
    ))
    .bind(&name)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id)))?;
    let doc = crate::crud::row_to_json(&row, spec)?;

    if let Some(company) = doc
        .get("company")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|c| !c.is_empty())
    {
        crate::lifecycle::ensure_company_allowed(&principal, company)?;
    }
    authz::verify_row_rls_access(
        tx.tx_mut(),
        &principal,
        spec,
        &name,
        perm.if_owner_only,
        &scopes,
        "dokumen ini berada di luar cakupan User Permission / kepemilikan akun Anda",
    )
    .await?;

    let workflow = load_active_workflow(tx.tx_mut(), &spec.name).await?;
    let Some(workflow) = workflow else {
        tx.commit().await?;
        return Ok(Json(json!({
            "workflow": Value::Null,
            "current_state": Value::Null,
            "transitions": [],
        })));
    };

    let current_state =
        resolve_current_state(tx.tx_mut(), &workflow, spec, &table, &name, &doc).await?;

    let mut transitions = Vec::new();
    if let Some(ref current) = current_state {
        let rows = load_transitions(tx.tx_mut(), &workflow.name, current).await?;
        for tr in rows {
            if !role_allowed(&principal, tr.allowed.as_deref()) {
                continue;
            }
            if !self_approval_allowed(tr.allow_self_approval, &doc, &principal) {
                continue;
            }
            let condition_ok =
                evaluate_condition(tr.condition.as_deref(), &doc, &principal).unwrap_or(false);
            if !condition_ok {
                continue;
            }
            let Some(action) = tr.action else {
                continue;
            };
            transitions.push(json!({
                "state": tr.state,
                "action": action,
                "next_state": tr.next_state,
                "allowed": tr.allowed,
                "allow_self_approval": tr.allow_self_approval,
            }));
        }
    }
    tx.commit().await?;

    Ok(Json(json!({
        "workflow": workflow.name,
        "current_state": current_state,
        "transitions": transitions,
    })))
}

/// `POST /api/v1/workflows/{slug}/{name}/apply` — applies one workflow transition atomically.
async fn apply_transition(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<ApplyTransitionRequest>,
) -> Result<Json<Value>, ServerError> {
    let action = body.action.trim();
    if action.is_empty() {
        return Err(ServerError::Validation(
            "aksi transisi workflow wajib diisi".to_owned(),
        ));
    }

    let spec = resolve_spec(&state, &slug)?;
    let perm =
        authz::authorize_doctype_action(&state, &principal, spec, PermissionAction::Write).await?;
    let scopes = authz::load_user_permission_scopes(&state, &principal).await?;

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let table = format!("doc_{}", spec.slug);
    let cols = crate::crud::select_column_list(spec);
    let row = sqlx::query(&format!(
        "SELECT {cols} FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(&name)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id)))?;
    let doc = crate::crud::row_to_json(&row, spec)?;

    if let Some(company) = doc
        .get("company")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|c| !c.is_empty())
    {
        crate::lifecycle::ensure_company_allowed(&principal, company)?;
    }
    authz::verify_row_rls_access(
        tx.tx_mut(),
        &principal,
        spec,
        &name,
        perm.if_owner_only,
        &scopes,
        "dokumen ini berada di luar cakupan User Permission / kepemilikan akun Anda",
    )
    .await?;
    authz::enforce_authorization_rules(&state, &principal, spec, &Map::new(), Some(&doc)).await?;

    let Some(workflow) = load_active_workflow(tx.tx_mut(), &spec.name).await? else {
        return Err(ServerError::Validation(format!(
            "tidak ada workflow aktif untuk DocType '{}'",
            spec.name
        )));
    };

    let current_state = resolve_current_state(tx.tx_mut(), &workflow, spec, &table, &name, &doc)
        .await?
        .ok_or_else(|| {
            ServerError::Validation(format!(
                "status workflow dokumen '{name}' tidak dapat ditentukan"
            ))
        })?;

    let transitions = load_transitions(tx.tx_mut(), &workflow.name, &current_state).await?;
    let transition = transitions
        .into_iter()
        .find(|tr| tr.action.as_deref() == Some(action))
        .ok_or_else(|| {
            ServerError::Validation(format!(
                "aksi '{action}' tidak valid pada status workflow '{current_state}'"
            ))
        })?;

    if !role_allowed(&principal, transition.allowed.as_deref()) {
        return Err(ServerError::Forbidden(format!(
            "peran akun tidak berwenang menjalankan aksi '{action}'"
        )));
    }
    if !self_approval_allowed(transition.allow_self_approval, &doc, &principal) {
        return Err(ServerError::Forbidden(format!(
            "aksi '{action}' tidak mengizinkan persetujuan oleh pembuat dokumen"
        )));
    }
    let condition_ok = evaluate_condition(transition.condition.as_deref(), &doc, &principal)
        .map_err(ServerError::Validation)?;
    if !condition_ok {
        return Err(ServerError::Validation(format!(
            "syarat transisi untuk aksi '{action}' tidak terpenuhi"
        )));
    }

    let next_state = transition
        .next_state
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ServerError::Validation(format!(
                "transisi '{action}' tidak memiliki status tujuan yang valid"
            ))
        })?
        .to_owned();

    let state_config = load_state_config(tx.tx_mut(), &workflow.name, &next_state)
        .await?
        .unwrap_or(WorkflowStateConfig {
            doc_status: None,
            update_field: None,
            update_value: None,
        });

    let state_field = workflow
        .workflow_state_field
        .as_deref()
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .unwrap_or("workflow_state")
        .to_owned();
    let state_field_exists = is_valid_identifier(&state_field)
        && column_exists(tx.tx_mut(), &table, &state_field).await?;

    let mut set_parts: Vec<String> = Vec::new();
    let mut bind_values: Vec<Option<String>> = Vec::new();
    if state_field_exists {
        let placeholder = format!("${}", bind_values.len() + 2);
        bind_values.push(Some(next_state.clone()));
        set_parts.push(format!("\"{state_field}\" = {placeholder}"));
    }

    let mut update_field_applied = false;
    if let Some(ref update_field) = state_config.update_field {
        let field_name = update_field.trim();
        let is_safe_column = is_valid_identifier(field_name)
            && !SYSTEM_COLUMNS.contains(&field_name)
            && field_name != state_field;
        let field_spec = spec.fields.iter().find(|f| {
            f.fieldname == field_name && !f.is_virtual && f.fieldtype.sql_column_type().is_some()
        });
        if let (true, Some(field_spec)) = (is_safe_column, field_spec)
            && column_exists(tx.tx_mut(), &table, field_name).await?
        {
            let base_type = field_spec
                .fieldtype
                .sql_column_type()
                .and_then(|ty| ty.split_whitespace().next())
                .unwrap_or("TEXT");
            let placeholder = format!("${}", bind_values.len() + 2);
            bind_values.push(state_config.update_value.clone());
            set_parts.push(format!(
                "\"{field_name}\" = CAST({placeholder} AS {base_type})"
            ));
            update_field_applied = true;
        }
    }

    if !state_field_exists && !update_field_applied {
        return Err(ServerError::Validation(format!(
            "status workflow tidak dapat disimpan: kolom '{}' tidak ada dan update_field transisi '{action}' tidak valid",
            state_field
        )));
    }

    set_parts.push("\"modified\" = NOW()".to_owned());
    let modified_by_placeholder = format!("${}", bind_values.len() + 2);
    bind_values.push(Some(principal.user_id.clone()));
    set_parts.push(format!("\"modified_by\" = {modified_by_placeholder}"));

    let update_sql = format!(
        "UPDATE \"{table}\" SET {} WHERE \"name\" = $1",
        set_parts.join(", ")
    );
    let mut update_query = sqlx::query(&update_sql).bind(&name);
    for value in bind_values {
        update_query = update_query.bind(value);
    }
    update_query.execute(&mut **tx.tx_mut()).await?;

    sqlx::query(
        "UPDATE doc_workflow_action \
         SET status = 'Completed', completed_by = $1, completed_by_role = $2, \
             modified = NOW(), modified_by = $1 \
         WHERE reference_doctype = $3 AND reference_name = $4 AND status = 'Open'",
    )
    .bind(&principal.user_id)
    .bind(transition.allowed.as_deref())
    .bind(&spec.name)
    .bind(&name)
    .execute(&mut **tx.tx_mut())
    .await?;

    let has_follow_up: bool = sqlx::query_scalar(
        "SELECT EXISTS(\
            SELECT 1 FROM doc_workflow_transition \
            WHERE parent = $1 AND state = $2)",
    )
    .bind(&workflow.name)
    .bind(&next_state)
    .fetch_one(&mut **tx.tx_mut())
    .await?;

    if has_follow_up {
        let action_name = format!("WFA-{}", Uuid::new_v4().simple());
        sqlx::query(
            "INSERT INTO doc_workflow_action \
                (name, status, reference_name, reference_doctype, workflow_state, \"user\", \
                 owner, modified_by) \
             VALUES ($1, 'Open', $2, $3, $4, $5, $5, $5)",
        )
        .bind(&action_name)
        .bind(&name)
        .bind(&spec.name)
        .bind(&next_state)
        .bind(&principal.user_id)
        .execute(&mut **tx.tx_mut())
        .await?;
    }

    let current_docstatus = doc.get("docstatus").and_then(Value::as_i64).unwrap_or(0) as i16;
    let desired_docstatus = match state_config.doc_status.as_deref() {
        Some("1") => Some(1_i16),
        Some("2") => Some(2_i16),
        _ => None,
    };
    let needs_submit = spec.kind == EntityKind::Submittable
        && desired_docstatus == Some(1)
        && current_docstatus == 0;
    let needs_cancel = spec.kind == EntityKind::Submittable
        && desired_docstatus == Some(2)
        && current_docstatus == 1;

    // Lifecycle runs in the same transaction: a posting/permission failure rolls back the
    // workflow state, workflow action rows, and field updates together.
    if needs_submit {
        crate::lifecycle::submit_generic_document_in_tx(
            tx.tx_mut(),
            &state,
            &principal,
            &spec.slug,
            &name,
        )
        .await?;
    } else if needs_cancel {
        crate::lifecycle::cancel_generic_document_in_tx(
            tx.tx_mut(),
            &state,
            &principal,
            &spec.slug,
            &name,
        )
        .await?;
    }

    tx.commit().await?;

    let final_docstatus = if needs_submit {
        1
    } else if needs_cancel {
        2
    } else {
        current_docstatus
    };

    Ok(Json(json!({
        "workflow": workflow.name,
        "action": action,
        "state": next_state,
        "docstatus": final_docstatus,
    })))
}
