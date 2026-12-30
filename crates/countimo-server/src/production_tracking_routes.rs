//! Dynamic Production Tracking routes.
//!
//! Master divisi/tahap & template alur dibuat bebas oleh perusahaan (kosong secara default).
//! Semua akun login (Tier 0–3) dapat membaca antrean, membuat order tracking, dan mengirim update
//! proses; update pada tahap yang memiliki Kepala Divisi menunggu konfirmasi (maker-checker)
//! sebelum menjadi status resmi. Laporan kendala langsung menyalakan `issue_alert` agar terlihat
//! di dashboard tim & Marketing.

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::{delete, get, post, put};
use chrono::{DateTime, NaiveDate, Utc};
use countimo_rbac::AuthorizedTx;
use countimo_types::UserTier;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;

const STATUS_DISIAPKAN: &str = "disiapkan";
const STATUS_BERJALAN: &str = "berjalan";
const STATUS_SELESAI: &str = "selesai";
const STATUS_TERKENDALA: &str = "terkendala";

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn bad_request(message: impl Into<String>) -> ServerError {
    ServerError::BadRequest(message.into())
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn value_string(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(text)) => nonempty(Some(text.clone())),
        Some(Value::Number(number)) => Some(number.to_string()),
        Some(Value::Bool(flag)) => Some(flag.to_string()),
        _ => None,
    }
}

fn normalize_status(raw: &str) -> Result<String, ServerError> {
    let status = raw.trim().to_ascii_lowercase();
    match status.as_str() {
        STATUS_DISIAPKAN | STATUS_BERJALAN | STATUS_SELESAI | STATUS_TERKENDALA => Ok(status),
        _ => Err(validation(format!(
            "status produksi tidak dikenal: '{raw}' (gunakan disiapkan, berjalan, selesai, atau terkendala)"
        ))),
    }
}

fn status_from_value(value: Option<&Value>, fallback: &str) -> Result<String, ServerError> {
    match value_string(value) {
        Some(raw) => normalize_status(&raw),
        None => Ok(fallback.to_owned()),
    }
}

fn parse_qty(value: Option<&Value>, fallback: Decimal) -> Result<Decimal, ServerError> {
    let Some(value) = value else {
        return Ok(fallback);
    };
    if value.is_null() {
        return Ok(fallback);
    }
    let text = match value {
        Value::String(raw) => raw.trim().to_owned(),
        Value::Number(number) => number.to_string(),
        _ => return Err(validation("qty harus berupa angka")),
    };
    if text.is_empty() {
        return Ok(fallback);
    }
    text.parse::<Decimal>()
        .map_err(|_| validation(format!("qty tidak valid: '{text}'")))
}

fn normalize_string_list(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out = Vec::new();
    for value in values {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        let owned = trimmed.to_owned();
        if !out.contains(&owned) {
            out.push(owned);
        }
    }
    out
}

fn normalize_subprocesses(values: Option<Vec<String>>) -> Vec<String> {
    normalize_string_list(values.unwrap_or_default())
}

fn normalize_steps(raw: Option<&Value>, fallback: &Value) -> Result<Value, ServerError> {
    let Some(value) = raw else {
        return Ok(fallback.clone());
    };
    if value.is_null() {
        return Ok(fallback.clone());
    }
    let items = value
        .as_array()
        .ok_or_else(|| validation("steps_json harus berupa array tahapan"))?;
    let mut steps = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let object = item
            .as_object()
            .ok_or_else(|| validation(format!("steps_json[{index}] harus berupa objek")))?;
        let stage_id = value_string(object.get("stage_id")).unwrap_or_default();
        let stage_name = value_string(object.get("stage_name"))
            .or_else(|| value_string(object.get("name")))
            .unwrap_or_default();
        if stage_name.is_empty() {
            return Err(validation(format!(
                "steps_json[{index}] wajib memiliki stage_name"
            )));
        }
        let sub_source = object
            .get("selected_subprocesses")
            .or_else(|| object.get("sub_processes"));
        let selected_subprocesses = match sub_source {
            Some(Value::Array(array)) => normalize_string_list(
                array
                    .iter()
                    .filter_map(|entry| value_string(Some(entry)))
                    .collect::<Vec<_>>(),
            ),
            Some(Value::String(text)) => normalize_string_list(
                text.split([',', ';', '\n'])
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
            ),
            None | Some(Value::Null) => Vec::new(),
            _ => {
                return Err(validation(format!(
                    "selected_subprocesses pada steps_json[{index}] harus berupa array string"
                )));
            }
        };
        let active_subprocess = value_string(object.get("active_subprocess"));
        let status = status_from_value(object.get("status"), STATUS_DISIAPKAN)?;
        let note = value_string(object.get("note")).unwrap_or_default();
        steps.push(json!({
            "stage_id": stage_id,
            "stage_name": stage_name,
            "selected_subprocesses": selected_subprocesses,
            "active_subprocess": active_subprocess,
            "status": status,
            "note": note,
        }));
    }
    Ok(Value::Array(steps))
}

fn apply_step_update(
    steps: &Value,
    stage_id: Option<&str>,
    stage_name: &str,
    subprocess: Option<&str>,
    status: &str,
    note: &str,
) -> Value {
    let mut items: Vec<Value> = steps.as_array().cloned().unwrap_or_default();
    let mut matched = false;
    for item in &mut items {
        let Some(object) = item.as_object_mut() else {
            continue;
        };
        let item_stage_id = value_string(object.get("stage_id")).unwrap_or_default();
        let item_stage_name = value_string(object.get("stage_name")).unwrap_or_default();
        let id_matches = stage_id.is_some_and(|id| !id.is_empty() && item_stage_id == id);
        let name_matches = !stage_name.is_empty() && item_stage_name == stage_name;
        if id_matches || name_matches {
            matched = true;
            object.insert("stage_name".to_owned(), json!(stage_name));
            if let Some(id) = stage_id.filter(|id| !id.is_empty()) {
                object.insert("stage_id".to_owned(), json!(id));
            }
            object.insert("status".to_owned(), json!(status));
            object.insert("note".to_owned(), json!(note));
            if let Some(sub) = subprocess.filter(|sub| !sub.is_empty()) {
                object.insert("active_subprocess".to_owned(), json!(sub));
                match object.get_mut("selected_subprocesses") {
                    Some(Value::Array(selected)) => {
                        if !selected.iter().any(|entry| entry.as_str() == Some(sub)) {
                            selected.push(json!(sub));
                        }
                    }
                    _ => {
                        object.insert("selected_subprocesses".to_owned(), json!([sub]));
                    }
                }
            }
            break;
        }
    }
    if !matched && !stage_name.is_empty() {
        let selected: Vec<String> = subprocess
            .filter(|sub| !sub.is_empty())
            .map(|sub| vec![sub.to_owned()])
            .unwrap_or_default();
        items.push(json!({
            "stage_id": stage_id.unwrap_or("").to_owned(),
            "stage_name": stage_name,
            "selected_subprocesses": selected,
            "active_subprocess": subprocess.filter(|sub| !sub.is_empty()),
            "status": status,
            "note": note,
        }));
    }
    Value::Array(items)
}

fn tracker_row_to_json(row: &PgRow) -> Result<Value, ServerError> {
    let qty: Decimal = row.try_get("qty")?;
    let due_date: Option<NaiveDate> = row.try_get("due_date")?;
    let steps_json: Value = row.try_get("steps_json")?;
    let pending_update_json: Option<Value> = row.try_get("pending_update_json")?;
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
    let pending_at: Option<DateTime<Utc>> = row.try_get("pending_at")?;
    Ok(json!({
        "id": row.try_get::<String, _>("id")?,
        "queue_no": row.try_get::<i32, _>("queue_no")?,
        "order_no": row.try_get::<Option<String>, _>("order_no")?,
        "spk_no": row.try_get::<Option<String>, _>("spk_no")?,
        "spk_issued": row.try_get::<bool, _>("spk_issued")?,
        "customer_name": row.try_get::<String, _>("customer_name")?,
        "product_name": row.try_get::<String, _>("product_name")?,
        "qty": qty.to_string(),
        "uom": row.try_get::<String, _>("uom")?,
        "due_date": due_date,
        "steps_json": steps_json,
        "current_stage_id": row.try_get::<Option<String>, _>("current_stage_id")?,
        "current_stage_name": row.try_get::<Option<String>, _>("current_stage_name")?,
        "current_subprocess": row.try_get::<Option<String>, _>("current_subprocess")?,
        "status": row.try_get::<String, _>("status")?,
        "status_note": row.try_get::<String, _>("status_note")?,
        "issue_alert": row.try_get::<bool, _>("issue_alert")?,
        "pending_update_json": pending_update_json,
        "pending_stage_id": row.try_get::<Option<String>, _>("pending_stage_id")?,
        "pending_by": row.try_get::<Option<String>, _>("pending_by")?,
        "pending_at": pending_at,
        "created_by": row.try_get::<String, _>("created_by")?,
        "created_at": created_at,
        "updated_at": updated_at,
    }))
}

fn stage_row_to_json(row: &PgRow) -> Result<Value, ServerError> {
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
    Ok(json!({
        "id": row.try_get::<String, _>("id")?,
        "name": row.try_get::<String, _>("name")?,
        "sort_order": row.try_get::<i32, _>("sort_order")?,
        "sub_processes": row.try_get::<Value, _>("sub_processes")?,
        "head_user_id": row.try_get::<Option<String>, _>("head_user_id")?,
        "head_role": row.try_get::<Option<String>, _>("head_role")?,
        "created_at": created_at,
        "updated_at": updated_at,
    }))
}

fn template_row_to_json(row: &PgRow) -> Result<Value, ServerError> {
    let steps_json: Value = row.try_get("steps_json")?;
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    Ok(json!({
        "id": row.try_get::<String, _>("id")?,
        "name": row.try_get::<String, _>("name")?,
        "steps_json": steps_json,
        "created_by": row.try_get::<String, _>("created_by")?,
        "created_at": created_at,
    }))
}

#[allow(clippy::too_many_arguments)]
async fn insert_log(
    conn: &mut PgConnection,
    tracker_id: &str,
    action: &str,
    stage_name: Option<&str>,
    subprocess: Option<&str>,
    status: Option<&str>,
    note: &str,
    actor_user_id: &str,
    confirmed_by: Option<&str>,
) -> Result<(), ServerError> {
    sqlx::query(
        "INSERT INTO sys_production_tracker_log \
            (id, tracker_id, action, stage_name, subprocess, status, note, actor_user_id, confirmed_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(tracker_id)
    .bind(action)
    .bind(stage_name)
    .bind(subprocess)
    .bind(status)
    .bind(note)
    .bind(actor_user_id)
    .bind(confirmed_by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

fn parse_decimal_field(
    value: Option<&Value>,
    default: Decimal,
    field: &str,
) -> Result<Decimal, ServerError> {
    parse_qty(value, default)
        .map_err(|_| validation(format!("{field} harus berupa angka yang valid")))
}

#[derive(Debug, Deserialize)]
struct StageRequest {
    name: String,
    #[serde(default)]
    sort_order: Option<i32>,
    #[serde(default)]
    sub_processes: Option<Vec<String>>,
    #[serde(default)]
    head_user_id: Option<String>,
    #[serde(default)]
    head_role: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TemplateRequest {
    name: String,
    #[serde(default)]
    steps_json: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct CreateOrderRequest {
    #[serde(default)]
    queue_no: Option<i32>,
    #[serde(default)]
    order_no: Option<String>,
    #[serde(default)]
    spk_no: Option<String>,
    #[serde(default)]
    spk_issued: Option<bool>,
    #[serde(default)]
    customer_name: Option<String>,
    #[serde(default)]
    product_name: Option<String>,
    #[serde(default)]
    qty: Option<Value>,
    #[serde(default)]
    uom: Option<String>,
    #[serde(default)]
    due_date: Option<String>,
    #[serde(default)]
    steps_json: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct UpdateOrderRequest {
    #[serde(default)]
    stage_id: Option<String>,
    #[serde(default)]
    stage_name: Option<String>,
    #[serde(default)]
    subprocess: Option<String>,
    status: String,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    spk_issued: Option<bool>,
    #[serde(default)]
    spk_no: Option<String>,
    #[serde(default)]
    steps_json: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct ConfirmRequest {
    decision: String,
    #[serde(default)]
    note: Option<String>,
}

#[derive(Debug, Clone)]
struct AppliedUpdate {
    stage_id: Option<String>,
    stage_name: Option<String>,
    subprocess: Option<String>,
    status: String,
    note: String,
    spk_issued: Option<bool>,
    spk_no: Option<String>,
    steps_json: Value,
}

fn pending_payload_from_request(
    req: &UpdateOrderRequest,
    stage_id: Option<&str>,
    stage_name: Option<String>,
    steps_json: Value,
) -> Value {
    json!({
        "stage_id": stage_id,
        "stage_name": stage_name,
        "subprocess": req.subprocess.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        "status": req.status.trim().to_ascii_lowercase(),
        "note": req.note.clone().unwrap_or_default().trim(),
        "spk_issued": req.spk_issued,
        "spk_no": req.spk_no.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        "steps_json": steps_json,
    })
}

fn parse_pending_update(
    payload: &Value,
    pending_stage_id: Option<&str>,
    fallback_steps: &Value,
    fallback_stage_name: Option<&str>,
) -> Result<AppliedUpdate, ServerError> {
    let object = payload
        .as_object()
        .ok_or_else(|| validation("payload update yang menunggu konfirmasi tidak valid"))?;
    let stage_id =
        value_string(object.get("stage_id")).or_else(|| pending_stage_id.map(str::to_owned));
    let stage_name =
        value_string(object.get("stage_name")).or_else(|| fallback_stage_name.map(str::to_owned));
    let subprocess = value_string(object.get("subprocess"));
    let status = status_from_value(object.get("status"), STATUS_DISIAPKAN)?;
    let note = value_string(object.get("note")).unwrap_or_default();
    let spk_issued = object.get("spk_issued").and_then(Value::as_bool);
    let spk_no = value_string(object.get("spk_no"));
    let steps_json = match object.get("steps_json") {
        Some(raw) => normalize_steps(Some(raw), fallback_steps)?,
        None => fallback_steps.clone(),
    };
    Ok(AppliedUpdate {
        stage_id,
        stage_name,
        subprocess,
        status,
        note,
        spk_issued,
        spk_no,
        steps_json,
    })
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route(
            "/api/v1/production-tracking/stages",
            get(list_stages).post(create_stage),
        )
        .route(
            "/api/v1/production-tracking/stages/{id}",
            put(update_stage).delete(delete_stage),
        )
        .route(
            "/api/v1/production-tracking/templates",
            get(list_templates).post(create_template),
        )
        .route(
            "/api/v1/production-tracking/templates/{id}",
            delete(delete_template),
        )
        .route(
            "/api/v1/production-tracking/references",
            get(list_references),
        )
        .route(
            "/api/v1/production-tracking/orders",
            get(list_orders).post(create_order),
        )
        .route(
            "/api/v1/production-tracking/orders/{id}/logs",
            get(list_order_logs),
        )
        .route(
            "/api/v1/production-tracking/orders/{id}/updates",
            post(submit_order_update),
        )
        .route(
            "/api/v1/production-tracking/orders/{id}/confirm",
            post(confirm_order_update),
        )
}

async fn list_stages(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let rows = sqlx::query(
        "SELECT id, name, sort_order, sub_processes, head_user_id, head_role, \
                created_at, updated_at \
         FROM sys_production_stage \
         ORDER BY sort_order ASC, name ASC",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(stage_row_to_json(row)?);
    }
    tx.commit().await?;
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

fn require_tracking_config_writer(
    principal: &countimo_types::AuthPrincipal,
) -> Result<(), ServerError> {
    if matches!(
        principal.tier,
        countimo_types::UserTier::Tier0AdminServer
            | countimo_types::UserTier::Tier1AdminOps
            | countimo_types::UserTier::Tier2Head
    ) {
        Ok(())
    } else {
        Err(ServerError::Forbidden(
            "pengaturan divisi/templat produksi hanya diizinkan untuk Tier 0–2".to_owned(),
        ))
    }
}

fn require_tracking_operator(principal: &countimo_types::AuthPrincipal) -> Result<(), ServerError> {
    if matches!(principal.tier, countimo_types::UserTier::Tier4Auditor) {
        Err(ServerError::Forbidden(
            "akun Auditor (hanya-baca) tidak dapat mengubah tracking produksi".to_owned(),
        ))
    } else {
        Ok(())
    }
}

async fn create_stage(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<StageRequest>,
) -> Result<Json<Value>, ServerError> {
    require_tracking_config_writer(&principal)?;
    let name =
        nonempty(Some(req.name)).ok_or_else(|| validation("nama divisi/tahap wajib diisi"))?;
    let sort_order = req.sort_order.unwrap_or(0);
    let sub_processes = normalize_subprocesses(req.sub_processes);
    let head_user_id = nonempty(req.head_user_id);
    let head_role = nonempty(req.head_role);
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let row = {
        let conn: &mut PgConnection = tx.tx_mut();
        sqlx::query(
            "INSERT INTO sys_production_stage \
                (id, name, sort_order, sub_processes, head_user_id, head_role) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             RETURNING id, name, sort_order, sub_processes, head_user_id, head_role, \
                       created_at, updated_at",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&name)
        .bind(sort_order)
        .bind(json!(sub_processes))
        .bind(&head_user_id)
        .bind(&head_role)
        .fetch_one(&mut *conn)
        .await?
    };
    tx.commit().await?;
    let item = stage_row_to_json(&row)?;
    Ok(Json(json!({ "item": item })))
}

async fn update_stage(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<StageRequest>,
) -> Result<Json<Value>, ServerError> {
    require_tracking_config_writer(&principal)?;
    let name =
        nonempty(Some(req.name)).ok_or_else(|| validation("nama divisi/tahap wajib diisi"))?;
    let sort_order = req.sort_order.unwrap_or(0);
    let sub_processes = normalize_subprocesses(req.sub_processes);
    let head_user_id = nonempty(req.head_user_id);
    let head_role = nonempty(req.head_role);
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let row = {
        let conn: &mut PgConnection = tx.tx_mut();
        sqlx::query(
            "UPDATE sys_production_stage \
             SET name = $2, sort_order = $3, sub_processes = $4, \
                 head_user_id = $5, head_role = $6, updated_at = NOW() \
             WHERE id = $1 \
             RETURNING id, name, sort_order, sub_processes, head_user_id, head_role, \
                       created_at, updated_at",
        )
        .bind(&id)
        .bind(&name)
        .bind(sort_order)
        .bind(json!(sub_processes))
        .bind(&head_user_id)
        .bind(&head_role)
        .fetch_optional(&mut *conn)
        .await?
    };
    let Some(row) = row else {
        return Err(ServerError::NotFound(format!(
            "divisi/tahap produksi '{id}' tidak ditemukan"
        )));
    };
    tx.commit().await?;
    let item = stage_row_to_json(&row)?;
    Ok(Json(json!({ "item": item })))
}

async fn delete_stage(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    require_tracking_config_writer(&principal)?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let result = {
        let conn: &mut PgConnection = tx.tx_mut();
        sqlx::query("DELETE FROM sys_production_stage WHERE id = $1")
            .bind(&id)
            .execute(&mut *conn)
            .await?
    };
    if result.rows_affected() == 0 {
        return Err(ServerError::NotFound(format!(
            "divisi/tahap produksi '{id}' tidak ditemukan"
        )));
    }
    tx.commit().await?;
    Ok(Json(json!({ "deleted": id })))
}

async fn list_templates(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let rows = sqlx::query(
        "SELECT id, name, steps_json, created_by, created_at \
         FROM sys_production_template ORDER BY created_at DESC, name ASC",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(template_row_to_json(row)?);
    }
    tx.commit().await?;
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

async fn create_template(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<TemplateRequest>,
) -> Result<Json<Value>, ServerError> {
    require_tracking_config_writer(&principal)?;
    let name =
        nonempty(Some(req.name)).ok_or_else(|| validation("nama template alur wajib diisi"))?;
    let empty_steps = json!([]);
    let steps_json = normalize_steps(req.steps_json.as_ref(), &empty_steps)?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let row = {
        let conn: &mut PgConnection = tx.tx_mut();
        sqlx::query(
            "INSERT INTO sys_production_template (id, name, steps_json, created_by) \
             VALUES ($1, $2, $3, $4) \
             RETURNING id, name, steps_json, created_by, created_at",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&name)
        .bind(&steps_json)
        .bind(&principal.user_id)
        .fetch_one(&mut *conn)
        .await?
    };
    tx.commit().await?;
    let item = template_row_to_json(&row)?;
    Ok(Json(json!({ "item": item })))
}

async fn delete_template(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    require_tracking_config_writer(&principal)?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let result = {
        let conn: &mut PgConnection = tx.tx_mut();
        sqlx::query("DELETE FROM sys_production_template WHERE id = $1")
            .bind(&id)
            .execute(&mut *conn)
            .await?
    };
    if result.rows_affected() == 0 {
        return Err(ServerError::NotFound(format!(
            "template alur '{id}' tidak ditemukan"
        )));
    }
    tx.commit().await?;
    Ok(Json(json!({ "deleted": id })))
}

async fn list_references(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let sales_rows = sqlx::query(
        "SELECT name, customer_name, delivery_date \
         FROM doc_sales_order ORDER BY creation DESC NULLS LAST, name DESC LIMIT 100",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut sales_orders = Vec::with_capacity(sales_rows.len());
    for row in &sales_rows {
        sales_orders.push(json!({
            "name": row.try_get::<String, _>("name")?,
            "customer_name": row.try_get::<Option<String>, _>("customer_name")?,
            "delivery_date": row.try_get::<Option<NaiveDate>, _>("delivery_date")?,
        }));
    }
    let work_rows = sqlx::query(
        "SELECT name, production_item, qty, sales_order, status \
         FROM doc_work_order ORDER BY creation DESC NULLS LAST, name DESC LIMIT 100",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut work_orders = Vec::with_capacity(work_rows.len());
    for row in &work_rows {
        let qty: Decimal = row.try_get("qty")?;
        work_orders.push(json!({
            "name": row.try_get::<String, _>("name")?,
            "production_item": row.try_get::<Option<String>, _>("production_item")?,
            "qty": qty.to_string(),
            "sales_order": row.try_get::<Option<String>, _>("sales_order")?,
            "status": row.try_get::<Option<String>, _>("status")?,
        }));
    }
    tx.commit().await?;
    Ok(Json(json!({
        "sales_orders": sales_orders,
        "work_orders": work_orders,
    })))
}

async fn list_orders(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let rows = sqlx::query(
        "SELECT * FROM sys_production_tracker \
         ORDER BY queue_no ASC, created_at DESC",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut items = Vec::with_capacity(rows.len());
    let mut disiapkan = 0usize;
    let mut berjalan = 0usize;
    let mut selesai = 0usize;
    let mut terkendala = 0usize;
    let mut pending_confirmation = 0usize;
    for row in &rows {
        let status: String = row.try_get("status")?;
        let pending: Option<Value> = row.try_get("pending_update_json")?;
        match status.as_str() {
            STATUS_DISIAPKAN => disiapkan += 1,
            STATUS_BERJALAN => berjalan += 1,
            STATUS_SELESAI => selesai += 1,
            STATUS_TERKENDALA => terkendala += 1,
            _ => {}
        }
        if pending.is_some() {
            pending_confirmation += 1;
        }
        items.push(tracker_row_to_json(row)?);
    }
    tx.commit().await?;
    let total = items.len();
    Ok(Json(json!({
        "items": items,
        "total": total,
        "summary": {
            "total": total,
            "disiapkan": disiapkan,
            "berjalan": berjalan,
            "selesai": selesai,
            "terkendala": terkendala,
            "pending_confirmation": pending_confirmation,
        },
    })))
}

async fn create_order(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<CreateOrderRequest>,
) -> Result<Json<Value>, ServerError> {
    require_tracking_operator(&principal)?;
    let customer_name =
        nonempty(req.customer_name).ok_or_else(|| validation("nama customer wajib diisi"))?;
    let product_name =
        nonempty(req.product_name).ok_or_else(|| validation("nama produk wajib diisi"))?;
    let qty = parse_decimal_field(req.qty.as_ref(), Decimal::ONE, "qty")?;
    if qty <= Decimal::ZERO {
        return Err(validation("qty harus lebih besar dari 0"));
    }
    let uom = nonempty(req.uom).unwrap_or_else(|| "Pcs".to_owned());
    let due_date = match nonempty(req.due_date) {
        Some(raw) => Some(
            NaiveDate::parse_from_str(&raw, "%Y-%m-%d")
                .map_err(|_| validation(format!("format tanggal deadline tidak valid: '{raw}'")))?,
        ),
        None => None,
    };
    let empty_steps = json!([]);
    let steps_json = normalize_steps(req.steps_json.as_ref(), &empty_steps)?;
    let first_step = steps_json
        .as_array()
        .and_then(|steps| steps.first())
        .cloned();
    let current_stage_id = first_step
        .as_ref()
        .and_then(|step| step.get("stage_id"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|id| !id.is_empty());
    let current_stage_name = first_step
        .as_ref()
        .and_then(|step| step.get("stage_name"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|name| !name.is_empty());
    let current_subprocess = first_step
        .as_ref()
        .and_then(|step| step.get("active_subprocess"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|sub| !sub.is_empty());
    let order_no = nonempty(req.order_no);
    let spk_no = nonempty(req.spk_no);
    let spk_issued = req.spk_issued.unwrap_or(false);

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let (order_id, row) = {
        let conn: &mut PgConnection = tx.tx_mut();
        let queue_no = match req.queue_no {
            Some(queue_no) if queue_no > 0 => queue_no,
            _ => {
                sqlx::query_scalar::<_, i32>(
                    "SELECT COALESCE(MAX(queue_no), 0) + 1 FROM sys_production_tracker",
                )
                .fetch_one(&mut *conn)
                .await?
            }
        };
        let order_id = Uuid::new_v4().to_string();
        let row = sqlx::query(
            "INSERT INTO sys_production_tracker \
                (id, queue_no, order_no, spk_no, spk_issued, customer_name, product_name, \
                 qty, uom, due_date, steps_json, current_stage_id, current_stage_name, \
                 current_subprocess, status, status_note, issue_alert, created_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, \
                     'disiapkan', '', FALSE, $15) \
             RETURNING *",
        )
        .bind(&order_id)
        .bind(queue_no)
        .bind(&order_no)
        .bind(&spk_no)
        .bind(spk_issued)
        .bind(&customer_name)
        .bind(&product_name)
        .bind(qty)
        .bind(&uom)
        .bind(due_date)
        .bind(&steps_json)
        .bind(&current_stage_id)
        .bind(&current_stage_name)
        .bind(&current_subprocess)
        .bind(&principal.user_id)
        .fetch_one(&mut *conn)
        .await?;
        insert_log(
            conn,
            &order_id,
            "created",
            current_stage_name.as_deref(),
            current_subprocess.as_deref(),
            Some(STATUS_DISIAPKAN),
            "",
            &principal.user_id,
            None,
        )
        .await?;
        (order_id, row)
    };
    tx.commit().await?;
    let item = tracker_row_to_json(&row)?;
    Ok(Json(json!({ "item": item, "id": order_id })))
}

async fn list_order_logs(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM sys_production_tracker WHERE id = $1)")
            .bind(&id)
            .fetch_one(&mut *conn)
            .await?;
    if !exists {
        return Err(ServerError::NotFound(format!(
            "order tracking '{id}' tidak ditemukan"
        )));
    }
    let rows = sqlx::query(
        "SELECT id, tracker_id, action, stage_name, subprocess, status, note, \
                actor_user_id, confirmed_by, created_at \
         FROM sys_production_tracker_log \
         WHERE tracker_id = $1 ORDER BY created_at ASC, id ASC",
    )
    .bind(&id)
    .fetch_all(&mut *conn)
    .await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        let created_at: DateTime<Utc> = row.try_get("created_at")?;
        items.push(json!({
            "id": row.try_get::<String, _>("id")?,
            "tracker_id": row.try_get::<String, _>("tracker_id")?,
            "action": row.try_get::<String, _>("action")?,
            "stage_name": row.try_get::<Option<String>, _>("stage_name")?,
            "subprocess": row.try_get::<Option<String>, _>("subprocess")?,
            "status": row.try_get::<Option<String>, _>("status")?,
            "note": row.try_get::<String, _>("note")?,
            "actor_user_id": row.try_get::<String, _>("actor_user_id")?,
            "confirmed_by": row.try_get::<Option<String>, _>("confirmed_by")?,
            "created_at": created_at,
        }));
    }
    tx.commit().await?;
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

async fn submit_order_update(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<UpdateOrderRequest>,
) -> Result<Json<Value>, ServerError> {
    require_tracking_operator(&principal)?;
    let status = normalize_status(&req.status)?;
    let note = req.note.clone().unwrap_or_default().trim().to_owned();
    if status == STATUS_TERKENDALA && note.is_empty() {
        return Err(bad_request(
            "Keterangan kendala wajib diisi saat status Terkendala",
        ));
    }
    let stage_id = nonempty(req.stage_id.clone());
    let requested_stage_name = nonempty(req.stage_name.clone());
    let subprocess = nonempty(req.subprocess.clone());

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let row = sqlx::query("SELECT * FROM sys_production_tracker WHERE id = $1 FOR UPDATE")
        .bind(&id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("order tracking '{id}' tidak ditemukan")))?;
    let existing_steps: Value = row.try_get("steps_json")?;

    let (master_stage_id, stage_name_from_master, head_user_id, head_role) =
        if stage_id.is_some() || requested_stage_name.is_some() {
            let stage_row = if let Some(stage_id) = &stage_id {
                sqlx::query(
                    "SELECT id, name, head_user_id, head_role \
                     FROM sys_production_stage WHERE id = $1",
                )
                .bind(stage_id)
                .fetch_optional(&mut *conn)
                .await?
            } else {
                sqlx::query(
                    "SELECT id, name, head_user_id, head_role \
                     FROM sys_production_stage WHERE name = $1",
                )
                .bind(requested_stage_name.as_deref())
                .fetch_optional(&mut *conn)
                .await?
            };
            match stage_row {
                Some(stage) => (
                    nonempty(stage.try_get::<Option<String>, _>("id")?),
                    nonempty(stage.try_get::<Option<String>, _>("name")?),
                    nonempty(stage.try_get::<Option<String>, _>("head_user_id")?),
                    nonempty(stage.try_get::<Option<String>, _>("head_role")?),
                ),
                None => (None, None, None, None),
            }
        } else {
            (None, None, None, None)
        };
    let effective_stage_id = stage_id.clone().or(master_stage_id);
    let stage_name = requested_stage_name.or(stage_name_from_master);

    let requested_steps = normalize_steps(req.steps_json.as_ref(), &existing_steps)?;
    let merged_steps = apply_step_update(
        &requested_steps,
        effective_stage_id.as_deref(),
        stage_name.as_deref().unwrap_or(""),
        subprocess.as_deref(),
        &status,
        &note,
    );

    let has_head = head_user_id.is_some() || head_role.is_some();
    let is_stage_head = head_user_id.as_deref() == Some(principal.user_id.as_str())
        || head_role
            .as_deref()
            .is_some_and(|role| principal.roles.iter().any(|owned| owned == role));
    let auto_confirm = !has_head || principal.tier.is_admin_server() || is_stage_head;

    if auto_confirm {
        let updated = sqlx::query(
            "UPDATE sys_production_tracker \
             SET current_stage_id = $2, current_stage_name = $3, current_subprocess = $4, \
                 status = $5, status_note = $6, issue_alert = $7, steps_json = $8, \
                 spk_issued = COALESCE($9, spk_issued), spk_no = COALESCE($10, spk_no), \
                 pending_update_json = NULL, pending_stage_id = NULL, \
                 pending_by = NULL, pending_at = NULL, updated_at = NOW() \
             WHERE id = $1 RETURNING *",
        )
        .bind(&id)
        .bind(&effective_stage_id)
        .bind(&stage_name)
        .bind(&subprocess)
        .bind(&status)
        .bind(&note)
        .bind(status == STATUS_TERKENDALA)
        .bind(&merged_steps)
        .bind(req.spk_issued)
        .bind(nonempty(req.spk_no.clone()))
        .fetch_one(&mut *conn)
        .await?;
        insert_log(
            conn,
            &id,
            "direct_updated",
            stage_name.as_deref(),
            subprocess.as_deref(),
            Some(&status),
            &note,
            &principal.user_id,
            None,
        )
        .await?;
        tx.commit().await?;
        let item = tracker_row_to_json(&updated)?;
        return Ok(Json(json!({
            "item": item,
            "auto_confirmed": true,
            "requires_confirmation": false,
        })));
    }

    let pending_payload = pending_payload_from_request(
        &UpdateOrderRequest {
            note: Some(note.clone()),
            status: status.clone(),
            ..req
        },
        effective_stage_id.as_deref(),
        stage_name.clone(),
        merged_steps,
    );
    let updated = if status == STATUS_TERKENDALA {
        sqlx::query(
            "UPDATE sys_production_tracker \
             SET pending_update_json = $2, pending_stage_id = $3, pending_by = $4, \
                 pending_at = NOW(), issue_alert = TRUE, status_note = $5, updated_at = NOW() \
             WHERE id = $1 RETURNING *",
        )
        .bind(&id)
        .bind(&pending_payload)
        .bind(&effective_stage_id)
        .bind(&principal.user_id)
        .bind(&note)
        .fetch_one(&mut *conn)
        .await?
    } else {
        sqlx::query(
            "UPDATE sys_production_tracker \
             SET pending_update_json = $2, pending_stage_id = $3, pending_by = $4, \
                 pending_at = NOW(), updated_at = NOW() \
             WHERE id = $1 RETURNING *",
        )
        .bind(&id)
        .bind(&pending_payload)
        .bind(&effective_stage_id)
        .bind(&principal.user_id)
        .fetch_one(&mut *conn)
        .await?
    };
    let action = if status == STATUS_TERKENDALA {
        "issue_flagged"
    } else {
        "submitted"
    };
    insert_log(
        conn,
        &id,
        action,
        stage_name.as_deref(),
        subprocess.as_deref(),
        Some(&status),
        &note,
        &principal.user_id,
        None,
    )
    .await?;
    tx.commit().await?;
    let item = tracker_row_to_json(&updated)?;
    Ok(Json(json!({
        "item": item,
        "auto_confirmed": false,
        "requires_confirmation": true,
    })))
}

async fn confirm_order_update(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<ConfirmRequest>,
) -> Result<Json<Value>, ServerError> {
    let decision = req.decision.trim().to_ascii_lowercase();
    if decision != "approve" && decision != "reject" {
        return Err(validation(
            "keputusan konfirmasi harus 'approve' atau 'reject'",
        ));
    }
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let row = sqlx::query("SELECT * FROM sys_production_tracker WHERE id = $1 FOR UPDATE")
        .bind(&id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("order tracking '{id}' tidak ditemukan")))?;
    let pending_value: Option<Value> = row.try_get("pending_update_json")?;
    let Some(pending_value) = pending_value else {
        return Err(ServerError::Conflict(
            "tidak ada update proses yang menunggu konfirmasi".to_owned(),
        ));
    };
    let pending_stage_id: Option<String> = row.try_get("pending_stage_id")?;
    let existing_steps: Value = row.try_get("steps_json")?;
    let current_status: String = row.try_get("status")?;
    let current_note: String = row.try_get("status_note")?;

    let (pending_head_user, pending_head_role, pending_stage_name) =
        if let Some(stage_id) = pending_stage_id.as_deref().filter(|s| !s.is_empty()) {
            let stage_row = sqlx::query(
                "SELECT name, head_user_id, head_role FROM sys_production_stage WHERE id = $1",
            )
            .bind(stage_id)
            .fetch_optional(&mut *conn)
            .await?;
            match stage_row {
                Some(stage) => (
                    nonempty(stage.try_get::<Option<String>, _>("head_user_id")?),
                    nonempty(stage.try_get::<Option<String>, _>("head_role")?),
                    nonempty(stage.try_get::<Option<String>, _>("name")?),
                ),
                None => (None, None, None),
            }
        } else {
            (None, None, None)
        };
    let is_stage_head = pending_head_user.as_deref() == Some(principal.user_id.as_str())
        || pending_head_role
            .as_deref()
            .is_some_and(|role| principal.roles.iter().any(|owned| owned == role));
    let is_admin_backup = matches!(
        principal.tier,
        UserTier::Tier0AdminServer | UserTier::Tier1AdminOps
    );
    if !is_stage_head && !is_admin_backup {
        return Err(ServerError::Forbidden(
            "Hanya Kepala Divisi tahap terkait atau Admin Operasional/Server yang dapat mengonfirmasi update ini"
                .to_owned(),
        ));
    }

    if decision == "approve" {
        let applied = parse_pending_update(
            &pending_value,
            pending_stage_id.as_deref(),
            &existing_steps,
            pending_stage_name.as_deref(),
        )?;
        let final_steps = apply_step_update(
            &applied.steps_json,
            applied.stage_id.as_deref(),
            applied.stage_name.as_deref().unwrap_or(""),
            applied.subprocess.as_deref(),
            &applied.status,
            &applied.note,
        );
        let updated = sqlx::query(
            "UPDATE sys_production_tracker \
             SET current_stage_id = $2, current_stage_name = $3, current_subprocess = $4, \
                 status = $5, status_note = $6, issue_alert = $7, steps_json = $8, \
                 spk_issued = COALESCE($9, spk_issued), spk_no = COALESCE($10, spk_no), \
                 pending_update_json = NULL, pending_stage_id = NULL, \
                 pending_by = NULL, pending_at = NULL, updated_at = NOW() \
             WHERE id = $1 RETURNING *",
        )
        .bind(&id)
        .bind(&applied.stage_id)
        .bind(&applied.stage_name)
        .bind(&applied.subprocess)
        .bind(&applied.status)
        .bind(&applied.note)
        .bind(applied.status == STATUS_TERKENDALA)
        .bind(&final_steps)
        .bind(applied.spk_issued)
        .bind(&applied.spk_no)
        .fetch_one(&mut *conn)
        .await?;
        insert_log(
            conn,
            &id,
            "confirmed",
            applied.stage_name.as_deref(),
            applied.subprocess.as_deref(),
            Some(&applied.status),
            &applied.note,
            &principal.user_id,
            Some(&principal.user_id),
        )
        .await?;
        tx.commit().await?;
        let item = tracker_row_to_json(&updated)?;
        return Ok(Json(json!({ "item": item, "decision": "approve" })));
    }

    let pending_info = parse_pending_update(
        &pending_value,
        pending_stage_id.as_deref(),
        &existing_steps,
        pending_stage_name.as_deref(),
    )?;
    let rejection_note =
        nonempty(req.note).unwrap_or_else(|| "Ditolak oleh Kepala Divisi".to_owned());
    let reset_issue =
        pending_info.status == STATUS_TERKENDALA && current_status != STATUS_TERKENDALA;
    let note_after_reject = if reset_issue && current_note == pending_info.note {
        ""
    } else {
        current_note.as_str()
    };
    let issue_after_reject = if reset_issue {
        false
    } else {
        current_status == STATUS_TERKENDALA
    };
    let updated = sqlx::query(
        "UPDATE sys_production_tracker \
         SET pending_update_json = NULL, pending_stage_id = NULL, \
             pending_by = NULL, pending_at = NULL, \
             issue_alert = $2, status_note = $3, updated_at = NOW() \
         WHERE id = $1 RETURNING *",
    )
    .bind(&id)
    .bind(issue_after_reject)
    .bind(note_after_reject)
    .fetch_one(&mut *conn)
    .await?;
    insert_log(
        conn,
        &id,
        "rejected",
        pending_info.stage_name.as_deref(),
        pending_info.subprocess.as_deref(),
        Some(&pending_info.status),
        &rejection_note,
        &principal.user_id,
        Some(&principal.user_id),
    )
    .await?;
    tx.commit().await?;
    let item = tracker_row_to_json(&updated)?;
    Ok(Json(json!({ "item": item, "decision": "reject" })))
}
