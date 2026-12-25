//! Print routes: format catalog, RLS logo assets, and PDF/ESC-POS/HTML rendering.

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use base64::Engine;
use chrono::NaiveDate;
use countimo_print::image::detect_logo_format;
use countimo_print::presets;
use countimo_print::{
    LineItem, PrintDocument, PrintEngine, PrintError, PrintLayoutSpec, SheetData, TemplateContext,
    standard_field_catalog,
};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, Money, PaperSize, PermissionAction, Quantity};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row};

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

/// Optional print options (`?paper=58` / `?paper=80` for POS receipts, `?format=<name>`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PrintOptions {
    pub paper: Option<String>,
    pub format: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertPrintFormatRequest {
    pub name: String,
    pub doc_type: String,
    #[serde(default)]
    pub disabled: bool,
    pub layout: PrintLayoutSpec,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DuplicatePrintFormatRequest {
    pub new_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PreviewLayoutRequest {
    pub slug: String,
    pub layout: PrintLayoutSpec,
    #[serde(default)]
    pub doc_name: Option<String>,
    #[serde(default)]
    pub output: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FieldOptionItem {
    pub key: String,
    pub label: String,
    pub category: String,
    pub example: String,
}

/// Maps `PaperSize` to a value accepted by `doc_print_format.paper_size` CHECK constraint.
fn db_paper_size(paper: PaperSize) -> Option<&'static str> {
    match paper {
        PaperSize::A4 => Some("A4"),
        PaperSize::A5 => Some("A5"),
        PaperSize::Letter => Some("Letter"),
        PaperSize::Thermal58 => Some("Receipt 58 mm"),
        PaperSize::Thermal80 => Some("Receipt 80 mm"),
        PaperSize::F4 | PaperSize::Custom(_) => None,
    }
}

fn normalize_slug(raw: &str) -> String {
    raw.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

fn ensure_print_format_admin(principal: &AuthPrincipal) -> Result<(), ServerError> {
    if principal.tier.is_admin_server()
        || principal
            .roles
            .iter()
            .any(|r| matches!(r.as_str(), "System Manager" | "Administrator"))
        || matches!(principal.tier, countimo_types::UserTier::Tier1AdminOps)
    {
        return Ok(());
    }
    Err(ServerError::Forbidden(
        "Hanya Admin Server / Admin Operasional yang dapat mengubah Format Dokumen".to_owned(),
    ))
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
        .route(
            "/api/v1/print/formats",
            get(list_formats).post(create_format),
        )
        .route(
            "/api/v1/print/formats/{name}",
            get(get_format).put(update_format).delete(delete_format),
        )
        .route(
            "/api/v1/print/formats/{name}/duplicate",
            post(duplicate_format),
        )
        .route("/api/v1/print/fields/{slug}", get(list_fields))
        .route("/api/v1/print/preview-layout", post(preview_layout))
        .route(
            "/api/v1/print/assets/logo",
            get(get_logo_handler).post(upload_logo_handler),
        )
        .route(
            "/api/v1/print/{slug}/{name}/{action}",
            post(render_handler).get(render_handler),
        )
}

async fn list_formats(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, doc_type, paper_size, standard, disabled, custom_format, \
                (format_data IS NOT NULL AND btrim(format_data) <> '') AS has_layout_json \
         FROM doc_print_format \
         ORDER BY custom_format DESC, name LIMIT 200",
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
                "custom_format": row.get::<bool, _>("custom_format"),
                "has_layout_json": row.get::<bool, _>("has_layout_json"),
            })
        })
        .collect();
    Ok(Json(json!({ "items": items, "total": items.len() })))
}

async fn get_format(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let row = sqlx::query(
        "SELECT name, doc_type, paper_size, standard, disabled, custom_format, format_data \
         FROM doc_print_format WHERE name = $1",
    )
    .bind(&name)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Format dokumen '{name}' tidak ditemukan")))?;
    tx.commit().await?;

    let doc_type: Option<String> = row.get("doc_type");
    let slug = normalize_slug(doc_type.as_deref().unwrap_or("sales_invoice"));
    let format_data: Option<String> = row.get("format_data");
    let layout: PrintLayoutSpec = match format_data.as_deref().map(str::trim) {
        Some(raw) if !raw.is_empty() => {
            serde_json::from_str(raw).unwrap_or_else(|_| layout_for(&slug, None))
        }
        _ => layout_for(&slug, row.get::<Option<String>, _>("paper_size").as_deref()),
    };

    Ok(Json(json!({
        "name": row.get::<String, _>("name"),
        "doc_type": doc_type,
        "slug": slug,
        "paper_size": row.get::<Option<String>, _>("paper_size"),
        "standard": row.get::<Option<String>, _>("standard"),
        "disabled": row.get::<bool, _>("disabled"),
        "custom_format": row.get::<bool, _>("custom_format"),
        "layout": layout,
    })))
}

async fn create_format(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<UpsertPrintFormatRequest>,
) -> Result<(StatusCode, Json<Value>), ServerError> {
    ensure_print_format_admin(&principal)?;
    let name = body.name.trim();
    if name.is_empty() || name.len() > 140 {
        return Err(ServerError::Validation(
            "Nama format wajib diisi (1–140 karakter)".to_owned(),
        ));
    }
    let slug = normalize_slug(&body.doc_type);
    if slug.is_empty() {
        return Err(ServerError::Validation(
            "Jenis dokumen wajib diisi".to_owned(),
        ));
    }
    body.layout
        .validate()
        .map_err(|err| ServerError::Validation(format!("Layout tidak valid: {err}")))?;
    let format_json = serde_json::to_string(&body.layout)
        .map_err(|err| ServerError::Internal(format!("gagal serialize layout: {err}")))?;
    let paper_col = db_paper_size(body.layout.paper_size);

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let exists: Option<String> =
        sqlx::query_scalar("SELECT name FROM doc_print_format WHERE name = $1")
            .bind(name)
            .fetch_optional(&mut **tx.tx_mut())
            .await?;
    if exists.is_some() {
        return Err(ServerError::Validation(format!(
            "Format dokumen dengan nama '{name}' sudah ada"
        )));
    }
    sqlx::query(
        "INSERT INTO doc_print_format \
            (name, doc_type, print_format_for, paper_size, standard, custom_format, disabled, format_data, owner, modified_by, print_format_builder) \
         VALUES ($1, $2, 'DocType', $3, 'No', TRUE, $4, $5, $6, $6, TRUE)",
    )
    .bind(name)
    .bind(&slug)
    .bind(paper_col)
    .bind(body.disabled)
    .bind(&format_json)
    .bind(&principal.user_id)
    .execute(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "name": name,
            "doc_type": slug,
            "paper_size": paper_col,
            "custom_format": true,
            "disabled": body.disabled,
            "layout": body.layout,
        })),
    ))
}

async fn update_format(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<UpsertPrintFormatRequest>,
) -> Result<Json<Value>, ServerError> {
    ensure_print_format_admin(&principal)?;
    let slug = normalize_slug(&body.doc_type);
    if slug.is_empty() {
        return Err(ServerError::Validation(
            "Jenis dokumen wajib diisi".to_owned(),
        ));
    }
    body.layout
        .validate()
        .map_err(|err| ServerError::Validation(format!("Layout tidak valid: {err}")))?;
    let format_json = serde_json::to_string(&body.layout)
        .map_err(|err| ServerError::Internal(format!("gagal serialize layout: {err}")))?;
    let paper_col = db_paper_size(body.layout.paper_size);

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let affected = sqlx::query(
        "UPDATE doc_print_format \
         SET doc_type = $2, paper_size = $3, disabled = $4, format_data = $5, \
             custom_format = TRUE, print_format_builder = TRUE, modified = NOW(), modified_by = $6 \
         WHERE name = $1",
    )
    .bind(&name)
    .bind(&slug)
    .bind(paper_col)
    .bind(body.disabled)
    .bind(&format_json)
    .bind(&principal.user_id)
    .execute(&mut **tx.tx_mut())
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(ServerError::NotFound(format!(
            "Format dokumen '{name}' tidak ditemukan"
        )));
    }
    tx.commit().await?;

    Ok(Json(json!({
        "name": name,
        "doc_type": slug,
        "paper_size": paper_col,
        "custom_format": true,
        "disabled": body.disabled,
        "layout": body.layout,
    })))
}

async fn delete_format(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_print_format_admin(&principal)?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let row = sqlx::query("SELECT standard FROM doc_print_format WHERE name = $1")
        .bind(&name)
        .fetch_optional(&mut **tx.tx_mut())
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("Format dokumen '{name}' tidak ditemukan")))?;
    let standard: Option<String> = row.get("standard");
    if standard.as_deref() == Some("Yes") {
        return Err(ServerError::Validation(
            "Format bawaan standar tidak dapat dihapus; silakan duplikasi untuk memodifikasi."
                .to_owned(),
        ));
    }
    sqlx::query("DELETE FROM doc_print_format WHERE name = $1")
        .bind(&name)
        .execute(&mut **tx.tx_mut())
        .await?;
    tx.commit().await?;
    Ok(Json(json!({ "deleted": name })))
}

async fn duplicate_format(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<DuplicatePrintFormatRequest>,
) -> Result<(StatusCode, Json<Value>), ServerError> {
    ensure_print_format_admin(&principal)?;
    let new_name = body.new_name.trim();
    if new_name.is_empty() || new_name.len() > 140 {
        return Err(ServerError::Validation(
            "Nama format baru wajib diisi (1–140 karakter)".to_owned(),
        ));
    }
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let src = sqlx::query(
        "SELECT doc_type, paper_size, format_data FROM doc_print_format WHERE name = $1",
    )
    .bind(&name)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Format sumber '{name}' tidak ditemukan")))?;
    let doc_type: Option<String> = src.get("doc_type");
    let slug = normalize_slug(doc_type.as_deref().unwrap_or("sales_invoice"));
    let paper_size: Option<String> = src.get("paper_size");
    let raw_data: Option<String> = src.get("format_data");
    let layout_json = match raw_data.as_deref().map(str::trim) {
        Some(raw) if !raw.is_empty() => raw.to_owned(),
        _ => serde_json::to_string(&layout_for(&slug, paper_size.as_deref()))
            .map_err(|err| ServerError::Internal(err.to_string()))?,
    };
    sqlx::query(
        "INSERT INTO doc_print_format \
            (name, doc_type, print_format_for, paper_size, standard, custom_format, disabled, format_data, owner, modified_by, print_format_builder) \
         VALUES ($1, $2, 'DocType', $3, 'No', TRUE, FALSE, $4, $5, $5, TRUE)",
    )
    .bind(new_name)
    .bind(&slug)
    .bind(paper_size)
    .bind(&layout_json)
    .bind(&principal.user_id)
    .execute(&mut **tx.tx_mut())
    .await
    .map_err(|err| ServerError::Validation(format!("Gagal menduplikasi '{new_name}': {err}")))?;
    tx.commit().await?;

    let layout: PrintLayoutSpec =
        serde_json::from_str(&layout_json).unwrap_or_else(|_| layout_for(&slug, None));
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "name": new_name,
            "doc_type": slug,
            "custom_format": true,
            "disabled": false,
            "layout": layout,
        })),
    ))
}

async fn list_fields(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let clean_slug = normalize_slug(&slug);
    let mut items: Vec<FieldOptionItem> = standard_field_catalog()
        .into_iter()
        .map(|f| FieldOptionItem {
            key: f.key,
            label: f.label,
            category: f.category,
            example: f.example,
        })
        .collect();

    // Append real columns from `doc_<slug>` so B2B companies can bind any DocType field.
    let table_name = format!("doc_{clean_slug}");
    if table_name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
        let cols: Vec<String> = sqlx::query_scalar(
            "SELECT column_name FROM information_schema.columns \
             WHERE table_schema = 'public' AND table_name = $1 \
               AND column_name NOT IN ('creation','modified','modified_by','owner','docstatus','idx') \
             ORDER BY ordinal_position LIMIT 60",
        )
        .bind(&table_name)
        .fetch_all(&mut **tx.tx_mut())
        .await?;
        tx.commit().await?;
        for col in cols {
            items.push(FieldOptionItem {
                key: format!("doc.{col}"),
                label: col.replace('_', " "),
                category: format!("Kolom {clean_slug}"),
                example: format!("({col})"),
            });
        }
    }

    Ok(Json(json!({ "slug": clean_slug, "fields": items })))
}

fn sample_document_for(slug: &str) -> (PrintDocument, TemplateContext) {
    let doc = PrintDocument {
        meta: countimo_print::DocumentMeta {
            title: title_for(slug).to_owned(),
            document_no: match slug {
                "work_order" => "SPK-2026-0012",
                "delivery_note" => "SJ-2026-0042",
                "purchase_order" => "PO-2026-0019",
                "purchase_receipt" => "PR-2026-0015",
                "quotation" => "QTN-2026-0031",
                "pos_invoice" => "POS-2026-0108",
                _ => "INV-2026-0001",
            }
            .to_owned(),
            date: NaiveDate::from_ymd_opt(2026, 12, 24),
            party_label: match slug {
                "work_order" => "Produk / SO",
                "purchase_order" | "purchase_receipt" | "purchase_invoice" => "Pemasok",
                _ => "Pelanggan",
            }
            .to_owned(),
            party_name: if slug == "work_order" {
                "Lunch Box Custom 5000 pcs (SO: SO-2026-0088)".to_owned()
            } else {
                "CV Nusantara Jaya Abadi".to_owned()
            },
            notes: vec!["Barang yang sudah dibeli sesuai ketentuan B2B — NET 30 hari.".to_owned()],
        },
        items: vec![
            LineItem {
                description: "Kopi Arabika Premium 1 Kg".to_owned(),
                qty: Quantity::new(Decimal::from(10)),
                uom: "Pack".to_owned(),
                unit_price: Money::new(Decimal::from(125_000)),
                amount: Money::new(Decimal::from(1_250_000)),
            },
            LineItem {
                description: "Kemasan Box Kraft B2B".to_owned(),
                qty: Quantity::new(Decimal::from(25)),
                uom: "Pcs".to_owned(),
                unit_price: Money::new(Decimal::from(12_000)),
                amount: Money::new(Decimal::from(300_000)),
            },
        ],
        subtotal: Money::new(Decimal::from(1_550_000)),
        discount: Money::new(Decimal::ZERO),
        tax: Money::new(Decimal::from(170_500)),
        total: Money::new(Decimal::from(1_720_500)),
    };
    let mut ctx = TemplateContext::from_document(&doc);
    ctx.set("company.name", "PT Maju Bersama Sejahtera");
    ctx.set("company.abbr", "MBS");
    ctx.set(
        "company.address",
        "Jl. Gatot Subroto Kav. 18, Jakarta Selatan",
    );
    ctx.set("company.phone", "021-888-0100");
    ctx.set("company.email", "info@majubersama.co.id");
    ctx.set("company.website", "https://majubersama.co.id");
    ctx.set("company.npwp", "02.345.678.9-056.000");
    ctx.set("party.address", "Jl. Sudirman No. 45, Bandung");
    ctx.set("party.phone", "022-555-0192");
    ctx.set("party.email", "finance@nusantara.co.id");
    ctx.set("party.npwp", "01.234.567.8-012.000");
    ctx.set("doc.due_date", "23-01-2027");
    ctx.set("doc.po_no", "PO-B2B-0088");
    ctx.set("doc.terms", "NET 30");
    ctx.set("doc.status", "TERBIT");
    ctx.set("user.name", "Admin Penjualan");
    ctx.set("user.email", "admin@majubersama.co.id");
    (doc, ctx)
}

async fn enrich_context_from_db(
    conn: &mut PgConnection,
    company: &str,
    principal: &AuthPrincipal,
    ctx: &mut TemplateContext,
) {
    ctx.set("user.name", &principal.user_id);
    if !company.trim().is_empty() {
        ctx.set("company.name", company);
        if let Ok(Some(row)) = sqlx::query(
            "SELECT company_name, abbr, tax_id, phone_no, email, website, registration_details \
             FROM doc_company WHERE name = $1",
        )
        .bind(company)
        .fetch_optional(&mut *conn)
        .await
        {
            if let Ok(Some(v)) = row.try_get::<Option<String>, _>("company_name") {
                ctx.set("company.name", v);
            }
            if let Ok(Some(v)) = row.try_get::<Option<String>, _>("abbr") {
                ctx.set("company.abbr", v);
            }
            if let Ok(Some(v)) = row.try_get::<Option<String>, _>("tax_id") {
                ctx.set("company.npwp", v);
            }
            if let Ok(Some(v)) = row.try_get::<Option<String>, _>("phone_no") {
                ctx.set("company.phone", v);
            }
            if let Ok(Some(v)) = row.try_get::<Option<String>, _>("email") {
                ctx.set("company.email", v);
            }
            if let Ok(Some(v)) = row.try_get::<Option<String>, _>("website") {
                ctx.set("company.website", v);
            }
            if let Ok(Some(v)) = row.try_get::<Option<String>, _>("registration_details") {
                ctx.set("company.address", v);
            }
        }
    }
}

async fn preview_layout(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<PreviewLayoutRequest>,
) -> Result<Response, ServerError> {
    let slug = normalize_slug(&body.slug);
    body.layout
        .validate()
        .map_err(|err| ServerError::Validation(format!("Layout tidak valid: {err}")))?;

    let (doc, mut ctx) = sample_document_for(&slug);
    let mut layout = body.layout;

    // If no inline logo provided, try loading the principal's first company logo.
    if layout.letter_head.logo.is_none()
        && let Some(company) = principal.allowed_companies.first()
    {
        if let Ok(mut tx) = AuthorizedTx::begin(&state.pool, &principal).await {
            enrich_context_from_db(tx.tx_mut(), company, &principal, &mut ctx).await;
            let _ = tx.commit().await;
        }
        if let Ok(Some(logo)) = load_logo(&state, &principal, company).await
            && let Some(encoded) = logo.get("data_base64").and_then(Value::as_str)
        {
            layout.letter_head.logo = base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .ok();
        }
    } else {
        ctx.set("user.name", &principal.user_id);
    }

    let engine = PrintEngine;
    match body.output.as_deref() {
        Some("pdf") => {
            let bytes = engine
                .render_pdf_with_context(&doc, &layout, &ctx)
                .map_err(|err| ServerError::Validation(err.to_string()))?;
            Ok((
                StatusCode::OK,
                [(header::CONTENT_TYPE, "application/pdf")],
                Body::from(bytes),
            )
                .into_response())
        }
        _ => {
            let html = engine
                .render_html_preview_with_context(&doc, &layout, &ctx)
                .map_err(|err| ServerError::Validation(err.to_string()))?;
            Ok(Json(json!({ "html": html })).into_response())
        }
    }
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
    ensure_policy(state, principal, "company", PermissionAction::Write).await?;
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

fn layout_for(slug: &str, paper: Option<&str>) -> PrintLayoutSpec {
    if let Some(layout) = presets::phase3_layout(slug) {
        return layout;
    }
    match slug {
        "delivery_note" => presets::delivery_note(),
        "purchase_receipt" => presets::purchase_order(),
        "stock_entry" | "work_order" => presets::work_order_slip(),
        "pos_invoice" => match paper.map(str::trim) {
            Some("58") | Some("58mm") | Some("Receipt 58 mm") => presets::pos_receipt_58(),
            _ => presets::pos_receipt_80(),
        },
        _ => presets::sales_invoice(),
    }
}

/// Loads an optional custom layout override stored as JSON in
/// `doc_print_format.format_data`, normalized against the document slug or explicit format name.
async fn load_custom_layout(
    conn: &mut PgConnection,
    slug: &str,
    format_name: Option<&str>,
) -> Result<Option<PrintLayoutSpec>, ServerError> {
    let row = if let Some(fname) = format_name.map(str::trim).filter(|s| !s.is_empty()) {
        sqlx::query(
            "SELECT name, format_data FROM doc_print_format \
             WHERE name = $1 \
               AND format_data IS NOT NULL AND btrim(format_data) <> '' \
             LIMIT 1",
        )
        .bind(fname)
        .fetch_optional(&mut *conn)
        .await?
    } else {
        sqlx::query(
            "SELECT name, format_data FROM doc_print_format \
             WHERE disabled = FALSE \
               AND doc_type IS NOT NULL AND btrim(doc_type) <> '' \
               AND lower(replace(doc_type, ' ', '_')) = $1 \
               AND format_data IS NOT NULL AND btrim(format_data) <> '' \
             ORDER BY custom_format DESC, name LIMIT 1",
        )
        .bind(slug)
        .fetch_optional(&mut *conn)
        .await?
    };
    let Some(row) = row else {
        return Ok(None);
    };
    let name: String = row.try_get("name")?;
    let data: String = row.try_get("format_data")?;
    let layout: PrintLayoutSpec = serde_json::from_str(&data).map_err(|err| {
        ServerError::Validation(format!(
            "format_data pada Print Format '{name}' bukan JSON layout yang valid: {err}"
        ))
    })?;
    layout.validate().map_err(|err| {
        ServerError::Validation(format!("Print Format '{name}' tidak valid: {err}"))
    })?;
    Ok(Some(layout))
}

fn title_for(slug: &str) -> &'static str {
    if let Some(title) = presets::phase3_title(slug) {
        return title;
    }
    match slug {
        "delivery_note" => "Surat Jalan",
        "work_order" => "Surat Perintah Kerja (SPK / Job Order)",
        "purchase_receipt" => "Penerimaan Barang",
        "stock_entry" => "Mutasi Stok",
        "pos_invoice" => "Struk Kasir",
        _ => "Faktur Penjualan",
    }
}

struct PrintSourceItem {
    item_code: String,
    qty: Decimal,
    rate: Decimal,
}

struct PrintSource {
    company: String,
    posting_date: Option<NaiveDate>,
    party_label: &'static str,
    party_name: String,
    items: Vec<PrintSourceItem>,
    grand_total: Option<Decimal>,
}

struct Phase3PrintSpec {
    party_label: &'static str,
    item_label: &'static str,
    parent_sql: &'static str,
    child_sql: Option<&'static str>,
    single_item: bool,
}

fn phase3_print_spec(slug: &str) -> Option<Phase3PrintSpec> {
    let spec = match slug {
        "payment_entry" => Phase3PrintSpec {
            party_label: "Pihak",
            item_label: "Pembayaran",
            parent_sql: "SELECT company, posting_date AS doc_date, party, \
                               COALESCE(party_name, party) AS party_name, \
                               paid_amount AS total \
                        FROM doc_payment_entry WHERE name = $1",
            child_sql: None,
            single_item: true,
        },
        "journal_entry" => Phase3PrintSpec {
            party_label: "Keterangan",
            item_label: "Jurnal",
            parent_sql: "SELECT company, posting_date AS doc_date, user_remark AS party, \
                               COALESCE(user_remark, voucher_type, name) AS party_name, \
                               total_debit AS total \
                        FROM doc_journal_entry WHERE name = $1",
            child_sql: Some(
                "SELECT account AS item_code, 1::numeric AS qty, \
                        CASE WHEN COALESCE(debit, 0) > 0 THEN debit \
                             ELSE COALESCE(credit, 0) END AS rate \
                 FROM doc_journal_entry_account \
                 WHERE parent = $1 AND parentfield = 'accounts' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "credit_note" => Phase3PrintSpec {
            party_label: "Pelanggan",
            item_label: "Nota Kredit",
            parent_sql: "SELECT company, posting_date AS doc_date, customer AS party, \
                               COALESCE(customer_name, customer) AS party_name, \
                               grand_total AS total \
                        FROM doc_sales_invoice WHERE name = $1",
            child_sql: Some(
                "SELECT item_code, qty, rate FROM doc_sales_invoice_item \
                 WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "purchase_invoice" => Phase3PrintSpec {
            party_label: "Pemasok",
            item_label: "Faktur",
            parent_sql: "SELECT company, posting_date AS doc_date, supplier AS party, \
                               COALESCE(supplier_name, supplier) AS party_name, \
                               grand_total AS total \
                        FROM doc_purchase_invoice WHERE name = $1",
            child_sql: Some(
                "SELECT item_code, qty, rate FROM doc_purchase_invoice_item \
                 WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "sales_order" => Phase3PrintSpec {
            party_label: "Pelanggan",
            item_label: "Pesanan",
            parent_sql: "SELECT company, transaction_date AS doc_date, customer AS party, \
                               COALESCE(customer_name, customer) AS party_name, \
                               grand_total AS total \
                        FROM doc_sales_order WHERE name = $1",
            child_sql: Some(
                "SELECT item_code, qty, rate FROM doc_sales_order_item \
                 WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "quotation" => Phase3PrintSpec {
            party_label: "Pelanggan",
            item_label: "Penawaran",
            parent_sql: "SELECT company, transaction_date AS doc_date, party_name AS party, \
                               COALESCE(customer_name, party_name) AS party_name, \
                               grand_total AS total \
                        FROM doc_quotation WHERE name = $1",
            child_sql: Some(
                "SELECT item_code, qty, rate FROM doc_quotation_item \
                 WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "request_for_quotation" => Phase3PrintSpec {
            party_label: "Pemasok",
            item_label: "Permintaan",
            parent_sql: "SELECT company, transaction_date AS doc_date, vendor AS party, \
                               vendor AS party_name, 0::numeric AS total \
                        FROM doc_request_for_quotation WHERE name = $1",
            child_sql: Some(
                "SELECT item_code, qty, 0::numeric AS rate FROM doc_request_for_quotation_item \
                 WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "pick_list" => Phase3PrintSpec {
            party_label: "Pelanggan",
            item_label: "Pengambilan",
            parent_sql: "SELECT company, creation::date AS doc_date, customer AS party, \
                               COALESCE(customer_name, customer) AS party_name, \
                               0::numeric AS total \
                        FROM doc_pick_list WHERE name = $1",
            child_sql: Some(
                "SELECT item_code, COALESCE(qty, picked_qty, 0) AS qty, 0::numeric AS rate \
                 FROM doc_pick_list_item \
                 WHERE parent = $1 AND parentfield = 'locations' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "dunning" => Phase3PrintSpec {
            party_label: "Pelanggan",
            item_label: "Tagihan",
            parent_sql: "SELECT company, posting_date AS doc_date, customer AS party, \
                               COALESCE(customer_name, customer) AS party_name, \
                               grand_total AS total \
                        FROM doc_dunning WHERE name = $1",
            child_sql: None,
            single_item: true,
        },
        "balance_confirmation" => Phase3PrintSpec {
            party_label: "Pihak",
            item_label: "Konfirmasi Saldo",
            parent_sql: "SELECT company, posting_date AS doc_date, customer AS party, \
                               COALESCE(customer_name, customer) AS party_name, \
                               grand_total AS total \
                        FROM doc_dunning WHERE name = $1",
            child_sql: None,
            single_item: true,
        },
        "statement_of_account" => Phase3PrintSpec {
            party_label: "Pelanggan",
            item_label: "Pernyataan",
            parent_sql: "SELECT company, posting_date AS doc_date, customer AS party, \
                               COALESCE(customer_name, customer) AS party_name, \
                               grand_total AS total \
                        FROM doc_sales_invoice WHERE name = $1",
            child_sql: Some(
                "SELECT item_code, qty, rate FROM doc_sales_invoice_item \
                 WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "subcontracting_order" => Phase3PrintSpec {
            party_label: "Pemasok Maklon",
            item_label: "Maklon",
            parent_sql: "SELECT company, transaction_date AS doc_date, supplier AS party, \
                               COALESCE(supplier_name, supplier) AS party_name, total \
                        FROM doc_subcontracting_order WHERE name = $1",
            child_sql: Some(
                "SELECT item_code, qty, rate FROM doc_subcontracting_order_item \
                 WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "asset" => Phase3PrintSpec {
            party_label: "Aset",
            item_label: "Aset Tetap",
            parent_sql: "SELECT company, purchase_date AS doc_date, item_code AS party, \
                               COALESCE(asset_name, item_name, name) AS party_name, \
                               COALESCE(total_asset_cost, net_purchase_amount, 0) AS total \
                        FROM doc_asset WHERE name = $1",
            child_sql: None,
            single_item: true,
        },
        "timesheet" => Phase3PrintSpec {
            party_label: "Karyawan/Proyek",
            item_label: "Jam Kerja",
            parent_sql: "SELECT company, start_date AS doc_date, parent_project AS party, \
                               COALESCE(employee_name, \"user\", parent_project, name) AS party_name, \
                               COALESCE(total_costing_amount, total_billable_amount, 0) AS total \
                        FROM doc_timesheet WHERE name = $1",
            child_sql: Some(
                "SELECT COALESCE(NULLIF(description, ''), NULLIF(project, ''), \
                                NULLIF(activity_type, ''), 'Aktivitas') AS item_code, \
                        COALESCE(hours, 0) AS qty, \
                        COALESCE(costing_rate, billing_rate, 0) AS rate \
                 FROM doc_timesheet_detail \
                 WHERE parent = $1 AND parentfield = 'time_logs' ORDER BY idx, name",
            ),
            single_item: false,
        },
        "maintenance_visit" => Phase3PrintSpec {
            party_label: "Pelanggan",
            item_label: "Kunjungan Pemeliharaan",
            parent_sql: "SELECT company, mntc_date AS doc_date, customer AS party, \
                               COALESCE(customer_name, customer) AS party_name, \
                               0::numeric AS total \
                        FROM doc_maintenance_visit WHERE name = $1",
            child_sql: None,
            single_item: true,
        },
        "maintenance_schedule" => Phase3PrintSpec {
            party_label: "Pelanggan",
            item_label: "Jadwal Pemeliharaan",
            parent_sql: "SELECT company, transaction_date AS doc_date, customer AS party, \
                               COALESCE(customer_name, customer) AS party_name, \
                               0::numeric AS total \
                        FROM doc_maintenance_schedule WHERE name = $1",
            child_sql: None,
            single_item: true,
        },
        "contract" => Phase3PrintSpec {
            party_label: "Pihak Kedua",
            item_label: "Kontrak",
            parent_sql: "SELECT ''::text AS company, start_date AS doc_date, \
                               COALESCE(party_name, party_type, '') AS party, \
                               COALESCE(party_full_name, party_name, party_type, name) AS party_name, \
                               0::numeric AS total \
                        FROM doc_contract WHERE name = $1",
            child_sql: None,
            single_item: true,
        },
        "work_order" => Phase3PrintSpec {
            party_label: "Produk / SO",
            item_label: "Produksi",
            parent_sql: "SELECT COALESCE(company, '') AS company, \
                               COALESCE(planned_start_date::date, expected_delivery_date, creation::date) AS doc_date, \
                               COALESCE(production_item, name) AS party, \
                               COALESCE(production_item, name) || \
                                 CASE WHEN COALESCE(sales_order, '') <> '' THEN ' (SO: ' || sales_order || ')' ELSE '' END AS party_name, \
                               0::numeric AS total \
                        FROM doc_work_order WHERE name = $1",
            child_sql: Some(
                "SELECT COALESCE(NULLIF(item_name, ''), item_code) AS item_code, \
                        COALESCE(required_qty, 0) AS qty, \
                        COALESCE(rate, 0) AS rate \
                 FROM doc_work_order_item \
                 WHERE parent = $1 AND parentfield = 'required_items' ORDER BY idx, name",
            ),
            single_item: false,
        },
        _ => return None,
    };
    Some(spec)
}

/// Loads the printable fields for either a stock document or a POS Invoice.
async fn load_print_source(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
) -> Result<PrintSource, ServerError> {
    if let Some(spec) = phase3_print_spec(slug) {
        let row = sqlx::query(spec.parent_sql)
            .bind(name)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
        let company: Option<String> = row.try_get("company")?;
        let company = company.unwrap_or_default();
        let doc_date: Option<NaiveDate> = row.try_get("doc_date")?;
        let party: Option<String> = row.try_get("party")?;
        let party_name: Option<String> = row.try_get("party_name")?;
        let total: Option<Decimal> = row.try_get("total")?;
        let party_name = party_name.or(party).unwrap_or_else(|| company.clone());
        let mut items = Vec::new();
        if let Some(child_sql) = spec.child_sql {
            let child_rows = sqlx::query(child_sql)
                .bind(name)
                .fetch_all(&mut *conn)
                .await?;
            for child in child_rows {
                let item_code: Option<String> = child.try_get("item_code")?;
                let Some(item_code) = item_code.filter(|value| !value.trim().is_empty()) else {
                    continue;
                };
                items.push(PrintSourceItem {
                    item_code,
                    qty: child
                        .try_get::<Option<Decimal>, _>("qty")?
                        .unwrap_or_default(),
                    rate: child
                        .try_get::<Option<Decimal>, _>("rate")?
                        .unwrap_or_default(),
                });
            }
        } else if spec.single_item {
            items.push(PrintSourceItem {
                item_code: spec.item_label.to_owned(),
                qty: Decimal::ONE,
                rate: total.unwrap_or_default(),
            });
        }
        return Ok(PrintSource {
            company,
            posting_date: doc_date,
            party_label: spec.party_label,
            party_name,
            items,
            grand_total: total,
        });
    }
    if slug == "pos_invoice" || slug == "sales_invoice" {
        let (parent_table, child_table) = if slug == "pos_invoice" {
            ("doc_pos_invoice", "doc_pos_invoice_item")
        } else {
            ("doc_sales_invoice", "doc_sales_invoice_item")
        };
        let row = sqlx::query(&format!(
            "SELECT company, posting_date, customer, customer_name, grand_total \
             FROM \"{parent_table}\" WHERE name = $1"
        ))
        .bind(name)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
        let company: Option<String> = row.try_get("company")?;
        let company = company.ok_or_else(|| {
            ServerError::Validation(format!("dokumen '{name}' tidak memiliki company"))
        })?;
        let rows = sqlx::query(&format!(
            "SELECT item_code, qty, rate FROM \"{child_table}\" \
             WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name"
        ))
        .bind(name)
        .fetch_all(&mut *conn)
        .await?;
        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            let item_code: Option<String> = row.try_get("item_code")?;
            let Some(item_code) = item_code.filter(|value| !value.trim().is_empty()) else {
                continue;
            };
            items.push(PrintSourceItem {
                item_code,
                qty: row.try_get("qty")?,
                rate: row.try_get("rate")?,
            });
        }
        let customer_name: Option<String> = row.try_get("customer_name")?;
        let customer: Option<String> = row.try_get("customer")?;
        return Ok(PrintSource {
            party_name: customer_name
                .or(customer)
                .unwrap_or_else(|| company.clone()),
            party_label: "Pelanggan",
            posting_date: row.try_get("posting_date")?,
            grand_total: Some(row.try_get("grand_total")?),
            company,
            items,
        });
    }
    if slug == "purchase_order" {
        let row = sqlx::query(
            "SELECT company, transaction_date, supplier, supplier_name, grand_total \
             FROM doc_purchase_order WHERE name = $1",
        )
        .bind(name)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
        let company: Option<String> = row.try_get("company")?;
        let company = company.ok_or_else(|| {
            ServerError::Validation(format!("dokumen '{name}' tidak memiliki company"))
        })?;
        let rows = sqlx::query(
            "SELECT item_code, qty, rate FROM doc_purchase_order_item \
             WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
        )
        .bind(name)
        .fetch_all(&mut *conn)
        .await?;
        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            let item_code: Option<String> = row.try_get("item_code")?;
            let Some(item_code) = item_code.filter(|value| !value.trim().is_empty()) else {
                continue;
            };
            items.push(PrintSourceItem {
                item_code,
                qty: row.try_get("qty")?,
                rate: row.try_get("rate")?,
            });
        }
        let supplier_name: Option<String> = row.try_get("supplier_name")?;
        let supplier: Option<String> = row.try_get("supplier")?;
        return Ok(PrintSource {
            party_name: supplier_name
                .or(supplier)
                .unwrap_or_else(|| company.clone()),
            party_label: "Pemasok",
            posting_date: row.try_get("transaction_date")?,
            grand_total: Some(row.try_get("grand_total")?),
            company,
            items,
        });
    }

    let stored = load_stored_document(conn, slug, name).await?;
    Ok(PrintSource {
        company: stored.payload.company.clone(),
        posting_date: stored.payload.posting_date,
        party_label: "Perusahaan",
        party_name: stored.payload.company.clone(),
        items: stored
            .payload
            .items
            .iter()
            .map(|item| PrintSourceItem {
                item_code: item.item_code.clone(),
                qty: item.qty,
                rate: item.rate.unwrap_or_default(),
            })
            .collect(),
        grand_total: None,
    })
}

/// Renders a stored document (`preview`, `pdf`, or `escpos`) with the default paper.
pub async fn render_document(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
    action: &str,
) -> Result<RenderedPrint, ServerError> {
    render_document_with_paper(state, principal, slug, name, action, None).await
}

/// Renders a stored document; `paper` selects 58/80 mm for POS receipts.
pub async fn render_document_with_paper(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
    action: &str,
    paper: Option<&str>,
) -> Result<RenderedPrint, ServerError> {
    render_document_with_options(state, principal, slug, name, action, paper, None).await
}

/// Renders a stored document with optional paper size and explicit print format name.
pub async fn render_document_with_options(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
    action: &str,
    paper: Option<&str>,
    format_name: Option<&str>,
) -> Result<RenderedPrint, ServerError> {
    let policy_slug = match slug {
        "credit_note" | "statement_of_account" => "sales_invoice",
        "balance_confirmation" => "dunning",
        other => other,
    };
    ensure_policy(state, principal, policy_slug, PermissionAction::Print).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let source = load_print_source(tx.tx_mut(), slug, name).await?;
    let custom_layout = load_custom_layout(tx.tx_mut(), slug, format_name).await?;
    let mut extra_ctx = TemplateContext::new();
    enrich_context_from_db(tx.tx_mut(), &source.company, principal, &mut extra_ctx).await;
    tx.commit().await?;

    let mut layout = custom_layout.unwrap_or_else(|| layout_for(slug, paper));
    if slug == "pos_invoice"
        && let Some(requested) = paper.map(str::trim)
    {
        layout.paper_size = match requested {
            "58" | "58mm" | "Receipt 58 mm" => PaperSize::Thermal58,
            "80" | "80mm" | "Receipt 80 mm" => PaperSize::Thermal80,
            _ => layout.paper_size,
        };
    }
    if layout.letter_head.logo.is_none()
        && let Some(encoded) = load_logo(state, principal, &source.company)
            .await?
            .as_ref()
            .and_then(|logo| logo.get("data_base64"))
            .and_then(Value::as_str)
    {
        layout.letter_head.logo = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .ok();
    }

    let mut items = Vec::with_capacity(source.items.len());
    let mut subtotal = Decimal::ZERO;
    for item in &source.items {
        let amount = (item.qty * item.rate).round_dp(2);
        subtotal = subtotal
            .checked_add(amount)
            .ok_or_else(|| ServerError::Internal("overflow total cetak".to_owned()))?;
        items.push(LineItem {
            description: item.item_code.clone(),
            qty: Quantity::new(item.qty),
            uom: "Unit".to_owned(),
            unit_price: Money::new(item.rate),
            amount: Money::new(amount),
        });
    }
    let total = source.grand_total.unwrap_or(subtotal);
    let tax = (total - subtotal).max(Decimal::ZERO);
    let doc = PrintDocument {
        meta: countimo_print::DocumentMeta {
            title: title_for(slug).to_owned(),
            document_no: name.to_owned(),
            date: source.posting_date,
            party_label: source.party_label.to_owned(),
            party_name: source.party_name.clone(),
            notes: Vec::new(),
        },
        items,
        subtotal: Money::new(subtotal),
        discount: Money::new(Decimal::ZERO),
        tax: Money::new(tax),
        total: Money::new(total),
    };
    let mut ctx = TemplateContext::from_document(&doc);
    ctx.extend_from(extra_ctx.values);
    let engine = PrintEngine;
    match action {
        "preview" => engine
            .render_html_preview_with_context(&doc, &layout, &ctx)
            .map(RenderedPrint::Preview)
            .map_err(|err| ServerError::Validation(err.to_string())),
        "pdf" => engine
            .render_pdf_with_context(&doc, &layout, &ctx)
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
    Query(options): Query<PrintOptions>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Response, ServerError> {
    match render_document_with_options(
        &state,
        &principal,
        &slug,
        &name,
        &action,
        options.paper.as_deref(),
        options.format.as_deref(),
    )
    .await?
    {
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
