//! CoreTax NSFP pool: import, `FOR UPDATE SKIP LOCKED` allocation, and status counts.

use axum::Json;
use axum::extract::State;
use axum::routing::{get, post};
use countimo_coretax::{CoreTaxBatch, CoreTaxEngine, CoreTaxSchemaVersion};
use countimo_rbac::AuthorizedTx;
use countimo_types::AuthPrincipal;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;

#[derive(Debug, Clone, Deserialize)]
pub struct NsfpImportRequest {
    pub company: String,
    pub numbers: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NsfpAllocateRequest {
    pub company: String,
    #[serde(default = "default_count")]
    pub count: usize,
    pub linked_si: Option<String>,
}

fn default_count() -> usize {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct NsfpStatusQuery {
    pub company: String,
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/coretax/nsfp/import", post(import_numbers))
        .route("/api/v1/coretax/nsfp/allocate", post(allocate_numbers))
        .route("/api/v1/coretax/nsfp/status", get(status))
        .route("/api/v1/coretax/batches/validate", post(validate_batch))
        .route("/api/v1/coretax/batches/export-xml", post(export_batch))
}

/// Imports NSFP numbers into the company pool (`status = 'Available'`).
pub async fn import_nsfp(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &NsfpImportRequest,
) -> Result<usize, ServerError> {
    ensure_company(principal, &body.company)?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let mut inserted = 0usize;
    for number in &body.numbers {
        let trimmed = number.trim();
        if trimmed.is_empty() {
            continue;
        }
        let result = sqlx::query(
            "INSERT INTO doc_tax_invoice_number \
                (name, company, tax_invoice_number, tax_invoice_number_formatted, status) \
             VALUES ($1, $2, $1, $1, 'Available') \
             ON CONFLICT (name) DO NOTHING",
        )
        .bind(trimmed)
        .bind(&body.company)
        .execute(&mut **tx.tx_mut())
        .await?;
        inserted += result.rows_affected() as usize;
    }
    tx.commit().await?;
    Ok(inserted)
}

/// Allocates up to `count` NSFP numbers atomically with `FOR UPDATE SKIP LOCKED`.
pub async fn allocate_nsfp(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &NsfpAllocateRequest,
) -> Result<Vec<String>, ServerError> {
    ensure_company(principal, &body.company)?;
    let count = body.count.clamp(1, 100) as i64;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT name FROM doc_tax_invoice_number \
         WHERE company = $1 AND status = 'Available' \
         ORDER BY tax_invoice_number_formatted, name \
         FOR UPDATE SKIP LOCKED LIMIT $2",
    )
    .bind(&body.company)
    .bind(count)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    let mut numbers = Vec::with_capacity(rows.len());
    for row in &rows {
        let name: String = sqlx::Row::try_get(row, "name")?;
        sqlx::query(
            "UPDATE doc_tax_invoice_number \
             SET status = 'Used', linked_si = $2, linked_datetime = NOW(), modified = NOW() \
             WHERE name = $1",
        )
        .bind(&name)
        .bind(&body.linked_si)
        .execute(&mut **tx.tx_mut())
        .await?;
        numbers.push(name);
    }
    tx.commit().await?;
    Ok(numbers)
}

/// Counts available/used NSFP rows for a company.
pub async fn nsfp_status(
    state: &AppState,
    principal: &AuthPrincipal,
    company: &str,
) -> Result<Value, ServerError> {
    ensure_company(principal, company)?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT status, COUNT(*) AS total FROM doc_tax_invoice_number \
         WHERE company = $1 GROUP BY status",
    )
    .bind(company)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let mut available = 0i64;
    let mut used = 0i64;
    let mut other = 0i64;
    for row in rows {
        let status: Option<String> = sqlx::Row::try_get(&row, "status")?;
        let total: i64 = sqlx::Row::try_get(&row, "total")?;
        match status.as_deref() {
            Some("Available") => available = total,
            Some("Used") => used = total,
            _ => other += total,
        }
    }
    Ok(json!({ "company": company, "available": available, "used": used, "other": other }))
}

fn ensure_company(principal: &AuthPrincipal, company: &str) -> Result<(), ServerError> {
    if principal.tier.is_admin_server()
        || principal
            .allowed_companies
            .iter()
            .any(|allowed| allowed == company)
    {
        Ok(())
    } else {
        Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{company}'"
        )))
    }
}

async fn import_numbers(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<NsfpImportRequest>,
) -> Result<Json<Value>, ServerError> {
    let inserted = import_nsfp(&state, &principal, &body).await?;
    Ok(Json(json!({ "inserted": inserted })))
}

async fn allocate_numbers(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<NsfpAllocateRequest>,
) -> Result<Json<Value>, ServerError> {
    let numbers = allocate_nsfp(&state, &principal, &body).await?;
    Ok(Json(json!({ "numbers": numbers })))
}

async fn status(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    axum::extract::Query(query): axum::extract::Query<NsfpStatusQuery>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(nsfp_status(&state, &principal, &query.company).await?))
}

/// Validates a CoreTax batch and returns its summary.
pub fn validate_batch_payload(batch: &CoreTaxBatch) -> Result<serde_json::Value, String> {
    let summary = CoreTaxEngine
        .validate_batch(batch)
        .map_err(|err| err.to_string())?;
    serde_json::to_value(summary).map_err(|err| err.to_string())
}

/// Validates then exports a CoreTax batch as `<TaxInvoiceBulk>` XML V1 with SHA-256.
pub fn export_batch_payload(batch: &CoreTaxBatch) -> Result<serde_json::Value, String> {
    let output = CoreTaxEngine
        .export_xml(batch, CoreTaxSchemaVersion::V1)
        .map_err(|err| err.to_string())?;
    let sha256 = format!("{:x}", Sha256::digest(output.xml.as_bytes()));
    Ok(json!({
        "schema_version": output.schema_version,
        "invoice_count": output.invoice_count,
        "total_tax_base": output.total_tax_base,
        "total_vat": output.total_vat,
        "sha256": sha256,
        "xml": output.xml,
    }))
}

async fn validate_batch(Json(batch): Json<CoreTaxBatch>) -> Result<Json<Value>, ServerError> {
    validate_batch_payload(&batch)
        .map(Json)
        .map_err(ServerError::Validation)
}

async fn export_batch(Json(batch): Json<CoreTaxBatch>) -> Result<Json<Value>, ServerError> {
    export_batch_payload(&batch)
        .map(Json)
        .map_err(ServerError::Validation)
}
