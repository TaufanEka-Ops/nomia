//! Quality Management routes and `quality_inspection` lifecycle (Tahap 3-F).
//!
//! Provides reading evaluation for `quality_inspection`, procedure tree lookup,
//! non-conformance resolution into corrective/preventive actions, goal reviews,
//! and a company-scoped quality summary.

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use chrono::Utc;
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::{PgConnection, Row};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::{CancelOutcome, SubmitOutcome, ensure_company_allowed, ensure_policy};

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

pub(crate) fn is_quality_lifecycle_slug(slug: &str) -> bool {
    slug == "quality_inspection"
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct QualityReadingEvaluation {
    pub parameter: String,
    pub value: Option<String>,
    pub status: String,
}

fn parse_reading_value(row: &sqlx::postgres::PgRow) -> Result<Option<String>, ServerError> {
    for field in [
        "reading_value",
        "value",
        "reading_1",
        "reading_2",
        "reading_3",
        "reading_4",
        "reading_5",
    ] {
        if let Ok(Some(value)) = row.try_get::<Option<String>, _>(field) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Ok(Some(trimmed.to_owned()));
            }
        }
    }
    Ok(None)
}

fn evaluate_readings(
    rows: &[sqlx::postgres::PgRow],
) -> Result<(String, Vec<QualityReadingEvaluation>), ServerError> {
    let mut overall = "Accepted";
    let mut evaluations = Vec::with_capacity(rows.len());
    for row in rows {
        let specification: Option<String> = row.try_get("specification")?;
        let numeric: bool = row.try_get("numeric").unwrap_or(false);
        let value = parse_reading_value(row)?;
        let min_value: Option<Decimal> = row.try_get("min_value")?;
        let max_value: Option<Decimal> = row.try_get("max_value")?;
        let existing_status: Option<String> = row.try_get("status").ok().flatten();
        let mut status = existing_status
            .filter(|value| value == "Accepted" || value == "Rejected")
            .unwrap_or_else(|| "Accepted".to_owned());
        if numeric && let Some(raw) = value.as_deref() {
            let parsed = raw.parse::<Decimal>().map_err(|_| {
                validation(format!(
                    "reading_value numerik '{raw}' tidak valid untuk parameter '{}'",
                    specification.as_deref().unwrap_or("?")
                ))
            })?;
            if min_value.is_some_and(|min| parsed < min)
                || max_value.is_some_and(|max| parsed > max)
            {
                status = "Rejected".to_owned();
            }
        }
        if status == "Rejected" {
            overall = "Rejected";
        }
        evaluations.push(QualityReadingEvaluation {
            parameter: specification.unwrap_or_default(),
            value,
            status,
        });
    }
    Ok((overall.to_owned(), evaluations))
}

async fn load_inspection(
    conn: &mut PgConnection,
    name: &str,
    for_update: bool,
) -> Result<sqlx::postgres::PgRow, ServerError> {
    let lock = if for_update { " FOR UPDATE" } else { "" };
    sqlx::query(&format!(
        "SELECT name, company, status, docstatus FROM doc_quality_inspection \
         WHERE name = $1{lock}"
    ))
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Quality Inspection '{name}' tidak ditemukan")))
}

pub(crate) async fn submit_quality_inspection_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    let header = load_inspection(&mut *conn, name, true).await?;
    let company: Option<String> = header.try_get("company")?;
    if let Some(company) = company.as_deref().filter(|value| !value.trim().is_empty()) {
        ensure_company_allowed(principal, company)?;
    }
    let docstatus: i16 = header.try_get("docstatus")?;
    if docstatus != 0 {
        return Err(ServerError::Conflict(format!(
            "Quality Inspection '{name}' berstatus {docstatus} (harus draft)"
        )));
    }
    let rows = sqlx::query(
        "SELECT specification, numeric, status, value, reading_value, \
                reading_1, reading_2, reading_3, reading_4, reading_5, \
                min_value, max_value \
         FROM doc_quality_inspection_reading \
         WHERE parent = $1 AND parentfield = 'readings' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let (status, _) = evaluate_readings(&rows)?;
    sqlx::query(
        "UPDATE doc_quality_inspection \
         SET status = $2, docstatus = 1, modified = NOW(), modified_by = $3 \
         WHERE name = $1",
    )
    .bind(name)
    .bind(&status)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    Ok(SubmitOutcome {
        voucher_type: "Quality Inspection".to_owned(),
        voucher_no: name.to_owned(),
        stock_ledger_entries: 0,
        gl_entries: 0,
        repost_queued: 0,
    })
}

pub(crate) async fn cancel_quality_inspection_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let header = load_inspection(&mut *conn, name, true).await?;
    let company: Option<String> = header.try_get("company")?;
    if let Some(company) = company.as_deref().filter(|value| !value.trim().is_empty()) {
        ensure_company_allowed(principal, company)?;
    }
    let docstatus: i16 = header.try_get("docstatus")?;
    if docstatus != 1 {
        return Err(ServerError::Conflict(format!(
            "Quality Inspection '{name}' berstatus {docstatus} (harus submitted)"
        )));
    }
    sqlx::query(
        "UPDATE doc_quality_inspection \
         SET status = 'Cancelled', docstatus = 2, modified = NOW(), modified_by = $2 \
         WHERE name = $1",
    )
    .bind(name)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    Ok(CancelOutcome {
        voucher_type: "Quality Inspection".to_owned(),
        voucher_no: name.to_owned(),
        cancelled_sle: 0,
        reversed_gl: 0,
    })
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/quality/procedures", get(list_procedures))
        .route("/api/v1/quality/procedures/tree", get(list_procedures))
        .route(
            "/api/v1/quality/inspections/{name}/evaluate",
            post(evaluate_inspection),
        )
        .route(
            "/api/v1/quality/non-conformances/{name}/resolve",
            post(resolve_non_conformance),
        )
        .route("/api/v1/quality/goals/{name}/review", post(review_goal))
        .route("/api/v1/quality/summary", get(quality_summary))
}

async fn list_procedures(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "quality_procedure",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, quality_procedure_name, parent_quality_procedure, lft, rgt, is_group \
         FROM doc_quality_procedure ORDER BY lft, name",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(json!({
            "name": row.try_get::<String, _>("name")?,
            "quality_procedure_name": row.try_get::<Option<String>, _>("quality_procedure_name")?,
            "parent_quality_procedure": row.try_get::<Option<String>, _>("parent_quality_procedure")?,
            "lft": row.try_get::<i32, _>("lft")?,
            "rgt": row.try_get::<i32, _>("rgt")?,
            "is_group": row.try_get::<bool, _>("is_group")?,
        }));
    }
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

async fn evaluate_inspection(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "quality_inspection",
        PermissionAction::Write,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let header = load_inspection(conn, &name, true).await?;
    let company: Option<String> = header.try_get("company")?;
    if let Some(company) = company.as_deref().filter(|value| !value.trim().is_empty()) {
        ensure_company_allowed(&principal, company)?;
    }
    let rows = sqlx::query(
        "SELECT specification, numeric, status, value, reading_value, \
                reading_1, reading_2, reading_3, reading_4, reading_5, \
                min_value, max_value \
         FROM doc_quality_inspection_reading \
         WHERE parent = $1 AND parentfield = 'readings' ORDER BY idx, name",
    )
    .bind(&name)
    .fetch_all(&mut *conn)
    .await?;
    let (status, evaluations) = evaluate_readings(&rows)?;
    let docstatus: i16 = header.try_get("docstatus")?;
    if docstatus == 0 {
        sqlx::query(
            "UPDATE doc_quality_inspection SET status = $2, modified = NOW(), \
                    modified_by = $3 WHERE name = $1",
        )
        .bind(&name)
        .bind(&status)
        .bind(&principal.user_id)
        .execute(&mut *conn)
        .await?;
    }
    tx.commit().await?;
    Ok(Json(json!({
        "name": name,
        "status": status,
        "readings": evaluations,
    })))
}

#[derive(Debug, Default, Deserialize)]
struct ResolveNonConformanceRequest {
    #[serde(default)]
    process_owner: Option<String>,
    #[serde(default)]
    corrective_action: Option<String>,
    #[serde(default)]
    preventive_action: Option<String>,
}

async fn resolve_non_conformance(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<ResolveNonConformanceRequest>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "non_conformance",
        PermissionAction::Write,
    )
    .await?;
    ensure_policy(
        &state,
        &principal,
        "quality_action",
        PermissionAction::Create,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let row = sqlx::query(
        "SELECT subject, procedure, process_owner, status, corrective_action, \
                preventive_action FROM doc_non_conformance WHERE name = $1 FOR UPDATE",
    )
    .bind(&name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Non Conformance '{name}' tidak ditemukan")))?;
    let procedure: Option<String> = row.try_get("procedure")?;
    let process_owner = nonempty(body.process_owner).or(nonempty(row.try_get("process_owner")?));
    let corrective = nonempty(body.corrective_action)
        .or(nonempty(row.try_get("corrective_action")?))
        .unwrap_or_else(|| format!("Tindakan korektif untuk {name}"));
    let preventive = nonempty(body.preventive_action)
        .or(nonempty(row.try_get("preventive_action")?))
        .unwrap_or_else(|| format!("Tindakan preventif untuk {name}"));
    sqlx::query(
        "UPDATE doc_non_conformance \
         SET status = 'Resolved', process_owner = COALESCE($2, process_owner), \
             corrective_action = $3, preventive_action = $4, modified = NOW(), \
             modified_by = $5 \
         WHERE name = $1",
    )
    .bind(&name)
    .bind(&process_owner)
    .bind(&corrective)
    .bind(&preventive)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    let mut actions = Vec::new();
    for (kind, suffix) in [("Corrective", "CORR"), ("Preventive", "PREV")] {
        let action_name: String = format!("QA-{name}-{suffix}").chars().take(140).collect();
        let existing: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM doc_quality_action WHERE name = $1)")
                .bind(&action_name)
                .fetch_one(&mut *conn)
                .await?;
        if !existing {
            sqlx::query(
                "INSERT INTO doc_quality_action \
                    (name, corrective_preventive, status, date, procedure, owner, modified_by) \
                 VALUES ($1, $2, 'Open', $3, $4, $5, $5)",
            )
            .bind(&action_name)
            .bind(kind)
            .bind(Utc::now().date_naive())
            .bind(&procedure)
            .bind(&principal.user_id)
            .execute(&mut *conn)
            .await?;
        }
        actions.push(action_name);
    }
    tx.commit().await?;
    Ok(Json(json!({
        "name": name,
        "status": "Resolved",
        "actions": actions,
    })))
}

#[derive(Debug, Default, Deserialize)]
struct ReviewGoalRequest {
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    additional_information: Option<String>,
}

async fn review_goal(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<ReviewGoalRequest>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "quality_goal", PermissionAction::Read).await?;
    ensure_policy(
        &state,
        &principal,
        "quality_review",
        PermissionAction::Create,
    )
    .await?;
    let status = match body.status.as_deref().map(str::trim) {
        None | Some("") => "Passed",
        Some("Passed") => "Passed",
        Some("Failed") => "Failed",
        Some("Open") => "Open",
        Some(other) => {
            return Err(validation(format!(
                "status review '{other}' tidak valid (Open/Passed/Failed)"
            )));
        }
    };
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let goal =
        sqlx::query("SELECT goal, procedure FROM doc_quality_goal WHERE name = $1 FOR UPDATE")
            .bind(&name)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| {
                ServerError::NotFound(format!("Quality Goal '{name}' tidak ditemukan"))
            })?;
    let procedure: Option<String> = goal.try_get("procedure")?;
    let review_name: String = format!("QR-{name}-{}", Utc::now().timestamp_micros())
        .chars()
        .take(140)
        .collect();
    let date = Utc::now().date_naive();
    sqlx::query(
        "INSERT INTO doc_quality_review \
            (name, goal, date, procedure, status, additional_information, owner, modified_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)",
    )
    .bind(&review_name)
    .bind(&name)
    .bind(date)
    .bind(&procedure)
    .bind(status)
    .bind(&body.additional_information)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    tx.commit().await?;
    Ok(Json(json!({
        "name": review_name,
        "goal": name,
        "status": status,
        "date": date.to_string(),
    })))
}

async fn quality_summary(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "quality_inspection",
        PermissionAction::Read,
    )
    .await?;
    ensure_policy(
        &state,
        &principal,
        "non_conformance",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let inspections = sqlx::query(
        "SELECT COALESCE(status, 'Unknown') AS status, COUNT(*) AS total \
         FROM doc_quality_inspection GROUP BY COALESCE(status, 'Unknown') \
         ORDER BY status",
    )
    .fetch_all(&mut *conn)
    .await?;
    let non_conformances = sqlx::query(
        "SELECT COALESCE(status, 'Unknown') AS status, COUNT(*) AS total \
         FROM doc_non_conformance GROUP BY COALESCE(status, 'Unknown') ORDER BY status",
    )
    .fetch_all(&mut *conn)
    .await?;
    let actions = sqlx::query(
        "SELECT COALESCE(status, 'Unknown') AS status, COUNT(*) AS total \
         FROM doc_quality_action GROUP BY COALESCE(status, 'Unknown') ORDER BY status",
    )
    .fetch_all(&mut *conn)
    .await?;
    let goals: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM doc_quality_goal")
        .fetch_one(&mut *conn)
        .await?;
    tx.commit().await?;
    let as_map = |rows: &[sqlx::postgres::PgRow]| -> Result<Map<String, Value>, ServerError> {
        let mut map = Map::new();
        for row in rows {
            let status: String = row.try_get("status")?;
            let total: i64 = row.try_get("total")?;
            map.insert(status, json!(total));
        }
        Ok(map)
    };
    Ok(Json(json!({
        "inspections": as_map(&inspections)?,
        "non_conformances": as_map(&non_conformances)?,
        "actions": as_map(&actions)?,
        "goals_total": goals,
    })))
}
