//! Company Setup Studio blueprint, custom numbering preview, snapshots, and rollback.
//!
//! Blueprint is the single source of truth stored in PostgreSQL on the server PC and synchronized
//! to every client PC through `GET /api/v1/boot`.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use chrono::{DateTime, Utc};
use countimo_rbac::AuthorizedTx;
use countimo_types::UserTier;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};
use uuid::Uuid;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::autoname::preview_numbering_pattern;

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn nonempty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn ensure_tier01(principal: &countimo_types::AuthPrincipal) -> Result<(), ServerError> {
    if matches!(
        principal.tier,
        UserTier::Tier0AdminServer | UserTier::Tier1AdminOps
    ) {
        Ok(())
    } else {
        Err(ServerError::Forbidden(
            "Setup Perusahaan hanya dapat diubah oleh Admin Server (Tier 0) atau Admin Operasional (Tier 1)".to_owned(),
        ))
    }
}

fn ensure_company_scope(
    principal: &countimo_types::AuthPrincipal,
    company: &str,
) -> Result<(), ServerError> {
    if principal.tier.is_admin_server() {
        return Ok(());
    }
    if principal.allowed_companies.is_empty() {
        return Err(ServerError::Forbidden(
            "akun ini tidak memiliki cakupan perusahaan yang diizinkan".to_owned(),
        ));
    }
    let target = company.trim();
    if principal
        .allowed_companies
        .iter()
        .any(|allowed| allowed.trim() == target)
    {
        Ok(())
    } else {
        Err(ServerError::Forbidden(format!(
            "akses Setup Perusahaan untuk '{target}' ditolak pada akun ini"
        )))
    }
}

fn numbering_rule(pattern: &str, allow_manual: bool, reset_period: &str) -> Value {
    json!({
        "pattern": pattern,
        "allow_manual": allow_manual,
        "reset_period": reset_period,
    })
}

fn default_numbering_rules(style: &str) -> Value {
    match style {
        "jasa" => json!({
            "sales_invoice": numbering_rule("INV/{YYYY}/{ROMAN_MM}/{####}", false, "monthly"),
            "quotation": numbering_rule("QTN/{YYYY}/{####}", false, "yearly"),
            "purchase_order": numbering_rule("PO/{YYYY}/{MM}/{####}", false, "monthly"),
            "purchase_receipt": numbering_rule("LPB/{YYYY}/{MM}/{####}", false, "monthly"),
            "sales_order": numbering_rule("SO/{YYYY}/{MM}/{####}", false, "monthly"),
            "delivery_note": numbering_rule("SJ/{YYYY}/{MM}/{####}", false, "monthly"),
            "work_order": numbering_rule("SPK/{YYYY}/{####}", false, "yearly"),
            "customer": numbering_rule("CUST-{####}", false, "never"),
            "supplier": numbering_rule("SUP-{####}", false, "never"),
        }),
        "percetakan_kemasan" => json!({
            "purchase_order": numbering_rule("PO/{YYYY}/{MM}/{####}", false, "monthly"),
            "purchase_receipt": numbering_rule("LPB/{YYYY}/{MM}/{####}", false, "monthly"),
            "sales_order": numbering_rule("SO/{YYYY}/{MM}/{####}", false, "monthly"),
            "delivery_note": numbering_rule("SJ/{YYYY}/{MM}/{####}", false, "monthly"),
            "sales_invoice": numbering_rule("INV/{YYYY}/{ROMAN_MM}/{####}", false, "monthly"),
            "work_order": numbering_rule("SPK/{YYYY}/{####}", false, "yearly"),
            "customer": numbering_rule("CUST-{####}", false, "never"),
            "supplier": numbering_rule("SUP-{####}", false, "never"),
        }),
        _ => json!({
            "purchase_order": numbering_rule("PO/{YYYY}/{MM}/{####}", false, "monthly"),
            "purchase_receipt": numbering_rule("LPB/{YYYY}/{MM}/{####}", false, "monthly"),
            "sales_order": numbering_rule("SO/{YYYY}/{MM}/{####}", false, "monthly"),
            "delivery_note": numbering_rule("SJ/{YYYY}/{MM}/{####}", false, "monthly"),
            "sales_invoice": numbering_rule("INV/{YYYY}/{ROMAN_MM}/{####}", false, "monthly"),
            "work_order": numbering_rule("SPK/{YYYY}/{####}", false, "yearly"),
            "customer": numbering_rule("CUST-{####}", false, "never"),
            "supplier": numbering_rule("SUP-{####}", false, "never"),
        }),
    }
}

fn core_required_fields(slug: &str) -> &'static [&'static str] {
    match slug {
        "purchase_order" => &["company", "supplier", "transaction_date", "items"],
        "purchase_receipt" => &["company", "supplier", "posting_date", "items"],
        "sales_order" => &["company", "customer", "transaction_date", "items"],
        "delivery_note" => &["company", "customer", "posting_date", "items"],
        "sales_invoice" => &["company", "customer", "posting_date", "items"],
        "stock_entry" => &["company", "posting_date", "items"],
        "work_order" => &["company", "production_item", "qty"],
        _ => &["company", "items"],
    }
}

fn default_form_config(
    require_supplier_delivery_note: bool,
    hide_prices: bool,
    enable_roll: bool,
) -> Value {
    json!({
        "purchase_order": {
            "visible_header_fields": ["supplier", "supplier_name", "transaction_date", "schedule_date", "po_no", "set_warehouse"],
            "optional_fields": ["po_no", "schedule_date", "set_warehouse"],
            "required_fields": ["company", "supplier", "transaction_date", "items"],
            "enable_roll_calculator": enable_roll,
        },
        "purchase_receipt": {
            "visible_header_fields": ["supplier", "supplier_name", "supplier_delivery_note", "posting_date", "set_warehouse"],
            "optional_fields": ["supplier_delivery_note", "set_warehouse", "transporter_name", "lr_no"],
            "required_fields": ["company", "supplier", "posting_date", "items"],
            "require_supplier_delivery_note": require_supplier_delivery_note,
            "enable_roll_calculator": enable_roll,
        },
        "sales_order": {
            "visible_header_fields": ["customer", "customer_name", "transaction_date", "delivery_date", "po_no", "set_warehouse"],
            "optional_fields": ["po_no", "delivery_date", "set_warehouse"],
            "required_fields": ["company", "customer", "transaction_date", "items"],
            "enable_roll_calculator": enable_roll,
        },
        "delivery_note": {
            "visible_header_fields": ["customer", "customer_name", "posting_date", "set_warehouse", "transporter_name", "lr_no"],
            "optional_fields": ["shipping_address_name", "transporter_name", "lr_no", "set_warehouse", "delivery_date"],
            "required_fields": ["company", "customer", "posting_date", "items"],
            "hide_prices": hide_prices,
            "enable_roll_calculator": enable_roll,
        },
        "sales_invoice": {
            "visible_header_fields": ["customer", "customer_name", "posting_date", "due_date", "po_no", "set_warehouse"],
            "optional_fields": ["po_no", "due_date", "set_warehouse"],
            "required_fields": ["company", "customer", "posting_date", "items"],
            "enable_roll_calculator": enable_roll,
        },
        "stock_entry": {
            "visible_header_fields": ["stock_entry_type", "posting_date", "from_warehouse", "to_warehouse", "work_order"],
            "optional_fields": ["from_warehouse", "to_warehouse", "work_order"],
            "required_fields": ["company", "posting_date", "items"],
            "enable_roll_calculator": enable_roll,
        },
    })
}

fn production_stage(name: &str, sub_processes: &[&str]) -> Value {
    json!({
        "name": name,
        "sub_processes": sub_processes,
    })
}

fn default_workflow_rules(
    sales_flow: &[&str],
    purchase_flow: &[&str],
    payment_terms_days: i64,
    approval_threshold: &str,
    require_delivery_note_before_invoice: bool,
    production_stages: Vec<Value>,
) -> Value {
    json!({
        "sales_flow": sales_flow,
        "purchase_flow": purchase_flow,
        "default_payment_terms_days": payment_terms_days,
        "approval_threshold_amount": approval_threshold,
        "require_delivery_note_before_invoice": require_delivery_note_before_invoice,
        "production_stages": production_stages,
    })
}

fn default_profile() -> Value {
    json!({
        "country": "Indonesia",
        "currency": "IDR",
        "tax_enabled": true,
        "ppn_rate": 11,
    })
}

#[allow(clippy::too_many_arguments)]
fn preset(
    preset_id: &str,
    label: &str,
    description: &str,
    areas: &[&str],
    tabs: &[&str],
    numbering: Value,
    form_config: Value,
    workflow: Value,
) -> Value {
    json!({
        "preset_id": preset_id,
        "label": label,
        "description": description,
        "company_profile_json": default_profile(),
        "enabled_areas_json": areas,
        "enabled_dashboard_tabs_json": tabs,
        "numbering_rules_json": numbering,
        "form_config_json": form_config,
        "workflow_rules_json": workflow,
    })
}

fn quick_presets() -> Vec<Value> {
    let percetakan_flow = default_workflow_rules(
        &[
            "Pesanan Penjualan",
            "SPK / Produksi",
            "Surat Jalan",
            "Faktur Penjualan",
            "Pembayaran",
        ],
        &[
            "Pesanan Pembelian",
            "Penerimaan Barang",
            "Faktur Pembelian",
            "Pembayaran",
        ],
        30,
        "50000000",
        true,
        vec![
            production_stage("Pracetak", &["Desain & Plat", "Mesin Potong"]),
            production_stage("Cetak", &["SM 74", "Mesin Cetak Flexo"]),
            production_stage("Finishing", &["Plong", "Hotprint", "Mesin Lem"]),
            production_stage("Packing", &[]),
        ],
    );
    let dagang_flow = default_workflow_rules(
        &[
            "Pesanan Penjualan",
            "Surat Jalan",
            "Faktur Penjualan",
            "Pembayaran",
        ],
        &[
            "Pesanan Pembelian",
            "Penerimaan Barang",
            "Faktur Pembelian",
            "Pembayaran",
        ],
        30,
        "25000000",
        true,
        vec![],
    );
    let manufaktur_flow = default_workflow_rules(
        &[
            "Pesanan Penjualan",
            "SPK / Produksi",
            "Surat Jalan",
            "Faktur Penjualan",
            "Pembayaran",
        ],
        &[
            "Pesanan Pembelian",
            "Penerimaan Barang",
            "Faktur Pembelian",
            "Pembayaran",
        ],
        30,
        "50000000",
        true,
        vec![
            production_stage("Persiapan Bahan", &[]),
            production_stage("Produksi", &[]),
            production_stage("QC", &[]),
            production_stage("Packing", &[]),
        ],
    );
    let jasa_flow = default_workflow_rules(
        &[
            "Penawaran",
            "Pesanan Penjualan / Proyek",
            "Faktur Penjualan",
            "Pembayaran",
        ],
        &[
            "Pesanan Pembelian",
            "Penerimaan Barang",
            "Faktur Pembelian",
            "Pembayaran",
        ],
        14,
        "10000000",
        false,
        vec![],
    );
    let kustom_flow = default_workflow_rules(
        &[
            "Pesanan Penjualan",
            "Surat Jalan",
            "Faktur Penjualan",
            "Pembayaran",
        ],
        &[
            "Pesanan Pembelian",
            "Penerimaan Barang",
            "Faktur Pembelian",
            "Pembayaran",
        ],
        30,
        "50000000",
        true,
        vec![],
    );

    vec![
        preset(
            "percetakan_kemasan",
            "Percetakan & Kemasan",
            "Alur cetak lengkap: pracetak, cetak, finishing, packing, harga disembunyikan di surat jalan.",
            &[
                "beranda",
                "penjualan",
                "pembelian",
                "persediaan",
                "manufaktur",
                "kas_bank",
                "buku_besar",
                "laporan_pajak",
                "setelan",
            ],
            &["ringkasan", "penjualan", "pembelian", "persediaan"],
            default_numbering_rules("percetakan_kemasan"),
            default_form_config(true, true, true),
            percetakan_flow,
        ),
        preset(
            "dagang_distribusi",
            "Dagang & Distribusi",
            "Fokus jual-beli, stok gudang, kas, pembukuan, dan pajak tanpa tahap produksi.",
            &[
                "beranda",
                "penjualan",
                "pembelian",
                "persediaan",
                "kas_bank",
                "buku_besar",
                "laporan_pajak",
                "setelan",
            ],
            &["ringkasan", "penjualan", "pembelian", "persediaan"],
            default_numbering_rules("dagang_distribusi"),
            default_form_config(true, true, false),
            dagang_flow,
        ),
        preset(
            "manufaktur",
            "Manufaktur Umum",
            "Manajemen produksi, BOM, SPK, quality control, dan tracking tahapan produksi.",
            &[
                "beranda",
                "penjualan",
                "pembelian",
                "persediaan",
                "manufaktur",
                "kas_bank",
                "buku_besar",
                "laporan_pajak",
                "setelan",
            ],
            &["ringkasan", "penjualan", "pembelian", "persediaan"],
            default_numbering_rules("manufaktur"),
            default_form_config(true, true, true),
            manufaktur_flow,
        ),
        preset(
            "jasa",
            "Perusahaan Jasa & Proyek",
            "Fokus penawaran, proyek, faktur jasa, kas & bank, buku besar, CRM, dan pajak.",
            &[
                "beranda",
                "penjualan",
                "pembelian",
                "kas_bank",
                "buku_besar",
                "laporan_pajak",
                "modul_lain",
                "setelan",
            ],
            &["ringkasan", "penjualan", "pembelian"],
            default_numbering_rules("jasa"),
            default_form_config(false, false, false),
            jasa_flow,
        ),
        preset(
            "kustom",
            "Mulai Kustom",
            "Standar minimal Indonesia yang siap disesuaikan penuh dari nol.",
            &[
                "beranda",
                "penjualan",
                "pembelian",
                "persediaan",
                "kas_bank",
                "buku_besar",
                "laporan_pajak",
                "setelan",
            ],
            &["ringkasan", "penjualan", "pembelian", "persediaan"],
            default_numbering_rules("kustom"),
            default_form_config(false, false, false),
            kustom_flow,
        ),
    ]
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/setup/blueprint/presets", get(list_presets))
        .route(
            "/api/v1/setup/blueprint",
            get(get_blueprint).put(put_blueprint),
        )
        .route(
            "/api/v1/setup/blueprint/preview-numbering",
            post(preview_numbering),
        )
        .route("/api/v1/setup/blueprint/snapshots", get(list_snapshots))
        .route(
            "/api/v1/setup/blueprint/rollback/{id}",
            post(rollback_blueprint),
        )
}

async fn list_presets(
    ApiV1Principal(_principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let items = quick_presets();
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

#[derive(Debug, Deserialize)]
struct BlueprintQuery {
    company: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PreviewNumberingRequest {
    pattern: String,
    #[serde(default)]
    sample_counter: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct SaveBlueprintRequest {
    company: String,
    #[serde(default)]
    preset_id: Option<String>,
    #[serde(default)]
    company_profile_json: Option<Value>,
    #[serde(default)]
    enabled_areas_json: Option<Vec<String>>,
    #[serde(default)]
    enabled_dashboard_tabs_json: Option<Vec<String>>,
    #[serde(default)]
    numbering_rules_json: Option<Value>,
    #[serde(default)]
    form_config_json: Option<Value>,
    #[serde(default)]
    workflow_rules_json: Option<Value>,
    #[serde(default)]
    setup_completed: Option<bool>,
    #[serde(default)]
    apply_production_stages: bool,
}

fn blueprint_row_to_json(row: &PgRow) -> Result<Value, ServerError> {
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
    Ok(json!({
        "company": row.try_get::<String, _>("company")?,
        "preset_id": row.try_get::<String, _>("preset_id")?,
        "company_profile_json": row.try_get::<Value, _>("company_profile_json")?,
        "enabled_areas_json": row.try_get::<Value, _>("enabled_areas_json")?,
        "enabled_dashboard_tabs_json": row.try_get::<Value, _>("enabled_dashboard_tabs_json")?,
        "numbering_rules_json": row.try_get::<Value, _>("numbering_rules_json")?,
        "form_config_json": row.try_get::<Value, _>("form_config_json")?,
        "workflow_rules_json": row.try_get::<Value, _>("workflow_rules_json")?,
        "version": row.try_get::<i64, _>("version")?,
        "setup_completed": row.try_get::<bool, _>("setup_completed")?,
        "updated_by": row.try_get::<String, _>("updated_by")?,
        "created_at": created_at.to_rfc3339(),
        "updated_at": updated_at.to_rfc3339(),
    }))
}

fn fallback_preset(company: &str) -> Value {
    let presets = quick_presets();
    let mut item = presets
        .into_iter()
        .find(|p| p["preset_id"] == json!("dagang_distribusi"))
        .unwrap_or_else(|| json!({}));
    let obj = item.as_object_mut().expect("preset object");
    obj.insert("company".to_owned(), json!(company));
    obj.insert("version".to_owned(), json!(0));
    obj.insert("setup_completed".to_owned(), json!(false));
    obj.insert("updated_by".to_owned(), json!("system"));
    obj.remove("label");
    obj.remove("description");
    item
}

/// Fetches the active blueprint row for boot payload inside `AuthorizedTx` (fail-closed for non-Tier 0).
pub async fn load_boot_blueprint(
    pool: &PgPool,
    principal: &countimo_types::AuthPrincipal,
) -> Result<Option<Value>, ServerError> {
    let company = principal
        .allowed_companies
        .iter()
        .map(|c| c.trim())
        .find(|c| !c.is_empty());
    if !principal.tier.is_admin_server() && company.is_none() {
        return Ok(None);
    }
    let mut tx = AuthorizedTx::begin(pool, principal).await?;
    let row = if let Some(company) = company {
        sqlx::query(
            "SELECT \"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                    \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                    \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                    \"created_at\", \"updated_at\" \
             FROM \"sys_company_blueprint\" WHERE \"company\" = $1 LIMIT 1",
        )
        .bind(company)
        .fetch_optional(&mut **tx.tx_mut())
        .await?
    } else {
        sqlx::query(
            "SELECT \"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                    \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                    \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                    \"created_at\", \"updated_at\" \
             FROM \"sys_company_blueprint\" ORDER BY \"updated_at\" DESC, \"company\" ASC LIMIT 1",
        )
        .fetch_optional(&mut **tx.tx_mut())
        .await?
    };
    tx.commit().await?;
    match row {
        Some(row) => Ok(Some(blueprint_row_to_json(&row)?)),
        None => Ok(None),
    }
}

async fn get_blueprint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<BlueprintQuery>,
) -> Result<Json<Value>, ServerError> {
    let company = query.company.as_deref().and_then(nonempty).or_else(|| {
        principal
            .allowed_companies
            .iter()
            .map(|c| c.trim().to_owned())
            .find(|c| !c.is_empty())
    });
    if let Some(ref comp) = company {
        ensure_company_scope(&principal, comp)?;
    } else if !principal.tier.is_admin_server() {
        return Err(ServerError::Forbidden(
            "akun ini tidak memiliki cakupan perusahaan yang diizinkan".to_owned(),
        ));
    }
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let row = if let Some(ref comp) = company {
        sqlx::query(
            "SELECT \"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                    \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                    \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                    \"created_at\", \"updated_at\" \
             FROM \"sys_company_blueprint\" WHERE \"company\" = $1 LIMIT 1",
        )
        .bind(comp)
        .fetch_optional(&mut **tx.tx_mut())
        .await?
    } else {
        sqlx::query(
            "SELECT \"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                    \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                    \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                    \"created_at\", \"updated_at\" \
             FROM \"sys_company_blueprint\" ORDER BY \"updated_at\" DESC, \"company\" ASC LIMIT 1",
        )
        .fetch_optional(&mut **tx.tx_mut())
        .await?
    };
    tx.commit().await?;
    let item = match row {
        Some(row) => blueprint_row_to_json(&row)?,
        None => {
            let comp = company
                .or_else(|| {
                    principal
                        .allowed_companies
                        .first()
                        .map(|c| c.trim().to_owned())
                })
                .filter(|c| !c.is_empty())
                .unwrap_or_else(|| "Perusahaan Utama".to_owned());
            fallback_preset(&comp)
        }
    };
    Ok(Json(json!({ "item": item })))
}

fn validate_numbering_pattern(pattern: &str) -> Result<(), ServerError> {
    let trimmed = pattern.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 120 {
        return Err(validation(
            "pola penomoran wajib diisi dan maksimal 120 karakter",
        ));
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err(validation("pola penomoran mengandung karakter kontrol"));
    }
    if trimmed.chars().any(|c| {
        !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | '{' | '}' | '#'))
    }) {
        return Err(validation(format!(
            "pola penomoran '{pattern}' mengandung karakter yang tidak diizinkan"
        )));
    }
    let mut rest = trimmed;
    while let Some(open) = rest.find('{') {
        if rest[..open].contains('}') {
            return Err(validation(format!(
                "pola penomoran '{pattern}' memiliki kurung kurawal tidak seimbang"
            )));
        }
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('}') else {
            return Err(validation(format!(
                "pola penomoran '{pattern}' memiliki kurung kurawal tidak seimbang"
            )));
        };
        let key = after_open[..close].trim();
        let known = matches!(key, "YYYY" | "YY" | "MM" | "DD" | "ROMAN_MM")
            || (!key.is_empty() && key.chars().all(|c| c == '#') && (3..=6).contains(&key.len()));
        if !known {
            return Err(validation(format!(
                "token penomoran '{{{key}}}' tidak dikenal pada pola '{pattern}'"
            )));
        }
        rest = &after_open[close + 1..];
    }
    if rest.contains('}') {
        return Err(validation(format!(
            "pola penomoran '{pattern}' memiliki kurung kurawal tidak seimbang"
        )));
    }
    let has_counter = trimmed.contains('#')
        || trimmed.contains("YYYY")
        || trimmed.contains("YY")
        || trimmed.contains("MM")
        || trimmed.contains("DD");
    if !has_counter {
        return Err(validation(format!(
            "pola penomoran '{pattern}' harus memiliki token tanggal atau nomor urut"
        )));
    }
    Ok(())
}

fn validate_numbering_rules(value: &Value) -> Result<Value, ServerError> {
    let map = value
        .as_object()
        .ok_or_else(|| validation("numbering_rules_json harus berupa objek"))?;
    let mut normalized = Map::new();
    for (slug, rule) in map {
        let obj = rule
            .as_object()
            .ok_or_else(|| validation(format!("aturan penomoran '{slug}' harus berupa objek")))?;
        let pattern = obj
            .get("pattern")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .ok_or_else(|| validation(format!("pola penomoran '{slug}' wajib diisi")))?;
        validate_numbering_pattern(pattern)?;
        let allow_manual = obj
            .get("allow_manual")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let reset_period = obj
            .get("reset_period")
            .and_then(Value::as_str)
            .filter(|p| matches!(*p, "yearly" | "monthly" | "never"))
            .unwrap_or_else(|| {
                if pattern.contains("{MM}") || pattern.contains("{DD}") {
                    "monthly"
                } else if pattern.contains("{YYYY}") || pattern.contains("YYYY") {
                    "yearly"
                } else {
                    "never"
                }
            });
        let mut out = Map::new();
        out.insert("pattern".to_owned(), json!(pattern));
        out.insert("allow_manual".to_owned(), json!(allow_manual));
        out.insert("reset_period".to_owned(), json!(reset_period));
        if let Some(example) = obj.get("example").and_then(Value::as_str) {
            out.insert("example".to_owned(), json!(example));
        }
        normalized.insert(slug.clone(), Value::Object(out));
    }
    Ok(Value::Object(normalized))
}

fn validate_string_array(value: &Value, field: &str) -> Result<Vec<String>, ServerError> {
    let arr = value
        .as_array()
        .ok_or_else(|| validation(format!("{field} harus berupa array string")))?;
    let mut out = Vec::new();
    for item in arr {
        let s = item
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| validation(format!("{field} berisi nilai kosong/tidak valid")))?;
        let owned = s.to_owned();
        if !out.contains(&owned) {
            out.push(owned);
        }
    }
    Ok(out)
}

fn validate_form_config(value: &Value) -> Result<Value, ServerError> {
    let map = value
        .as_object()
        .ok_or_else(|| validation("form_config_json harus berupa objek"))?;
    let mut normalized = Map::new();
    for (slug, cfg) in map {
        let obj = cfg
            .as_object()
            .ok_or_else(|| validation(format!("konfigurasi form '{slug}' harus berupa objek")))?;
        if let Some(required) = obj.get("required_fields") {
            let required_list =
                validate_string_array(required, &format!("{slug}.required_fields"))?;
            for core in core_required_fields(slug) {
                if !required_list.iter().any(|f| f == core) {
                    return Err(validation(format!(
                        "field wajib sistem '{core}' pada '{slug}' tidak boleh dihapus dari daftar wajib"
                    )));
                }
            }
        }
        for list_key in ["visible_header_fields", "optional_fields"] {
            if let Some(v) = obj.get(list_key) {
                validate_string_array(v, &format!("{slug}.{list_key}"))?;
            }
        }
        for bool_key in [
            "hide_prices",
            "require_supplier_delivery_note",
            "enable_roll_calculator",
        ] {
            if let Some(v) = obj.get(bool_key)
                && !v.is_boolean()
            {
                return Err(validation(format!(
                    "{slug}.{bool_key} harus berupa boolean"
                )));
            }
        }
        normalized.insert(slug.clone(), Value::Object(obj.clone()));
    }
    Ok(Value::Object(normalized))
}

fn validate_workflow_rules(value: &Value) -> Result<Value, ServerError> {
    let obj = value
        .as_object()
        .ok_or_else(|| validation("workflow_rules_json harus berupa objek"))?;
    let mut out = obj.clone();
    if let Some(v) = obj.get("sales_flow") {
        let list = validate_string_array(v, "workflow_rules_json.sales_flow")?;
        out.insert("sales_flow".to_owned(), json!(list));
    }
    if let Some(v) = obj.get("purchase_flow") {
        let list = validate_string_array(v, "workflow_rules_json.purchase_flow")?;
        out.insert("purchase_flow".to_owned(), json!(list));
    }
    if let Some(v) = obj.get("default_payment_terms_days") {
        let days = v
            .as_i64()
            .or_else(|| v.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
            .ok_or_else(|| validation("default_payment_terms_days harus berupa angka"))?;
        if !(0..=365).contains(&days) {
            return Err(validation("default_payment_terms_days harus 0..365"));
        }
        out.insert("default_payment_terms_days".to_owned(), json!(days));
    }
    if let Some(v) = obj.get("approval_threshold_amount") {
        let normalized = match v {
            Value::String(text) => text.trim().to_owned(),
            Value::Number(n) => n.to_string(),
            _ => {
                return Err(validation(
                    "approval_threshold_amount harus berupa angka/teks nominal",
                ));
            }
        };
        if normalized.parse::<rust_decimal::Decimal>().is_err() {
            return Err(validation("approval_threshold_amount tidak valid"));
        }
        out.insert("approval_threshold_amount".to_owned(), json!(normalized));
    }
    if let Some(v) = obj.get("require_delivery_note_before_invoice") {
        let flag = v
            .as_bool()
            .ok_or_else(|| validation("require_delivery_note_before_invoice harus boolean"))?;
        out.insert(
            "require_delivery_note_before_invoice".to_owned(),
            json!(flag),
        );
    }
    if let Some(v) = obj.get("production_stages") {
        let arr = v
            .as_array()
            .ok_or_else(|| validation("production_stages harus berupa array"))?;
        let mut stages = Vec::new();
        for (idx, item) in arr.iter().enumerate() {
            let stage = item.as_object().ok_or_else(|| {
                validation(format!("production_stages[{idx}] harus berupa objek"))
            })?;
            let name = stage
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| validation(format!("production_stages[{idx}].name wajib diisi")))?;
            let subs = match stage.get("sub_processes") {
                Some(v) => {
                    validate_string_array(v, &format!("production_stages[{idx}].sub_processes"))?
                }
                None => Vec::new(),
            };
            stages.push(json!({ "name": name, "sub_processes": subs }));
        }
        out.insert("production_stages".to_owned(), Value::Array(stages));
    }
    // Defaults for fields not provided by older clients.
    if !out.contains_key("default_payment_terms_days") {
        out.insert("default_payment_terms_days".to_owned(), json!(30));
    }
    if !out.contains_key("approval_threshold_amount") {
        out.insert("approval_threshold_amount".to_owned(), json!("50000000"));
    }
    if !out.contains_key("sales_flow") {
        out.insert(
            "sales_flow".to_owned(),
            json!([
                "Pesanan Penjualan",
                "Surat Jalan",
                "Faktur Penjualan",
                "Pembayaran"
            ]),
        );
    }
    if !out.contains_key("purchase_flow") {
        out.insert(
            "purchase_flow".to_owned(),
            json!([
                "Pesanan Pembelian",
                "Penerimaan Barang",
                "Faktur Pembelian",
                "Pembayaran"
            ]),
        );
    }
    if !out.contains_key("require_delivery_note_before_invoice") {
        out.insert(
            "require_delivery_note_before_invoice".to_owned(),
            json!(true),
        );
    }
    if !out.contains_key("production_stages") {
        out.insert("production_stages".to_owned(), json!([]));
    }
    Ok(Value::Object(out))
}

fn ensure_required_areas(areas: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for area in ["beranda", "setelan"] {
        out.push(area.to_owned());
    }
    for area in areas {
        let trimmed = area.trim();
        if !trimmed.is_empty() && !out.iter().any(|a| a == trimmed) {
            out.push(trimmed.to_owned());
        }
    }
    out
}

fn ensure_required_tabs(tabs: Vec<String>) -> Vec<String> {
    let mut out = vec!["ringkasan".to_owned()];
    for tab in tabs {
        let trimmed = tab.trim();
        if !trimmed.is_empty() && !out.iter().any(|t| t == trimmed) {
            out.push(trimmed.to_owned());
        }
    }
    out
}

async fn sync_production_stages(
    conn: &mut PgConnection,
    company: &str,
    workflow_rules: &Value,
) -> Result<(), ServerError> {
    let stages = workflow_rules
        .get("production_stages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (idx, stage) in stages.iter().enumerate() {
        let Some(name) = stage
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let subs = stage
            .get("sub_processes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        sqlx::query(
            "INSERT INTO \"sys_production_stage\" (\"id\", \"company\", \"name\", \"sort_order\", \"sub_processes\", \"updated_at\") \
             VALUES ($1, $2, $3, $4, $5, NOW()) \
             ON CONFLICT (\"company\", \"name\") DO UPDATE SET \
                \"sort_order\" = EXCLUDED.\"sort_order\", \
                \"sub_processes\" = EXCLUDED.\"sub_processes\", \
                \"updated_at\" = NOW()",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(company)
        .bind(name)
        .bind(idx as i32)
        .bind(json!(subs))
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

async fn save_snapshot(
    conn: &mut PgConnection,
    company: &str,
    version: i64,
    summary: &str,
    payload: &Value,
    created_by: &str,
) -> Result<Uuid, ServerError> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO \"sys_company_blueprint_snapshot\" \
            (\"id\", \"company\", \"version\", \"summary\", \"payload_json\", \"created_by\") \
         VALUES ($1::uuid, $2, $3, $4, $5, $6)",
    )
    .bind(id.to_string())
    .bind(company)
    .bind(version)
    .bind(summary)
    .bind(payload)
    .bind(created_by)
    .execute(&mut *conn)
    .await?;
    Ok(id)
}

async fn put_blueprint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<SaveBlueprintRequest>,
) -> Result<Json<Value>, ServerError> {
    ensure_tier01(&principal)?;
    let company =
        nonempty(&req.company).ok_or_else(|| validation("company wajib diisi untuk blueprint"))?;
    ensure_company_scope(&principal, &company)?;

    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let existing_row = {
        let conn: &mut PgConnection = tx.tx_mut();
        sqlx::query(
            "SELECT \"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                    \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                    \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                    \"created_at\", \"updated_at\" \
             FROM \"sys_company_blueprint\" WHERE \"company\" = $1 FOR UPDATE",
        )
        .bind(&company)
        .fetch_optional(&mut *conn)
        .await?
    };
    let existing = match existing_row {
        Some(ref row) => Some(blueprint_row_to_json(row)?),
        None => None,
    };

    let preset_id = req
        .preset_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            existing
                .as_ref()
                .and_then(|v| v["preset_id"].as_str())
                .unwrap_or("dagang_distribusi")
        })
        .to_owned();
    let company_profile = req
        .company_profile_json
        .or_else(|| {
            existing
                .as_ref()
                .and_then(|v| v.get("company_profile_json").cloned())
        })
        .unwrap_or_else(|| json!({}));
    if !company_profile.is_object() {
        return Err(validation("company_profile_json harus berupa objek"));
    }
    let enabled_areas = ensure_required_areas(
        req.enabled_areas_json
            .or_else(|| {
                existing.as_ref().and_then(|v| {
                    v["enabled_areas_json"].as_array().map(|arr| {
                        arr.iter()
                            .filter_map(|x| x.as_str().map(str::to_owned))
                            .collect()
                    })
                })
            })
            .unwrap_or_default(),
    );
    let enabled_tabs = ensure_required_tabs(
        req.enabled_dashboard_tabs_json
            .or_else(|| {
                existing.as_ref().and_then(|v| {
                    v["enabled_dashboard_tabs_json"].as_array().map(|arr| {
                        arr.iter()
                            .filter_map(|x| x.as_str().map(str::to_owned))
                            .collect()
                    })
                })
            })
            .unwrap_or_default(),
    );
    let numbering_value = req
        .numbering_rules_json
        .or_else(|| {
            existing
                .as_ref()
                .and_then(|v| v.get("numbering_rules_json").cloned())
        })
        .unwrap_or_else(|| json!({}));
    let numbering_rules = validate_numbering_rules(&numbering_value)?;
    let form_value = req
        .form_config_json
        .or_else(|| {
            existing
                .as_ref()
                .and_then(|v| v.get("form_config_json").cloned())
        })
        .unwrap_or_else(|| json!({}));
    let form_config = validate_form_config(&form_value)?;
    let workflow_value = req
        .workflow_rules_json
        .or_else(|| {
            existing
                .as_ref()
                .and_then(|v| v.get("workflow_rules_json").cloned())
        })
        .unwrap_or_else(|| json!({}));
    let workflow_rules = validate_workflow_rules(&workflow_value)?;
    let setup_completed = req
        .setup_completed
        .or_else(|| {
            existing
                .as_ref()
                .and_then(|v| v["setup_completed"].as_bool())
        })
        .unwrap_or(false);
    let old_version = existing
        .as_ref()
        .and_then(|v| v["version"].as_i64())
        .unwrap_or(0);
    let new_version = old_version + 1;

    let saved = {
        let conn: &mut PgConnection = tx.tx_mut();
        if let Some(ref old) = existing {
            let summary = format!("Versi {old_version} sebelum pembaruan ke versi {new_version}");
            save_snapshot(
                conn,
                &company,
                old_version,
                &summary,
                old,
                &principal.username,
            )
            .await?;
        }
        let row = sqlx::query(
            "INSERT INTO \"sys_company_blueprint\" \
                (\"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                 \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                 \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                 \"created_at\", \"updated_at\") \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, NOW(), NOW()) \
             ON CONFLICT (\"company\") DO UPDATE SET \
                \"preset_id\" = EXCLUDED.\"preset_id\", \
                \"company_profile_json\" = EXCLUDED.\"company_profile_json\", \
                \"enabled_areas_json\" = EXCLUDED.\"enabled_areas_json\", \
                \"enabled_dashboard_tabs_json\" = EXCLUDED.\"enabled_dashboard_tabs_json\", \
                \"numbering_rules_json\" = EXCLUDED.\"numbering_rules_json\", \
                \"form_config_json\" = EXCLUDED.\"form_config_json\", \
                \"workflow_rules_json\" = EXCLUDED.\"workflow_rules_json\", \
                \"version\" = EXCLUDED.\"version\", \
                \"setup_completed\" = EXCLUDED.\"setup_completed\", \
                \"updated_by\" = EXCLUDED.\"updated_by\", \
                \"updated_at\" = NOW() \
             RETURNING \"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                       \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                       \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                       \"created_at\", \"updated_at\"",
        )
        .bind(&company)
        .bind(&preset_id)
        .bind(&company_profile)
        .bind(json!(enabled_areas))
        .bind(json!(enabled_tabs))
        .bind(&numbering_rules)
        .bind(&form_config)
        .bind(&workflow_rules)
        .bind(new_version)
        .bind(setup_completed)
        .bind(&principal.username)
        .fetch_one(&mut *conn)
        .await?;
        if req.apply_production_stages {
            sync_production_stages(&mut *conn, &company, &workflow_rules).await?;
        }
        blueprint_row_to_json(&row)?
    };
    tx.commit().await?;
    Ok(Json(json!({ "item": saved })))
}

async fn preview_numbering(
    ApiV1Principal(_principal): ApiV1Principal,
    Json(req): Json<PreviewNumberingRequest>,
) -> Result<Json<Value>, ServerError> {
    let pattern = req.pattern.trim();
    validate_numbering_pattern(pattern)?;
    let counter = req.sample_counter.unwrap_or(1).max(1);
    let preview = preview_numbering_pattern(pattern, counter, Utc::now());
    Ok(Json(json!({ "preview": preview })))
}

fn snapshot_row_to_json(row: &PgRow) -> Result<Value, ServerError> {
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    Ok(json!({
        "id": row.try_get::<String, _>("id")?,
        "company": row.try_get::<String, _>("company")?,
        "version": row.try_get::<i64, _>("version")?,
        "summary": row.try_get::<String, _>("summary")?,
        "created_by": row.try_get::<String, _>("created_by")?,
        "created_at": created_at.to_rfc3339(),
    }))
}

async fn list_snapshots(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<BlueprintQuery>,
) -> Result<Json<Value>, ServerError> {
    ensure_tier01(&principal)?;
    let company = query.company.as_deref().and_then(nonempty).or_else(|| {
        principal
            .allowed_companies
            .iter()
            .map(|c| c.trim().to_owned())
            .find(|c| !c.is_empty())
    });
    if let Some(ref comp) = company {
        ensure_company_scope(&principal, comp)?;
    } else if !principal.tier.is_admin_server() {
        return Err(ServerError::Forbidden(
            "akun ini tidak memiliki cakupan perusahaan yang diizinkan".to_owned(),
        ));
    }
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = if let Some(ref comp) = company {
        sqlx::query(
            "SELECT \"id\"::text AS \"id\", \"company\", \"version\", \"summary\", \"created_by\", \"created_at\" \
             FROM \"sys_company_blueprint_snapshot\" WHERE \"company\" = $1 \
             ORDER BY \"created_at\" DESC, \"version\" DESC LIMIT 50",
        )
        .bind(comp)
        .fetch_all(&mut **tx.tx_mut())
        .await?
    } else {
        sqlx::query(
            "SELECT \"id\"::text AS \"id\", \"company\", \"version\", \"summary\", \"created_by\", \"created_at\" \
             FROM \"sys_company_blueprint_snapshot\" \
             ORDER BY \"created_at\" DESC, \"version\" DESC LIMIT 50",
        )
        .fetch_all(&mut **tx.tx_mut())
        .await?
    };
    tx.commit().await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(snapshot_row_to_json(row)?);
    }
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

async fn rollback_blueprint(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_tier01(&principal)?;
    let snapshot_uuid = Uuid::parse_str(id.trim())
        .map_err(|_| ServerError::NotFound(format!("snapshot '{id}' tidak ditemukan")))?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();

    let snapshot_row = sqlx::query(
        "SELECT \"id\"::text AS \"id\", \"company\", \"version\", \"summary\", \"payload_json\", \"created_by\", \"created_at\" \
         FROM \"sys_company_blueprint_snapshot\" WHERE \"id\" = $1::uuid",
    )
    .bind(snapshot_uuid.to_string())
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("snapshot '{id}' tidak ditemukan")))?;
    let company: String = snapshot_row.try_get("company")?;
    ensure_company_scope(&principal, &company)?;
    let snapshot_version: i64 = snapshot_row.try_get("version")?;
    let payload: Value = snapshot_row.try_get("payload_json")?;
    let payload_obj = payload
        .as_object()
        .ok_or_else(|| validation("payload snapshot blueprint tidak valid"))?;
    let preset_id = payload_obj
        .get("preset_id")
        .and_then(Value::as_str)
        .unwrap_or("dagang_distribusi")
        .to_owned();
    let company_profile = payload_obj
        .get("company_profile_json")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let areas = payload_obj
        .get("enabled_areas_json")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let tabs = payload_obj
        .get("enabled_dashboard_tabs_json")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let numbering = payload_obj
        .get("numbering_rules_json")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let form_config = payload_obj
        .get("form_config_json")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let workflow = payload_obj
        .get("workflow_rules_json")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let setup_completed = payload_obj
        .get("setup_completed")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let current_row = sqlx::query(
        "SELECT \"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                \"created_at\", \"updated_at\" \
         FROM \"sys_company_blueprint\" WHERE \"company\" = $1 FOR UPDATE",
    )
    .bind(&company)
    .fetch_optional(&mut *conn)
    .await?;
    let current_version = match current_row {
        Some(ref row) => {
            let current = blueprint_row_to_json(row)?;
            let version = current["version"].as_i64().unwrap_or(0);
            let summary = format!("Sebelum rollback ke versi snapshot {snapshot_version}");
            save_snapshot(
                &mut *conn,
                &company,
                version,
                &summary,
                &current,
                &principal.username,
            )
            .await?;
            version
        }
        None => 0,
    };
    let new_version = current_version.max(snapshot_version) + 1;
    let saved_row = sqlx::query(
        "INSERT INTO \"sys_company_blueprint\" \
            (\"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
             \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
             \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
             \"created_at\", \"updated_at\") \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, NOW(), NOW()) \
         ON CONFLICT (\"company\") DO UPDATE SET \
            \"preset_id\" = EXCLUDED.\"preset_id\", \
            \"company_profile_json\" = EXCLUDED.\"company_profile_json\", \
            \"enabled_areas_json\" = EXCLUDED.\"enabled_areas_json\", \
            \"enabled_dashboard_tabs_json\" = EXCLUDED.\"enabled_dashboard_tabs_json\", \
            \"numbering_rules_json\" = EXCLUDED.\"numbering_rules_json\", \
            \"form_config_json\" = EXCLUDED.\"form_config_json\", \
            \"workflow_rules_json\" = EXCLUDED.\"workflow_rules_json\", \
            \"version\" = EXCLUDED.\"version\", \
            \"setup_completed\" = EXCLUDED.\"setup_completed\", \
            \"updated_by\" = EXCLUDED.\"updated_by\", \
            \"updated_at\" = NOW() \
         RETURNING \"company\", \"preset_id\", \"company_profile_json\", \"enabled_areas_json\", \
                   \"enabled_dashboard_tabs_json\", \"numbering_rules_json\", \"form_config_json\", \
                   \"workflow_rules_json\", \"version\", \"setup_completed\", \"updated_by\", \
                   \"created_at\", \"updated_at\"",
    )
    .bind(&company)
    .bind(&preset_id)
    .bind(&company_profile)
    .bind(&areas)
    .bind(&tabs)
    .bind(&numbering)
    .bind(&form_config)
    .bind(&workflow)
    .bind(new_version)
    .bind(setup_completed)
    .bind(&principal.username)
    .fetch_one(&mut *conn)
    .await?;
    let saved = blueprint_row_to_json(&saved_row)?;
    tx.commit().await?;
    Ok(Json(json!({ "item": saved })))
}
