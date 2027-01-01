//! Contacts, Regional, Bulk Transaction, and EDI core flows + provider actions (Tahap 3-H).

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Utc};
use countimo_metadata::FieldType;
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::{ensure_company_allowed, ensure_policy};

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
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
        _ => None,
    }
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/contacts/search", get(search_contacts))
        .route("/api/v1/contacts/upsert", post(upsert_contact_endpoint))
        .route(
            "/api/v1/regional/settings/{company}",
            get(regional_settings_endpoint),
        )
        .route(
            "/api/v1/regional/lower-deduction-certificates/{name}/validate",
            post(validate_ldc_endpoint),
        )
        .route(
            "/api/v1/regional/import-supplier-invoices",
            post(create_import_supplier_invoice_endpoint),
        )
        .route(
            "/api/v1/bulk-transaction/update",
            post(bulk_update_endpoint),
        )
        .route("/api/v1/bulk-transaction/logs", get(bulk_transaction_logs))
        .route(
            "/api/v1/edi/code-lists/import",
            post(import_code_list_endpoint),
        )
        .route(
            "/api/v1/edi/code-lists/{name}/codes",
            get(list_common_codes_endpoint),
        )
        .route(
            "/api/v1/edi/common-codes/lookup",
            get(lookup_common_code_endpoint),
        )
}

// ---------------------------------------------------------------------------
// Contacts
// ---------------------------------------------------------------------------

async fn upsert_contact(
    state: &AppState,
    principal: &AuthPrincipal,
    payload: &Value,
) -> Result<Value, ServerError> {
    ensure_policy(state, principal, "contact", PermissionAction::Write).await?;
    let map = payload
        .as_object()
        .ok_or_else(|| validation("payload kontak harus berupa objek JSON"))?;
    if let Some(company) = value_string(map.get("company")) {
        ensure_company_allowed(principal, &company)?;
    }
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let existing_name = value_string(map.get("name"));
    let email_id = value_string(map.get("email_id"));
    let phone = value_string(map.get("phone")).or_else(|| value_string(map.get("mobile_no")));
    let mut existing: Option<String> = None;
    if let Some(name) = existing_name.clone() {
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM doc_contact WHERE name = $1)")
                .bind(&name)
                .fetch_one(&mut *conn)
                .await?;
        if exists {
            existing = Some(name);
        }
    }
    if existing.is_none() {
        let predicate = email_id
            .as_deref()
            .map(|value| ("email_id", value.to_owned()))
            .or_else(|| phone.as_deref().map(|value| ("phone", value.to_owned())));
        if let Some((column, value)) = predicate {
            let sql = format!(
                "SELECT name FROM doc_contact WHERE \"{column}\" = $1 ORDER BY name LIMIT 1"
            );
            existing = sqlx::query_scalar(&sql)
                .bind(&value)
                .fetch_optional(&mut *conn)
                .await?;
        }
    }
    let first_name = value_string(map.get("first_name"));
    let last_name = value_string(map.get("last_name"));
    let full_name = value_string(map.get("full_name")).or_else(|| {
        let parts = [first_name.clone(), last_name.clone()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        (!parts.is_empty()).then(|| parts.join(" "))
    });
    if existing.is_none() && full_name.is_none() && email_id.is_none() && phone.is_none() {
        return Err(validation(
            "kontak memerlukan minimal full_name, email_id, atau phone",
        ));
    }
    let contact_name = if let Some(name) = existing.clone() {
        let fields: [(&str, Option<String>); 9] = [
            ("first_name", first_name.clone()),
            ("last_name", last_name.clone()),
            ("full_name", full_name.clone()),
            ("email_id", email_id.clone()),
            ("phone", phone.clone()),
            ("mobile_no", phone.clone()),
            ("company_name", value_string(map.get("company_name"))),
            ("designation", value_string(map.get("designation"))),
            ("address", value_string(map.get("address"))),
        ];
        for (column, value) in fields {
            if let Some(value) = value {
                sqlx::query(&format!(
                    "UPDATE doc_contact SET \"{column}\" = $2, modified = NOW(), \
                            modified_by = $3 WHERE name = $1"
                ))
                .bind(&name)
                .bind(&value)
                .bind(&principal.user_id)
                .execute(&mut *conn)
                .await?;
            }
        }
        name
    } else {
        let name = format!("CONTACT-{}", Uuid::new_v4().simple());
        sqlx::query(
            "INSERT INTO doc_contact \
                (name, first_name, last_name, full_name, email_id, phone, mobile_no, \
                 company_name, designation, address, status, owner, modified_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $6, $7, $8, $9, 'Open', $10, $10)",
        )
        .bind(&name)
        .bind(&first_name)
        .bind(&last_name)
        .bind(&full_name)
        .bind(&email_id)
        .bind(&phone)
        .bind(value_string(map.get("company_name")))
        .bind(value_string(map.get("designation")))
        .bind(value_string(map.get("address")))
        .bind(&principal.user_id)
        .execute(&mut *conn)
        .await?;
        name
    };

    if let Some(emails) = map.get("email_ids").and_then(Value::as_array) {
        sqlx::query("DELETE FROM doc_contact_email WHERE parent = $1 AND parenttype = 'Contact'")
            .bind(&contact_name)
            .execute(&mut *conn)
            .await?;
        for (idx, row) in emails.iter().enumerate() {
            let email = value_string(row.get("email_id"))
                .or_else(|| {
                    row.as_str()
                        .and_then(|value| nonempty(Some(value.to_owned())))
                })
                .ok_or_else(|| validation("email_ids baris wajib memiliki email_id"))?;
            sqlx::query(
                "INSERT INTO doc_contact_email \
                    (name, parent, parenttype, parentfield, idx, email_id, is_primary) \
                 VALUES ($1, $2, 'Contact', 'email_ids', $3, $4, $5)",
            )
            .bind(format!("{contact_name}-EMAIL-{}", idx + 1))
            .bind(&contact_name)
            .bind(idx as i32 + 1)
            .bind(&email)
            .bind(
                row.get("is_primary")
                    .and_then(Value::as_bool)
                    .unwrap_or(idx == 0),
            )
            .execute(&mut *conn)
            .await?;
        }
    }
    if let Some(phones) = map.get("phone_nos").and_then(Value::as_array) {
        sqlx::query("DELETE FROM doc_contact_phone WHERE parent = $1 AND parenttype = 'Contact'")
            .bind(&contact_name)
            .execute(&mut *conn)
            .await?;
        for (idx, row) in phones.iter().enumerate() {
            let phone_value = value_string(row.get("phone"))
                .or_else(|| {
                    row.as_str()
                        .and_then(|value| nonempty(Some(value.to_owned())))
                })
                .ok_or_else(|| validation("phone_nos baris wajib memiliki phone"))?;
            sqlx::query(
                "INSERT INTO doc_contact_phone \
                    (name, parent, parenttype, parentfield, idx, phone, is_primary_phone, \
                     is_primary_mobile_no) \
                 VALUES ($1, $2, 'Contact', 'phone_nos', $3, $4, $5, $6)",
            )
            .bind(format!("{contact_name}-PHONE-{}", idx + 1))
            .bind(&contact_name)
            .bind(idx as i32 + 1)
            .bind(&phone_value)
            .bind(
                row.get("is_primary_phone")
                    .and_then(Value::as_bool)
                    .unwrap_or(idx == 0),
            )
            .bind(
                row.get("is_primary_mobile_no")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            )
            .execute(&mut *conn)
            .await?;
        }
    }
    if let Some(links) = map.get("links").and_then(Value::as_array) {
        sqlx::query(
            "DELETE FROM doc_dynamic_link \
             WHERE parent = $1 AND parenttype = 'Contact' AND parentfield = 'links'",
        )
        .bind(&contact_name)
        .execute(&mut *conn)
        .await?;
        for (idx, row) in links.iter().enumerate() {
            let doctype = value_string(row.get("link_doctype"))
                .ok_or_else(|| validation("links baris wajib memiliki link_doctype"))?;
            let link_name = value_string(row.get("link_name"))
                .ok_or_else(|| validation("links baris wajib memiliki link_name"))?;
            sqlx::query(
                "INSERT INTO doc_dynamic_link \
                    (name, parent, parenttype, parentfield, idx, link_doctype, link_name, \
                     link_title) \
                 VALUES ($1, $2, 'Contact', 'links', $3, $4, $5, $6)",
            )
            .bind(format!("{contact_name}-LINK-{}", idx + 1))
            .bind(&contact_name)
            .bind(idx as i32 + 1)
            .bind(&doctype)
            .bind(&link_name)
            .bind(value_string(row.get("link_title")))
            .execute(&mut *conn)
            .await?;
        }
    }
    let email_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_contact_email WHERE parent = $1 AND parenttype = 'Contact'",
    )
    .bind(&contact_name)
    .fetch_one(&mut *conn)
    .await?;
    let phone_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_contact_phone WHERE parent = $1 AND parenttype = 'Contact'",
    )
    .bind(&contact_name)
    .fetch_one(&mut *conn)
    .await?;
    let link_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_dynamic_link \
         WHERE parent = $1 AND parenttype = 'Contact' AND parentfield = 'links'",
    )
    .bind(&contact_name)
    .fetch_one(&mut *conn)
    .await?;
    let row = sqlx::query("SELECT full_name, email_id, phone FROM doc_contact WHERE name = $1")
        .bind(&contact_name)
        .fetch_one(&mut *conn)
        .await?;
    let full_name: Option<String> = row.try_get("full_name")?;
    let email_id: Option<String> = row.try_get("email_id")?;
    let phone: Option<String> = row.try_get("phone")?;
    tx.commit().await?;
    Ok(json!({
        "name": contact_name,
        "full_name": full_name,
        "email_id": email_id,
        "phone": phone,
        "email_ids": email_count,
        "phone_nos": phone_count,
        "links": link_count,
        "updated": existing_name.is_some(),
    }))
}

#[derive(Debug, Default, Deserialize)]
struct SearchQuery {
    q: Option<String>,
    limit: Option<i64>,
}

async fn search_contacts(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "contact", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let pattern = format!("%{}%", query.q.as_deref().unwrap_or("").trim());
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let rows = sqlx::query(
        "SELECT name, full_name, email_id, phone, company_name, designation \
         FROM doc_contact \
         WHERE $1 = '%%' OR name ILIKE $1 OR COALESCE(full_name, '') ILIKE $1 \
            OR COALESCE(email_id, '') ILIKE $1 OR COALESCE(phone, '') ILIKE $1 \
            OR COALESCE(company_name, '') ILIKE $1 \
         ORDER BY COALESCE(full_name, name) LIMIT $2",
    )
    .bind(&pattern)
    .bind(limit)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "full_name": row.try_get::<Option<String>, _>("full_name").ok().flatten(),
                "email_id": row.try_get::<Option<String>, _>("email_id").ok().flatten(),
                "phone": row.try_get::<Option<String>, _>("phone").ok().flatten(),
                "company_name": row.try_get::<Option<String>, _>("company_name").ok().flatten(),
                "designation": row.try_get::<Option<String>, _>("designation").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

async fn upsert_contact_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(upsert_contact(&state, &principal, &body).await?))
}

// ---------------------------------------------------------------------------
// Regional
// ---------------------------------------------------------------------------

async fn regional_settings_endpoint(
    State(state): State<AppState>,
    Path(company): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_company_allowed(&principal, &company)?;
    ensure_policy(
        &state,
        &principal,
        "lower_deduction_certificate",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let ldc_rows = sqlx::query(
        "SELECT name, certificate_no, supplier, pan_no, valid_from, valid_upto, rate, \
                certificate_limit, fiscal_year \
         FROM doc_lower_deduction_certificate WHERE company = $1 ORDER BY valid_upto DESC, name",
    )
    .bind(&company)
    .fetch_all(&mut *conn)
    .await?;
    let imports = sqlx::query(
        "SELECT name, invoice_series, item_code, supplier_group, tax_account, \
                default_buying_price_list, status \
         FROM doc_import_supplier_invoice WHERE company = $1 ORDER BY creation DESC",
    )
    .bind(&company)
    .fetch_all(&mut *conn)
    .await?;
    let uae_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM doc_uae_vat_settings WHERE company = $1)")
            .bind(&company)
            .fetch_one(&mut *conn)
            .await?;
    let sa_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM doc_south_africa_vat_settings WHERE company = $1)",
    )
    .bind(&company)
    .fetch_one(&mut *conn)
    .await?;
    tx.commit().await?;
    let ldcs: Vec<Value> = ldc_rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "certificate_no": row.try_get::<Option<String>, _>("certificate_no").ok().flatten(),
                "supplier": row.try_get::<Option<String>, _>("supplier").ok().flatten(),
                "pan_no": row.try_get::<Option<String>, _>("pan_no").ok().flatten(),
                "valid_from": row.try_get::<Option<NaiveDate>, _>("valid_from").ok().flatten().map(|d| d.to_string()),
                "valid_upto": row.try_get::<Option<NaiveDate>, _>("valid_upto").ok().flatten().map(|d| d.to_string()),
                "rate": row.try_get::<Option<Decimal>, _>("rate").ok().flatten(),
                "certificate_limit": row.try_get::<Option<Decimal>, _>("certificate_limit").ok().flatten(),
                "fiscal_year": row.try_get::<Option<String>, _>("fiscal_year").ok().flatten(),
            })
        })
        .collect();
    let import_configs: Vec<Value> = imports
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "invoice_series": row.try_get::<Option<String>, _>("invoice_series").ok().flatten(),
                "item_code": row.try_get::<Option<String>, _>("item_code").ok().flatten(),
                "supplier_group": row.try_get::<Option<String>, _>("supplier_group").ok().flatten(),
                "tax_account": row.try_get::<Option<String>, _>("tax_account").ok().flatten(),
                "default_buying_price_list": row.try_get::<Option<String>, _>("default_buying_price_list").ok().flatten(),
                "status": row.try_get::<Option<String>, _>("status").ok().flatten(),
            })
        })
        .collect();
    Ok(Json(json!({
        "company": company,
        "lower_deduction_certificates": ldcs,
        "import_supplier_invoices": import_configs,
        "uae_vat_configured": uae_exists,
        "south_africa_vat_configured": sa_exists,
    })))
}

async fn validate_ldc(
    state: &AppState,
    principal: &AuthPrincipal,
    name: &str,
    payload: &Value,
) -> Result<Value, ServerError> {
    ensure_policy(
        state,
        principal,
        "lower_deduction_certificate",
        PermissionAction::Read,
    )
    .await?;
    let map = payload.as_object();
    let amount = map
        .and_then(|m| m.get("amount"))
        .and_then(|value| match value {
            Value::String(text) => text.parse::<Decimal>().ok(),
            Value::Number(number) => number.to_string().parse::<Decimal>().ok(),
            _ => None,
        })
        .unwrap_or(Decimal::ZERO);
    if amount < Decimal::ZERO {
        return Err(validation("nilai amount tidak boleh negatif"));
    }
    let date = map
        .and_then(|m| value_string(m.get("date")))
        .and_then(|raw| NaiveDate::parse_from_str(&raw, "%Y-%m-%d").ok())
        .unwrap_or_else(|| Utc::now().date_naive());
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let row = sqlx::query(
        "SELECT company, certificate_no, supplier, pan_no, valid_from, valid_upto, rate, \
                certificate_limit \
         FROM doc_lower_deduction_certificate WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| {
        ServerError::NotFound(format!(
            "Lower Deduction Certificate '{name}' tidak ditemukan"
        ))
    })?;
    let company: Option<String> = row.try_get("company")?;
    if let Some(company) = company.as_deref().filter(|value| !value.trim().is_empty()) {
        ensure_company_allowed(principal, company)?;
    }
    let certificate_no: Option<String> = row.try_get("certificate_no")?;
    let pan_no: Option<String> = row.try_get("pan_no")?;
    let valid_from: Option<NaiveDate> = row.try_get("valid_from")?;
    let valid_upto: Option<NaiveDate> = row.try_get("valid_upto")?;
    let rate: Decimal = row
        .try_get::<Option<Decimal>, _>("rate")?
        .unwrap_or(Decimal::ZERO);
    let limit: Decimal = row
        .try_get::<Option<Decimal>, _>("certificate_limit")?
        .unwrap_or(Decimal::ZERO);
    tx.commit().await?;
    let mut reasons = Vec::new();
    if nonempty(certificate_no).is_none() {
        reasons.push("certificate_no kosong");
    }
    if nonempty(pan_no).is_none() {
        reasons.push("pan_no kosong");
    }
    if let Some(from) = valid_from
        && date < from
    {
        reasons.push("tanggal sebelum valid_from");
    }
    if let Some(until) = valid_upto
        && date > until
    {
        reasons.push("tanggal setelah valid_upto");
    }
    if amount > limit {
        reasons.push("amount melebihi certificate_limit");
    }
    let valid = reasons.is_empty();
    let withholding_amount = (amount * rate / Decimal::from(100)).round_dp(2);
    Ok(json!({
        "name": name,
        "valid": valid,
        "reasons": reasons,
        "rate": rate,
        "certificate_limit": limit,
        "amount": amount,
        "withholding_amount": withholding_amount,
    }))
}

async fn validate_ldc_endpoint(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(validate_ldc(&state, &principal, &name, &body).await?))
}

async fn create_import_supplier_invoice(
    state: &AppState,
    principal: &AuthPrincipal,
    payload: &Value,
) -> Result<Value, ServerError> {
    ensure_policy(
        state,
        principal,
        "import_supplier_invoice",
        PermissionAction::Create,
    )
    .await?;
    let map = payload
        .as_object()
        .ok_or_else(|| validation("payload harus berupa objek JSON"))?;
    let company = value_string(map.get("company"))
        .ok_or_else(|| validation("company Import Supplier Invoice wajib diisi"))?;
    ensure_company_allowed(principal, &company)?;
    let invoice_series = value_string(map.get("invoice_series"))
        .ok_or_else(|| validation("invoice_series wajib diisi"))?;
    let item_code =
        value_string(map.get("item_code")).ok_or_else(|| validation("item_code wajib diisi"))?;
    let supplier_group = value_string(map.get("supplier_group"))
        .ok_or_else(|| validation("supplier_group wajib diisi"))?;
    let tax_account = value_string(map.get("tax_account"))
        .ok_or_else(|| validation("tax_account wajib diisi"))?;
    let price_list = value_string(map.get("default_buying_price_list"))
        .ok_or_else(|| validation("default_buying_price_list wajib diisi"))?;
    let zip_file = value_string(map.get("zip_file"));
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let name = format!("ISI-{}", &Uuid::new_v4().simple().to_string()[..12]);
    let status = if zip_file.is_some() {
        "Ready"
    } else {
        "Queued"
    };
    sqlx::query(
        "INSERT INTO doc_import_supplier_invoice \
            (name, invoice_series, company, item_code, supplier_group, tax_account, \
             default_buying_price_list, zip_file, status, owner, modified_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)",
    )
    .bind(&name)
    .bind(&invoice_series)
    .bind(&company)
    .bind(&item_code)
    .bind(&supplier_group)
    .bind(&tax_account)
    .bind(&price_list)
    .bind(&zip_file)
    .bind(status)
    .bind(&principal.user_id)
    .execute(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    Ok(json!({
        "name": name,
        "company": company,
        "invoice_series": invoice_series,
        "status": status,
    }))
}

async fn create_import_supplier_invoice_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(
        create_import_supplier_invoice(&state, &principal, &body).await?,
    ))
}

// ---------------------------------------------------------------------------
// Bulk Transaction
// ---------------------------------------------------------------------------

fn json_to_bind_value(
    field_type: FieldType,
    fieldname: &str,
    value: &Value,
) -> Result<Value, ServerError> {
    match field_type {
        FieldType::Check => Ok(json!(
            value
                .as_bool()
                .or_else(|| value
                    .as_str()
                    .map(|s| s == "1" || s.eq_ignore_ascii_case("true")))
                .unwrap_or(false)
        )),
        FieldType::Int | FieldType::Duration => {
            let number = value
                .as_i64()
                .or_else(|| value.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
                .ok_or_else(|| validation(format!("nilai '{fieldname}' harus angka bulat")))?;
            Ok(json!(number))
        }
        FieldType::Currency | FieldType::Float | FieldType::Percent => {
            let raw = match value {
                Value::Number(number) => number.to_string(),
                Value::String(text) => text.trim().to_owned(),
                _ => return Err(validation(format!("nilai '{fieldname}' harus angka"))),
            };
            let decimal: Decimal = raw
                .parse()
                .map_err(|_| validation(format!("nilai '{fieldname}' tidak valid: {raw}")))?;
            Ok(json!(decimal.normalize().to_string()))
        }
        FieldType::Date => {
            let raw = value_string(Some(value))
                .ok_or_else(|| validation(format!("nilai '{fieldname}' wajib tanggal")))?;
            NaiveDate::parse_from_str(&raw, "%Y-%m-%d")
                .map_err(|_| validation(format!("format tanggal '{fieldname}' tidak valid")))?;
            Ok(json!(raw))
        }
        FieldType::Datetime => {
            let raw = value_string(Some(value))
                .ok_or_else(|| validation(format!("nilai '{fieldname}' wajib datetime")))?;
            chrono::DateTime::parse_from_rfc3339(&raw)
                .or_else(|_| {
                    NaiveDateTime::parse_from_str(&raw, "%Y-%m-%d %H:%M:%S")
                        .map(|dt| dt.and_utc().fixed_offset())
                })
                .map_err(|_| validation(format!("format datetime '{fieldname}' tidak valid")))?;
            Ok(json!(raw))
        }
        FieldType::Time => {
            let raw = value_string(Some(value))
                .ok_or_else(|| validation(format!("nilai '{fieldname}' wajib waktu")))?;
            NaiveTime::parse_from_str(&raw, "%H:%M:%S")
                .or_else(|_| NaiveTime::parse_from_str(&raw, "%H:%M"))
                .map_err(|_| validation(format!("format waktu '{fieldname}' tidak valid")))?;
            Ok(json!(raw))
        }
        _ => match value {
            Value::String(text) => Ok(json!(text)),
            Value::Number(number) => Ok(json!(number.to_string())),
            Value::Bool(flag) => Ok(json!(if *flag { "1" } else { "0" })),
            Value::Null => Ok(Value::Null),
            other => Ok(json!(other.to_string())),
        },
    }
}

async fn bulk_update(
    state: &AppState,
    principal: &AuthPrincipal,
    payload: &Value,
) -> Result<Value, ServerError> {
    ensure_policy(
        state,
        principal,
        "bulk_transaction_log_detail",
        PermissionAction::Write,
    )
    .await?;
    let map = payload
        .as_object()
        .ok_or_else(|| validation("payload bulk update harus berupa objek JSON"))?;
    let document_type = value_string(map.get("document_type"))
        .ok_or_else(|| validation("document_type wajib diisi"))?;
    let field = value_string(map.get("field")).ok_or_else(|| validation("field wajib diisi"))?;
    let update_value = map
        .get("update_value")
        .ok_or_else(|| validation("update_value wajib diisi"))?;
    let spec = state
        .registry
        .get_by_name(&document_type)
        .ok_or_else(|| validation(format!("DocType '{document_type}' tidak dikenal")))?;
    crate::crud::ensure_not_immutable_ledger(spec)?;
    let perm =
        crate::authz::authorize_doctype_action(state, principal, spec, PermissionAction::Write)
            .await?;
    let scopes = crate::authz::load_user_permission_scopes(state, principal).await?;
    let fspec = spec
        .fields
        .iter()
        .find(|f| f.fieldname == field)
        .ok_or_else(|| validation(format!("field '{field}' tidak ada pada {document_type}")))?;
    if fspec.read_only
        || fspec.hidden
        || fspec.is_virtual
        || fspec.fieldtype == FieldType::Password
        || fspec.fieldtype.is_layout_only()
        || fspec.fieldtype.is_child_table()
        || (perm.max_writable_permlevel != u32::MAX
            && fspec.permlevel > perm.max_writable_permlevel)
        || matches!(
            field.as_str(),
            "name" | "docstatus" | "owner" | "creation" | "modified" | "lft" | "rgt"
        )
    {
        return Err(ServerError::Forbidden(format!(
            "field '{field}' tidak boleh diubah melalui bulk update"
        )));
    }
    let mut rule_payload = serde_json::Map::new();
    rule_payload.insert(field.clone(), update_value.clone());
    crate::authz::enforce_authorization_rules(state, principal, spec, &rule_payload, None).await?;
    let typed_value = json_to_bind_value(fspec.fieldtype, &field, update_value)?;
    let names: Vec<String> = map
        .get("names")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let filters = map.get("filters").and_then(Value::as_object);
    let limit = map
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(500)
        .clamp(1, 2000) as i64;
    let table = format!("doc_{}", spec.slug);
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();

    let mut candidates: Vec<(String, Option<String>)> = Vec::new();
    if !names.is_empty() {
        let has_company = spec.fields.iter().any(|f| f.fieldname == "company");
        let sql = if has_company {
            format!("SELECT name, company FROM \"{table}\" WHERE name = ANY($1) LIMIT $2")
        } else {
            format!(
                "SELECT name, NULL::varchar AS company FROM \"{table}\" WHERE name = ANY($1) LIMIT $2"
            )
        };
        for row in sqlx::query(&sql)
            .bind(&names)
            .bind(limit)
            .fetch_all(&mut *conn)
            .await?
        {
            candidates.push((row.try_get("name")?, row.try_get("company")?));
        }
    } else {
        let mut conditions = vec!["TRUE".to_owned()];
        let mut bind_strings: Vec<String> = Vec::new();
        if let Some(filters) = filters {
            for (key, value) in filters {
                if spec.fields.iter().any(|f| f.fieldname == *key) {
                    bind_strings.push(
                        value
                            .as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| value.to_string()),
                    );
                    conditions.push(format!("\"{key}\"::text = ${}", bind_strings.len()));
                }
            }
        }
        if let Some(company) = value_string(map.get("company")) {
            ensure_company_allowed(principal, &company)?;
            if spec.fields.iter().any(|f| f.fieldname == "company") {
                bind_strings.push(company);
                conditions.push(format!("company = ${}", bind_strings.len()));
            }
        }
        let has_company = spec.fields.iter().any(|f| f.fieldname == "company");
        let sql = if has_company {
            format!(
                "SELECT name, company FROM \"{table}\" WHERE {} ORDER BY name LIMIT {}",
                conditions.join(" AND "),
                limit
            )
        } else {
            format!(
                "SELECT name, NULL::varchar AS company FROM \"{table}\" WHERE {} ORDER BY name LIMIT {}",
                conditions.join(" AND "),
                limit
            )
        };
        let mut query = sqlx::query(&sql);
        for value in &bind_strings {
            query = query.bind(value);
        }
        for row in query.fetch_all(&mut *conn).await? {
            candidates.push((row.try_get("name")?, row.try_get("company")?));
        }
    }

    let mut updated = 0u64;
    let mut failed = 0u64;
    let mut updated_names = Vec::new();
    for (name, company) in candidates {
        if let Some(company) = company.as_deref().filter(|value| !value.trim().is_empty())
            && ensure_company_allowed(principal, company).is_err()
        {
            failed += 1;
            insert_bulk_log(
                &mut *conn,
                &principal.user_id,
                &spec.name,
                &name,
                "Failed",
                Some("company di luar cakupan principal"),
            )
            .await?;
            continue;
        }
        if crate::authz::verify_row_rls_access_on(
            &mut *conn,
            principal,
            spec,
            &name,
            perm.if_owner_only,
            &scopes,
            "dokumen berada di luar cakupan User Permission/pemilik",
        )
        .await
        .is_err()
        {
            failed += 1;
            insert_bulk_log(
                &mut *conn,
                &principal.user_id,
                &spec.name,
                &name,
                "Failed",
                Some("akses baris ditolak oleh RLS/User Permission"),
            )
            .await?;
            continue;
        }
        let docstatus: i16 = sqlx::query_scalar(&format!(
            "SELECT \"docstatus\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
        ))
        .bind(&name)
        .fetch_one(&mut *conn)
        .await
        .unwrap_or(2);
        if docstatus == 2 || (docstatus == 1 && !fspec.allow_on_submit) {
            failed += 1;
            insert_bulk_log(
                &mut *conn,
                &principal.user_id,
                &spec.name,
                &name,
                "Failed",
                Some("dokumen berstatus Submitted/Cancelled tidak dapat diubah via bulk update"),
            )
            .await?;
            continue;
        }
        let result = sqlx::query(&format!(
            "UPDATE \"{table}\" SET \"{field}\" = $1::text::{} , modified = NOW(), \
                    modified_by = $2 WHERE name = $3",
            match fspec.fieldtype {
                FieldType::Check => "boolean",
                FieldType::Int | FieldType::Duration => "bigint",
                FieldType::Currency | FieldType::Float | FieldType::Percent => "numeric",
                FieldType::Date => "date",
                FieldType::Datetime => "timestamptz",
                FieldType::Time => "time",
                _ => "varchar",
            }
        ))
        .bind(
            typed_value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| typed_value.to_string()),
        )
        .bind(&principal.user_id)
        .bind(&name)
        .execute(&mut *conn)
        .await;
        match result {
            Ok(_) => {
                updated += 1;
                updated_names.push(name.clone());
                insert_bulk_log(
                    &mut *conn,
                    &principal.user_id,
                    &spec.name,
                    &name,
                    "Success",
                    None,
                )
                .await?;
            }
            Err(err) => {
                failed += 1;
                insert_bulk_log(
                    &mut *conn,
                    &principal.user_id,
                    &spec.name,
                    &name,
                    "Failed",
                    Some(&err.to_string()),
                )
                .await?;
            }
        }
    }
    tx.commit().await?;
    if updated > 0 {
        crate::authz::record_erp_audit_event(
            state,
            principal,
            "BULK_UPDATE",
            &spec.name,
            &format!("{field}:{updated}"),
        )
        .await;
    }
    Ok(json!({
        "document_type": spec.name,
        "field": field,
        "updated": updated,
        "failed": failed,
        "names": updated_names,
    }))
}

async fn insert_bulk_log(
    conn: &mut PgConnection,
    owner: &str,
    doctype: &str,
    transaction_name: &str,
    status: &str,
    error: Option<&str>,
) -> Result<(), ServerError> {
    let now = Utc::now();
    let name = format!("BTLD-{}", Uuid::new_v4().simple());
    sqlx::query(
        "INSERT INTO doc_bulk_transaction_log_detail \
            (name, from_doctype, transaction_name, date, time, transaction_status, \
             error_description, to_doctype, retried, owner, modified_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $2, 0, $8, $8)",
    )
    .bind(&name)
    .bind(doctype)
    .bind(transaction_name)
    .bind(now.date_naive())
    .bind(now.time())
    .bind(status)
    .bind(error)
    .bind(owner)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

async fn bulk_update_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(bulk_update(&state, &principal, &body).await?))
}

async fn bulk_transaction_logs(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(
        &state,
        &principal,
        "bulk_transaction_log_detail",
        PermissionAction::Read,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, from_doctype, transaction_name, date, time, transaction_status, \
                error_description, to_doctype, retried, creation \
         FROM doc_bulk_transaction_log_detail ORDER BY creation DESC LIMIT 100",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "from_doctype": row.try_get::<Option<String>, _>("from_doctype").ok().flatten(),
                "transaction_name": row.try_get::<Option<String>, _>("transaction_name").ok().flatten(),
                "date": row.try_get::<Option<NaiveDate>, _>("date").ok().flatten().map(|d| d.to_string()),
                "transaction_status": row.try_get::<Option<String>, _>("transaction_status").ok().flatten(),
                "error_description": row.try_get::<Option<String>, _>("error_description").ok().flatten(),
                "retried": row.try_get::<Option<i32>, _>("retried").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

// ---------------------------------------------------------------------------
// EDI
// ---------------------------------------------------------------------------

async fn import_code_list(
    state: &AppState,
    principal: &AuthPrincipal,
    payload: &Value,
) -> Result<Value, ServerError> {
    ensure_policy(state, principal, "code_list", PermissionAction::Write).await?;
    ensure_policy(state, principal, "common_code", PermissionAction::Write).await?;
    let map = payload
        .as_object()
        .ok_or_else(|| validation("payload EDI harus berupa objek JSON"))?;
    let code_list_name = value_string(map.get("name")).unwrap_or_else(|| {
        let base = value_string(map.get("title"))
            .unwrap_or_else(|| "CODE-LIST".to_owned())
            .to_ascii_uppercase()
            .replace(' ', "-");
        format!("{base}-{}", &Uuid::new_v4().simple().to_string()[..8])
    });
    let codes = map
        .get("codes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM doc_code_list WHERE name = $1)")
            .bind(&code_list_name)
            .fetch_one(&mut *conn)
            .await?;
    if exists {
        sqlx::query(
            "UPDATE doc_code_list SET \
                title = COALESCE($2, title), canonical_uri = COALESCE($3, canonical_uri), \
                url = COALESCE($4, url), version = COALESCE($5, version), \
                publisher = COALESCE($6, publisher), publisher_id = COALESCE($7, publisher_id), \
                description = COALESCE($8, description), modified = NOW(), modified_by = $9 \
             WHERE name = $1",
        )
        .bind(&code_list_name)
        .bind(value_string(map.get("title")))
        .bind(value_string(map.get("canonical_uri")))
        .bind(value_string(map.get("url")))
        .bind(value_string(map.get("version")))
        .bind(value_string(map.get("publisher")))
        .bind(value_string(map.get("publisher_id")))
        .bind(value_string(map.get("description")))
        .bind(&principal.user_id)
        .execute(&mut *conn)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO doc_code_list \
                (name, title, canonical_uri, url, version, publisher, publisher_id, \
                 description, owner, modified_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $9)",
        )
        .bind(&code_list_name)
        .bind(value_string(map.get("title")))
        .bind(value_string(map.get("canonical_uri")))
        .bind(value_string(map.get("url")))
        .bind(value_string(map.get("version")))
        .bind(value_string(map.get("publisher")))
        .bind(value_string(map.get("publisher_id")))
        .bind(value_string(map.get("description")))
        .bind(&principal.user_id)
        .execute(&mut *conn)
        .await?;
    }
    let mut imported = 0u64;
    let mut updated = 0u64;
    for code in codes {
        let title = value_string(code.get("title"))
            .ok_or_else(|| validation("setiap kode EDI wajib memiliki title"))?;
        let common_code = value_string(code.get("common_code"))
            .ok_or_else(|| validation("setiap kode EDI wajib memiliki common_code"))?;
        let existing: Option<String> = sqlx::query_scalar(
            "SELECT name FROM doc_common_code \
             WHERE code_list = $1 AND common_code = $2 ORDER BY name LIMIT 1",
        )
        .bind(&code_list_name)
        .bind(&common_code)
        .fetch_optional(&mut *conn)
        .await?;
        let code_name = if let Some(existing) = existing {
            sqlx::query(
                "UPDATE doc_common_code SET title = $2, canonical_uri = COALESCE($3, canonical_uri), \
                        description = COALESCE($4, description), \
                        additional_data = COALESCE($5, additional_data), \
                        modified = NOW(), modified_by = $6 \
                 WHERE name = $1",
            )
            .bind(&existing)
            .bind(&title)
            .bind(value_string(code.get("canonical_uri")))
            .bind(value_string(code.get("description")))
            .bind(value_string(code.get("additional_data")))
            .bind(&principal.user_id)
            .execute(&mut *conn)
            .await?;
            updated += 1;
            existing
        } else {
            let name = format!("CC-{}", Uuid::new_v4().simple());
            sqlx::query(
                "INSERT INTO doc_common_code \
                    (name, code_list, canonical_uri, title, common_code, description, \
                     additional_data, owner, modified_by) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8)",
            )
            .bind(&name)
            .bind(&code_list_name)
            .bind(value_string(code.get("canonical_uri")))
            .bind(&title)
            .bind(&common_code)
            .bind(value_string(code.get("description")))
            .bind(value_string(code.get("additional_data")))
            .bind(&principal.user_id)
            .execute(&mut *conn)
            .await?;
            imported += 1;
            name
        };
        if let Some(applies) = code.get("applies_to").and_then(Value::as_array) {
            sqlx::query(
                "DELETE FROM doc_dynamic_link \
                 WHERE parent = $1 AND parenttype = 'Common Code' AND parentfield = 'applies_to'",
            )
            .bind(&code_name)
            .execute(&mut *conn)
            .await?;
            for (idx, row) in applies.iter().enumerate() {
                let doctype = value_string(row.get("link_doctype"))
                    .ok_or_else(|| validation("applies_to wajib memiliki link_doctype"))?;
                let link_name = value_string(row.get("link_name"))
                    .ok_or_else(|| validation("applies_to wajib memiliki link_name"))?;
                sqlx::query(
                    "INSERT INTO doc_dynamic_link \
                        (name, parent, parenttype, parentfield, idx, link_doctype, link_name, \
                         link_title) \
                     VALUES ($1, $2, 'Common Code', 'applies_to', $3, $4, $5, $6)",
                )
                .bind(format!("{code_name}-APP-{}", idx + 1))
                .bind(&code_name)
                .bind(idx as i32 + 1)
                .bind(&doctype)
                .bind(&link_name)
                .bind(value_string(row.get("link_title")))
                .execute(&mut *conn)
                .await?;
            }
        }
    }
    tx.commit().await?;
    Ok(json!({
        "code_list": code_list_name,
        "imported": imported,
        "updated": updated,
        "total": imported + updated,
    }))
}

async fn import_code_list_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(import_code_list(&state, &principal, &body).await?))
}

#[derive(Debug, Default, Deserialize)]
struct CodeQuery {
    q: Option<String>,
}

async fn list_common_codes_endpoint(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<CodeQuery>,
) -> Result<Json<Value>, ServerError> {
    ensure_policy(&state, &principal, "common_code", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let pattern = format!("%{}%", query.q.as_deref().unwrap_or("").trim());
    let rows = sqlx::query(
        "SELECT name, code_list, title, common_code, description, canonical_uri \
         FROM doc_common_code \
         WHERE code_list = $1 AND ($2 = '%%' OR common_code ILIKE $2 OR title ILIKE $2 \
               OR COALESCE(description, '') ILIKE $2) \
         ORDER BY common_code LIMIT 200",
    )
    .bind(&name)
    .bind(&pattern)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "name": row.try_get::<String, _>("name").ok(),
                "code_list": row.try_get::<Option<String>, _>("code_list").ok().flatten(),
                "title": row.try_get::<Option<String>, _>("title").ok().flatten(),
                "common_code": row.try_get::<Option<String>, _>("common_code").ok().flatten(),
                "description": row.try_get::<Option<String>, _>("description").ok().flatten(),
                "canonical_uri": row.try_get::<Option<String>, _>("canonical_uri").ok().flatten(),
            })
        })
        .collect();
    let total = items.len();
    Ok(Json(
        json!({ "code_list": name, "items": items, "total": total }),
    ))
}

#[derive(Debug, Default, Deserialize)]
struct LookupQuery {
    list: Option<String>,
    code: Option<String>,
}

async fn lookup_common_code(
    state: &AppState,
    principal: &AuthPrincipal,
    list: Option<&str>,
    code: &str,
) -> Result<Value, ServerError> {
    ensure_policy(state, principal, "common_code", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let row = sqlx::query(
        "SELECT name, code_list, canonical_uri, title, common_code, description, \
                additional_data FROM doc_common_code \
         WHERE common_code = $1 AND ($2::text IS NULL OR $2 = '' OR code_list = $2) \
         ORDER BY name LIMIT 1",
    )
    .bind(code)
    .bind(list)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| {
        validation(format!(
            "kode umum EDI '{code}' tidak ditemukan pada daftar '{}'",
            list.unwrap_or("*")
        ))
    })?;
    let code_name: String = row.try_get("name")?;
    let applies = sqlx::query(
        "SELECT link_doctype, link_name, link_title FROM doc_dynamic_link \
         WHERE parent = $1 AND parenttype = 'Common Code' AND parentfield = 'applies_to' \
         ORDER BY idx, name",
    )
    .bind(&code_name)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let applies_to: Vec<Value> = applies
        .iter()
        .map(|link| {
            json!({
                "link_doctype": link.try_get::<Option<String>, _>("link_doctype").ok().flatten(),
                "link_name": link.try_get::<Option<String>, _>("link_name").ok().flatten(),
                "link_title": link.try_get::<Option<String>, _>("link_title").ok().flatten(),
            })
        })
        .collect();
    Ok(json!({
        "name": code_name,
        "code_list": row.try_get::<Option<String>, _>("code_list")?,
        "canonical_uri": row.try_get::<Option<String>, _>("canonical_uri")?,
        "title": row.try_get::<Option<String>, _>("title")?,
        "common_code": row.try_get::<Option<String>, _>("common_code")?,
        "description": row.try_get::<Option<String>, _>("description")?,
        "additional_data": row.try_get::<Option<String>, _>("additional_data")?,
        "applies_to": applies_to,
    }))
}

async fn lookup_common_code_endpoint(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Query(query): Query<LookupQuery>,
) -> Result<Json<Value>, ServerError> {
    let code = nonempty(query.code).ok_or_else(|| validation("parameter code wajib diisi"))?;
    Ok(Json(
        lookup_common_code(&state, &principal, query.list.as_deref(), &code).await?,
    ))
}

/// Provider bridge for Phase 3 operational actions.
pub async fn call_domain_action(
    state: &AppState,
    principal: &AuthPrincipal,
    method: &str,
    args: Value,
) -> Result<Value, ServerError> {
    match method {
        "upsert_contact" => upsert_contact(state, principal, &args).await,
        "validate_lower_deduction_certificate" => {
            let name = value_string(args.get("name"))
                .ok_or_else(|| validation("name sertifikat wajib diisi"))?;
            validate_ldc(state, principal, &name, &args).await
        }
        "create_import_supplier_invoice" | "import_supplier_invoices" => {
            create_import_supplier_invoice(state, principal, &args).await
        }
        "bulk_update_documents" | "bulk_update" => bulk_update(state, principal, &args).await,
        "sync_edi_code_list" | "import_code_list" => {
            import_code_list(state, principal, &args).await
        }
        "lookup_common_code" => {
            let code = value_string(args.get("code"))
                .or_else(|| value_string(args.get("common_code")))
                .ok_or_else(|| validation("code wajib diisi"))?;
            let list =
                value_string(args.get("list")).or_else(|| value_string(args.get("code_list")));
            lookup_common_code(state, principal, list.as_deref(), &code).await
        }
        other => Err(ServerError::Validation(format!(
            "aksi domain '{other}' tidak dikenal"
        ))),
    }
}
