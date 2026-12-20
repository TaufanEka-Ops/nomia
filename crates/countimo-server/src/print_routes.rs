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
    LineItem, PrintDocument, PrintEngine, PrintError, PrintLayoutSpec, SheetData,
};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, Money, PaperSize, PermissionAction, Quantity};
use rust_decimal::Decimal;
use serde::Deserialize;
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

/// Optional print options (`?paper=58` / `?paper=80` for POS receipts).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PrintOptions {
    pub paper: Option<String>,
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
        "stock_entry" => presets::work_order_slip(),
        "pos_invoice" => match paper.map(str::trim) {
            Some("58") | Some("58mm") | Some("Receipt 58 mm") => presets::pos_receipt_58(),
            _ => presets::pos_receipt_80(),
        },
        _ => presets::sales_invoice(),
    }
}

/// Loads an optional custom layout override stored as JSON in
/// `doc_print_format.format_data`, normalized against the document slug.
async fn load_custom_layout(
    conn: &mut PgConnection,
    slug: &str,
) -> Result<Option<PrintLayoutSpec>, ServerError> {
    let row = sqlx::query(
        "SELECT name, format_data FROM doc_print_format \
         WHERE disabled = FALSE \
           AND doc_type IS NOT NULL AND btrim(doc_type) <> '' \
           AND lower(replace(doc_type, ' ', '_')) = $1 \
           AND format_data IS NOT NULL AND btrim(format_data) <> '' \
         ORDER BY custom_format DESC, name LIMIT 1",
    )
    .bind(slug)
    .fetch_optional(&mut *conn)
    .await?;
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
    let policy_slug = match slug {
        "credit_note" | "statement_of_account" => "sales_invoice",
        "balance_confirmation" => "dunning",
        other => other,
    };
    ensure_policy(state, principal, policy_slug, PermissionAction::Print).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let source = load_print_source(tx.tx_mut(), slug, name).await?;
    let custom_layout = load_custom_layout(tx.tx_mut(), slug).await?;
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
    if let Some(encoded) = load_logo(state, principal, &source.company)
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
    Query(options): Query<PrintOptions>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Response, ServerError> {
    match render_document_with_paper(
        &state,
        &principal,
        &slug,
        &name,
        &action,
        options.paper.as_deref(),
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
