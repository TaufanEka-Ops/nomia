//! CoreTax NSFP pool: import, `FOR UPDATE SKIP LOCKED` allocation, and status counts.

use axum::Json;
use axum::extract::State;
use axum::routing::{get, post};
use countimo_coretax::{CoreTaxBatch, CoreTaxEngine, CoreTaxSchemaVersion};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::ensure_policy;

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
        .route("/api/v1/coretax/batches/store", post(store_batch_handler))
        .route("/api/v1/coretax/batches/{name}/xml", get(load_batch_xml))
}

/// Imports NSFP numbers into the company pool (`status = 'Available'`).
pub async fn import_nsfp(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &NsfpImportRequest,
) -> Result<usize, ServerError> {
    ensure_company(principal, &body.company)?;
    ensure_policy(
        state,
        principal,
        "tax_invoice_number",
        PermissionAction::Create,
    )
    .await?;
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
    ensure_policy(
        state,
        principal,
        "tax_invoice_number",
        PermissionAction::Write,
    )
    .await?;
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
    ensure_policy(
        state,
        principal,
        "tax_invoice_number",
        PermissionAction::Read,
    )
    .await?;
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

async fn validate_batch(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(batch): Json<CoreTaxBatch>,
) -> Result<Json<Value>, ServerError> {
    ensure_company(&principal, &batch.company)?;
    ensure_policy(
        &state,
        &principal,
        "coretax_xml_exporter",
        PermissionAction::Read,
    )
    .await?;
    validate_batch_payload(&batch)
        .map(Json)
        .map_err(ServerError::Validation)
}

async fn export_batch(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(batch): Json<CoreTaxBatch>,
) -> Result<Json<Value>, ServerError> {
    ensure_company(&principal, &batch.company)?;
    ensure_policy(
        &state,
        &principal,
        "coretax_xml_exporter",
        PermissionAction::Export,
    )
    .await?;
    export_batch_payload(&batch)
        .map(Json)
        .map_err(ServerError::Validation)
}

#[derive(Debug, Clone, Deserialize)]
pub struct StoreBatchRequest {
    pub name: String,
    pub batch: CoreTaxBatch,
}

/// Validates/exports a batch and persists the XML as a company asset (`kind = coretax_xml`).
pub async fn store_batch(
    state: &AppState,
    principal: &AuthPrincipal,
    request: &StoreBatchRequest,
) -> Result<Value, ServerError> {
    ensure_company(principal, &request.batch.company)?;
    ensure_policy(
        state,
        principal,
        "coretax_xml_exporter",
        PermissionAction::Write,
    )
    .await?;
    let exported = export_batch_payload(&request.batch).map_err(ServerError::Validation)?;
    let xml = exported["xml"].as_str().unwrap_or_default().to_owned();
    let sha = exported["sha256"].as_str().unwrap_or_default().to_owned();
    let filename = format!("{}.xml", request.name);
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    sqlx::query(
        "DELETE FROM sys_company_asset WHERE company = $1 AND kind = 'coretax_xml' AND filename = $2",
    )
    .bind(&request.batch.company)
    .bind(&filename)
    .execute(&mut **tx.tx_mut())
    .await?;
    sqlx::query(
        "INSERT INTO sys_company_asset \
            (asset_id, company, kind, filename, mime_type, sha256_hex, byte_size, data, created_by) \
         VALUES (gen_random_uuid(), $1, 'coretax_xml', $2, 'application/xml', $3, $4, $5, $6)",
    )
    .bind(&request.batch.company)
    .bind(&filename)
    .bind(&sha)
    .bind(xml.len() as i32)
    .bind(xml.as_bytes())
    .bind(&principal.user_id)
    .execute(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    Ok(json!({
        "name": request.name,
        "filename": filename,
        "sha256": sha,
        "xml": xml,
    }))
}

/// Loads a stored CoreTax XML batch asset.
pub async fn load_stored_batch(
    state: &AppState,
    principal: &AuthPrincipal,
    company: &str,
    name: &str,
) -> Result<Value, ServerError> {
    ensure_company(principal, company)?;
    ensure_policy(
        state,
        principal,
        "coretax_xml_exporter",
        PermissionAction::Read,
    )
    .await?;
    let filename = format!("{name}.xml");
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let row = sqlx::query(
        "SELECT filename, sha256_hex, data FROM sys_company_asset \
         WHERE company = $1 AND kind = 'coretax_xml' AND filename = $2 \
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(company)
    .bind(&filename)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("batch CoreTax '{name}'")))?;
    tx.commit().await?;
    let data: Vec<u8> = Row::try_get(&row, "data")?;
    Ok(json!({
        "filename": Row::try_get::<String, _>(&row, "filename")?,
        "sha256": Row::try_get::<String, _>(&row, "sha256_hex")?,
        "xml": String::from_utf8_lossy(&data),
    }))
}

async fn store_batch_handler(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(request): Json<StoreBatchRequest>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(store_batch(&state, &principal, &request).await?))
}

async fn load_batch_xml(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    axum::extract::Path(name): axum::extract::Path<String>,
    axum::extract::Query(query): axum::extract::Query<NsfpStatusQuery>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(
        load_stored_batch(&state, &principal, &query.company, &name).await?,
    ))
}
