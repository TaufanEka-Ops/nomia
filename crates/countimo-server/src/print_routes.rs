//! Print routes: format catalog, RLS logo assets, and PDF/ESC-POS/HTML rendering.

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use base64::Engine;
use countimo_print::image::detect_logo_format;
use countimo_print::presets;
use countimo_print::{
    LineItem, PrintDocument, PrintEngine, PrintError, PrintLayoutSpec, SheetData,
};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, Money, PermissionAction, Quantity};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::{ensure_policy, load_stored_document};

const MAX_LOGO_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize)]
pub struct LogoUploadRequest {
    pub company: String,
    pub filename: String,
    /// Base64-encoded PNG/JPEG (<= 2 MB).
    pub data_base64: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LogoQuery {
    pub company: String,
}

/// Rendered output kind.
pub enum RenderedPrint {
    Preview(String),
    Pdf(Vec<u8>),
    Escpos(Vec<u8>),
}

/// Router for `/api/v1/print/*`.
pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/print/formats", get(list_formats))
        .route(
            "/api/v1/print/assets/logo",
            get(get_logo_handler).post(upload_logo_handler),
        )
        .route("/api/v1/print/{slug}/{name}/{action}", post(render_handler))
}

async fn list_formats(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, doc_type, paper_size, standard, disabled FROM doc_print_format \
         ORDER BY name LIMIT 200",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.get::<String, _>("name"),
                "doc_type": row.get::<Option<String>, _>("doc_type"),
                "paper_size": row.get::<Option<String>, _>("paper_size"),
                "standard": row.get::<Option<String>, _>("standard"),
                "disabled": row.get::<bool, _>("disabled"),
            })
        })
        .collect();
    Ok(Json(json!({ "items": items, "total": items.len() })))
}

/// Uploads/replaces the company logo in `sys_company_asset` (RLS enforced).
pub async fn upload_logo(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &LogoUploadRequest,
) -> Result<Value, ServerError> {
    if !principal
        .allowed_companies
        .iter()
        .any(|company| company == &body.company)
        && !principal.tier.is_admin_server()
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{}'",
            body.company
        )));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(body.data_base64.trim())
        .map_err(|err| ServerError::Validation(format!("base64 tidak valid: {err}")))?;
    if bytes.len() > MAX_LOGO_BYTES {
        return Err(ServerError::Validation(
            "logo melebihi batas 2 MB".to_owned(),
        ));
    }
    let format = detect_logo_format(&bytes)
        .map_err(|err: PrintError| ServerError::Validation(err.to_string()))?;
    let mime = match format {
        countimo_print::image::LogoFormat::Png => "image/png",
        countimo_print::image::LogoFormat::Jpeg => "image/jpeg",
    };
    let sha = format!("{:x}", Sha256::digest(&bytes));
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let asset_id: String = sqlx::query_scalar(
        "INSERT INTO sys_company_asset \
            (asset_id, company, kind, filename, mime_type, sha256_hex, byte_size, data, created_by) \
         VALUES (gen_random_uuid(), $1, 'logo', $2, $3, $4, $5, $6, $7) \
         RETURNING asset_id::text",
    )
    .bind(&body.company)
    .bind(&body.filename)
    .bind(mime)
    .bind(&sha)
    .bind(bytes.len() as i32)
    .bind(&bytes)
    .bind(&principal.user_id)
    .fetch_one(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    Ok(json!({
        "asset_id": asset_id,
        "sha256_hex": sha,
        "byte_size": bytes.len(),
        "mime_type": mime,
    }))
}

/// Loads the latest logo for `company`, or `None`.
pub async fn load_logo(
    state: &AppState,
    principal: &AuthPrincipal,
    company: &str,
) -> Result<Option<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let row = sqlx::query(
        "SELECT filename, mime_type, data FROM sys_company_asset \
         WHERE company = $1 AND kind = 'logo' ORDER BY created_at DESC LIMIT 1",
    )
    .bind(company)
    .fetch_optional(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    Ok(row.map(|row| {
        let data: Vec<u8> = row.get("data");
        json!({
            "filename": row.get::<String, _>("filename"),
            "mime_type": row.get::<String, _>("mime_type"),
            "data_base64": base64::engine::general_purpose::STANDARD.encode(data),
        })
    }))
}

fn layout_for(slug: &str) -> PrintLayoutSpec {
    match slug {
        "delivery_note" => presets::delivery_note(),
        "purchase_receipt" => presets::purchase_order(),
        "stock_entry" => presets::work_order_slip(),
        _ => presets::sales_invoice(),
    }
}

fn title_for(slug: &str) -> &'static str {
    match slug {
        "delivery_note" => "Surat Jalan",
        "purchase_receipt" => "Penerimaan Barang",
        "stock_entry" => "Mutasi Stok",
        _ => "Faktur Penjualan",
    }
}

/// Renders a stored document (`preview`, `pdf`, or `escpos`).
pub async fn render_document(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
    action: &str,
) -> Result<RenderedPrint, ServerError> {
    ensure_policy(state, principal, slug, PermissionAction::Print).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let stored = load_stored_document(tx.tx_mut(), slug, name).await?;
    tx.commit().await?;

    let mut layout = layout_for(slug);
    if let Some(encoded) = load_logo(state, principal, &stored.payload.company)
        .await?
        .as_ref()
        .and_then(|logo| logo.get("data_base64"))
        .and_then(Value::as_str)
    {
        layout.letter_head.logo = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .ok();
    }

    let mut items = Vec::with_capacity(stored.payload.items.len());
    let mut subtotal = Decimal::ZERO;
    for item in &stored.payload.items {
        let rate = item.rate.unwrap_or_default();
        let amount = (item.qty * rate).round_dp(2);
        subtotal = subtotal
            .checked_add(amount)
            .ok_or_else(|| ServerError::Internal("overflow total cetak".to_owned()))?;
        items.push(LineItem {
            description: item.item_code.clone(),
            qty: Quantity::new(item.qty),
            uom: "Unit".to_owned(),
            unit_price: Money::new(rate),
            amount: Money::new(amount),
        });
    }
    let doc = PrintDocument {
        meta: countimo_print::DocumentMeta {
            title: title_for(slug).to_owned(),
            document_no: name.to_owned(),
            date: stored.payload.posting_date,
            party_label: "Perusahaan".to_owned(),
            party_name: stored.payload.company.clone(),
            notes: Vec::new(),
        },
        items,
        subtotal: Money::new(subtotal),
        discount: Money::new(Decimal::ZERO),
        tax: Money::new(Decimal::ZERO),
        total: Money::new(subtotal),
    };
    let engine = PrintEngine;
    match action {
        "preview" => engine
            .render_html_preview(&doc, &layout)
            .map(RenderedPrint::Preview)
            .map_err(|err| ServerError::Validation(err.to_string())),
        "pdf" => engine
            .render_pdf(&doc, &layout)
            .map(RenderedPrint::Pdf)
            .map_err(|err| ServerError::Validation(err.to_string())),
        "escpos" => engine
            .render_escpos(&doc, &layout)
            .map(RenderedPrint::Escpos)
            .map_err(|err| ServerError::Validation(err.to_string())),
        other => Err(ServerError::Validation(format!(
            "aksi cetak '{other}' tidak dikenal (preview|pdf|escpos)"
        ))),
    }
}

async fn upload_logo_handler(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<LogoUploadRequest>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(upload_logo(&state, &principal, &body).await?))
}

async fn get_logo_handler(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<LogoQuery>,
) -> Result<Json<Value>, ServerError> {
    let logo = load_logo(&state, &principal, &query.company).await?;
    Ok(Json(json!({ "logo": logo })))
}

async fn render_handler(
    State(state): State<AppState>,
    Path((slug, name, action)): Path<(String, String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Response, ServerError> {
    match render_document(&state, &principal, &slug, &name, &action).await? {
        RenderedPrint::Preview(html) => Ok(Json(json!({ "html": html })).into_response()),
        RenderedPrint::Pdf(bytes) => Ok((
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/pdf")],
            Body::from(bytes),
        )
            .into_response()),
        RenderedPrint::Escpos(bytes) => Ok((
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/octet-stream")],
            Body::from(bytes),
        )
            .into_response()),
    }
}

/// XLSX/CSV export helper used by the future report viewer.
pub fn render_sheet(sheet: &SheetData, accent_hex: &str) -> Result<Vec<u8>, PrintError> {
    PrintEngine.render_xlsx(sheet, accent_hex)
}
