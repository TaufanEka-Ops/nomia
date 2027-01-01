use std::collections::{BTreeMap, HashSet};
use std::str::FromStr;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use countimo_metadata::{DoctypeSpec, EntityKind, FieldSpec, FieldType, MetadataRegistry};
use countimo_rbac::{AuthorizedTx, PURPOSE_DOC_PASSWORD, RlsCompiler, SecretCipher};
use countimo_types::{AuthPrincipal, DocStatus, DoctypeSlug, PermissionAction};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::postgres::PgRow;
use sqlx::{Postgres, QueryBuilder, Row, Transaction};

use crate::AppState;
use crate::auth_routes::ApiV1Principal;
use crate::authz;
use crate::autoname::generate_doc_name;
use crate::boot::{LiveVirtualDocProvider, VirtualDocProvider};
use crate::error::ServerError;
use crate::fetch_from::FetchFromResolver;
use crate::tree::TreeEngine;

const PRIVATE_AUTH_SLUGS: &[&str] = &[
    "sys_auth_account",
    "sys_device_session",
    "sys_refresh_token",
    "sys_ai_account_policy",
    "sys_ai_confirmation_challenge",
    "security_audit_log",
];

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

const SYSTEM_COLS: &[&str] = &[
    "name",
    "creation",
    "modified",
    "modified_by",
    "owner",
    "docstatus",
    "idx",
];

fn resolve_spec<'a>(state: &'a AppState, slug_str: &str) -> Result<&'a DoctypeSpec, ServerError> {
    let slug = DoctypeSlug::parse(slug_str).map_err(|e| ServerError::NotFound(e.to_string()))?;
    if slug.as_str().starts_with("sys_") || PRIVATE_AUTH_SLUGS.contains(&slug.as_str()) {
        return Err(ServerError::Forbidden(
            "tabel sistem autentikasi/keamanan tidak dapat diakses lewat CRUD generik".to_owned(),
        ));
    }
    state
        .registry
        .get(slug.as_str())
        .ok_or_else(|| ServerError::NotFound(format!("DocType '{slug_str}' tidak ditemukan")))
}

/// Ordered list of physical columns (system + subtype + spec fields) matching `countimo-codegen` DDL.
fn physical_field_specs(spec: &DoctypeSpec) -> Vec<&FieldSpec> {
    let mut seen: HashSet<&str> = SYSTEM_COLS.iter().copied().collect();
    if spec.kind == EntityKind::Submittable {
        seen.insert("amended_from");
    }
    if spec.kind == EntityKind::ChildTable {
        seen.insert("parent");
        seen.insert("parenttype");
        seen.insert("parentfield");
    }
    if spec.kind == EntityKind::Tree {
        seen.insert("lft");
        seen.insert("rgt");
        seen.insert("is_group");
        if let Some(ref p) = spec.tree_parent_field {
            seen.insert(p.as_str());
        }
    }

    let mut out = Vec::new();
    for f in &spec.fields {
        if f.is_virtual || f.fieldtype.sql_column_type().is_none() {
            continue;
        }
        if seen.insert(f.fieldname.as_str()) {
            out.push(f);
        }
    }
    out
}

pub(crate) fn select_column_list(spec: &DoctypeSpec) -> String {
    let mut cols: Vec<String> = SYSTEM_COLS.iter().map(|c| format!("\"{c}\"")).collect();
    if spec.kind == EntityKind::Submittable {
        cols.push("\"amended_from\"".to_owned());
    }
    if spec.kind == EntityKind::ChildTable {
        cols.push("\"parent\"".to_owned());
        cols.push("\"parenttype\"".to_owned());
        cols.push("\"parentfield\"".to_owned());
    }
    if spec.kind == EntityKind::Tree {
        cols.push("\"lft\"".to_owned());
        cols.push("\"rgt\"".to_owned());
        cols.push("\"is_group\"".to_owned());
        if let Some(ref p) = spec.tree_parent_field {
            cols.push(format!("\"{p}\""));
        }
    }
    for f in physical_field_specs(spec) {
        cols.push(format!("\"{}\"", f.fieldname));
    }
    cols.join(", ")
}

pub(crate) fn row_to_json(
    row: &PgRow,
    spec: &DoctypeSpec,
) -> Result<Map<String, Value>, ServerError> {
    let mut map = Map::new();
    map.insert("name".to_owned(), json!(row.try_get::<String, _>("name")?));
    map.insert(
        "creation".to_owned(),
        json!(row.try_get::<DateTime<Utc>, _>("creation")?.to_rfc3339()),
    );
    map.insert(
        "modified".to_owned(),
        json!(row.try_get::<DateTime<Utc>, _>("modified")?.to_rfc3339()),
    );
    map.insert(
        "modified_by".to_owned(),
        json!(row.try_get::<String, _>("modified_by")?),
    );
    map.insert(
        "owner".to_owned(),
        json!(row.try_get::<String, _>("owner")?),
    );
    map.insert(
        "docstatus".to_owned(),
        json!(row.try_get::<i16, _>("docstatus")?),
    );
    map.insert("idx".to_owned(), json!(row.try_get::<i32, _>("idx")?));

    if spec.kind == EntityKind::Submittable {
        map.insert(
            "amended_from".to_owned(),
            json!(row.try_get::<Option<String>, _>("amended_from")?),
        );
    }
    if spec.kind == EntityKind::ChildTable {
        map.insert(
            "parent".to_owned(),
            json!(row.try_get::<String, _>("parent")?),
        );
        map.insert(
            "parenttype".to_owned(),
            json!(row.try_get::<String, _>("parenttype")?),
        );
        map.insert(
            "parentfield".to_owned(),
            json!(row.try_get::<String, _>("parentfield")?),
        );
    }
    if spec.kind == EntityKind::Tree {
        map.insert("lft".to_owned(), json!(row.try_get::<i32, _>("lft")?));
        map.insert("rgt".to_owned(), json!(row.try_get::<i32, _>("rgt")?));
        map.insert(
            "is_group".to_owned(),
            json!(row.try_get::<bool, _>("is_group")?),
        );
        if let Some(ref p) = spec.tree_parent_field {
            map.insert(
                p.clone(),
                json!(row.try_get::<Option<String>, _>(p.as_str())?),
            );
        }
    }

    for f in physical_field_specs(spec) {
        let col = f.fieldname.as_str();
        let val = match f.fieldtype {
            FieldType::Currency | FieldType::Float | FieldType::Percent => {
                match row.try_get::<Option<Decimal>, _>(col)? {
                    Some(dec) => Value::String(dec.normalize().to_string()),
                    None => Value::Null,
                }
            }
            FieldType::Check => Value::Bool(row.try_get::<bool, _>(col)?),
            FieldType::Int | FieldType::Duration => json!(row.try_get::<i64, _>(col)?),
            FieldType::Date => json!(
                row.try_get::<Option<NaiveDate>, _>(col)?
                    .map(|d| d.to_string())
            ),
            FieldType::Datetime => json!(
                row.try_get::<Option<DateTime<Utc>>, _>(col)?
                    .map(|d| d.to_rfc3339())
            ),
            FieldType::Time => json!(
                row.try_get::<Option<NaiveTime>, _>(col)?
                    .map(|t| t.to_string())
            ),
            FieldType::Json | FieldType::Geolocation => {
                row.try_get::<Option<Value>, _>(col)?.unwrap_or(Value::Null)
            }
            FieldType::Password => Value::Null,
            _ => json!(row.try_get::<Option<String>, _>(col)?),
        };
        map.insert(col.to_owned(), val);
    }
    Ok(map)
}

fn value_as_bool(val: &Value) -> bool {
    match val {
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
        Value::String(s) => {
            let t = s.trim();
            t == "1" || t.eq_ignore_ascii_case("true")
        }
        _ => false,
    }
}

fn value_as_decimal(val: &Value, field: &str) -> Result<Decimal, ServerError> {
    match val {
        Value::Null => Ok(Decimal::ZERO),
        Value::Number(n) => Decimal::from_str(&n.to_string()).map_err(|e| {
            ServerError::Validation(format!("nilai desimal tidak valid di '{field}': {e}"))
        }),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                Ok(Decimal::ZERO)
            } else {
                Decimal::from_str(t).map_err(|e| {
                    ServerError::Validation(format!("nilai desimal tidak valid di '{field}': {e}"))
                })
            }
        }
        _ => Err(ServerError::Validation(format!(
            "nilai '{field}' harus angka/string desimal"
        ))),
    }
}

fn value_as_i64(val: &Value, field: &str) -> Result<i64, ServerError> {
    match val {
        Value::Null => Ok(0),
        Value::Number(n) => n.as_i64().ok_or_else(|| {
            ServerError::Validation(format!("nilai integer tidak valid di '{field}'"))
        }),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                Ok(0)
            } else {
                t.parse::<i64>().map_err(|_| {
                    ServerError::Validation(format!("nilai integer tidak valid di '{field}'"))
                })
            }
        }
        _ => Err(ServerError::Validation(format!(
            "nilai '{field}' harus bilangan bulat"
        ))),
    }
}

fn value_as_opt_string(val: &Value) -> Option<String> {
    match val {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        other => Some(other.to_string()),
    }
}

fn push_typed_bind<'a>(
    qb: &mut QueryBuilder<'a, Postgres>,
    fieldtype: FieldType,
    fieldname: &str,
    val: &Value,
    cipher: &SecretCipher,
) -> Result<(), ServerError> {
    match fieldtype {
        FieldType::Currency | FieldType::Float | FieldType::Percent => {
            qb.push_bind(value_as_decimal(val, fieldname)?);
        }
        FieldType::Check => {
            qb.push_bind(value_as_bool(val));
        }
        FieldType::Int | FieldType::Duration => {
            qb.push_bind(value_as_i64(val, fieldname)?);
        }
        FieldType::Date => {
            let parsed = match val.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                Some(s) if s.eq_ignore_ascii_case("Today") => Some(Utc::now().date_naive()),
                Some(s) => Some(NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| {
                    ServerError::Validation(format!(
                        "format tanggal YYYY-MM-DD tidak valid pada '{fieldname}': {s:?}"
                    ))
                })?),
                None => None,
            };
            qb.push_bind(parsed);
        }
        FieldType::Datetime => {
            let parsed = match val.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                Some(s) if s.eq_ignore_ascii_case("Now") => Some(Utc::now()),
                Some(s) => Some(
                    DateTime::parse_from_rfc3339(s)
                        .map(|d| d.with_timezone(&Utc))
                        .map_err(|_| {
                            ServerError::Validation(format!(
                                "format datetime RFC3339 tidak valid pada '{fieldname}': {s:?}"
                            ))
                        })?,
                ),
                None => None,
            };
            qb.push_bind(parsed);
        }
        FieldType::Time => {
            let parsed = match val.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                Some(s) if s.eq_ignore_ascii_case("Now") => Some(Utc::now().time()),
                Some(s) => Some(
                    NaiveTime::parse_from_str(s, "%H:%M:%S")
                        .or_else(|_| NaiveTime::parse_from_str(s, "%H:%M"))
                        .or_else(|_| NaiveTime::parse_from_str(s, "%H:%M:%S%.f"))
                        .map_err(|_| {
                            ServerError::Validation(format!(
                                "format jam HH:MM:SS tidak valid pada '{fieldname}': {s:?}"
                            ))
                        })?,
                ),
                None => None,
            };
            qb.push_bind(parsed);
        }
        FieldType::Json | FieldType::Geolocation => {
            let opt = if val.is_null() {
                None
            } else {
                Some(val.clone())
            };
            qb.push_bind(opt);
        }
        FieldType::Password => {
            let bytes = match val.as_str().filter(|s| !s.is_empty()) {
                Some(s) => Some(cipher.encrypt_str(PURPOSE_DOC_PASSWORD, s)?.into_bytes()),
                None => None,
            };
            qb.push_bind(bytes);
        }
        _ => {
            qb.push_bind(value_as_opt_string(val));
        }
    }
    Ok(())
}

fn default_value_for(f: &FieldSpec) -> Option<Value> {
    let raw = f.default_value.as_deref()?.trim();
    if raw.is_empty() {
        return None;
    }
    match f.fieldtype {
        FieldType::Date if raw.eq_ignore_ascii_case("Today") => {
            Some(Value::String(Utc::now().date_naive().to_string()))
        }
        FieldType::Datetime
            if raw.eq_ignore_ascii_case("Now") || raw.eq_ignore_ascii_case("Today") =>
        {
            Some(Value::String(Utc::now().to_rfc3339()))
        }
        FieldType::Time if raw.eq_ignore_ascii_case("Now") => {
            Some(Value::String(Utc::now().format("%H:%M:%S").to_string()))
        }
        FieldType::Check => Some(Value::Bool(raw == "1" || raw.eq_ignore_ascii_case("true"))),
        _ => Some(Value::String(raw.to_owned())),
    }
}

fn validate_required_fields(
    spec: &DoctypeSpec,
    payload: &Map<String, Value>,
) -> Result<(), ServerError> {
    for f in &spec.fields {
        if !f.reqd
            || f.read_only
            || f.hidden
            || f.is_virtual
            || f.fieldtype.is_layout_only()
            || f.fieldtype.is_child_table()
            || f.fieldname == "naming_series"
            || f.default_value.is_some()
        {
            continue;
        }
        // Only enforce unconditionally required fields when mandatory_depends_on is unset.
        if f.mandatory_depends_on.is_some() {
            continue;
        }
        let present = match payload.get(&f.fieldname) {
            None | Some(Value::Null) => false,
            Some(Value::String(s)) => !s.trim().is_empty(),
            _ => true,
        };
        if !present {
            return Err(ServerError::Validation(format!(
                "kolom wajib '{}' ({}) belum diisi pada {}",
                f.label_id, f.fieldname, spec.label_id
            )));
        }
    }
    Ok(())
}

async fn attach_children(
    tx: &mut Transaction<'_, Postgres>,
    registry: &MetadataRegistry,
    spec: &DoctypeSpec,
    doc: &mut Map<String, Value>,
    parent_name: &str,
) -> Result<(), ServerError> {
    for f in &spec.fields {
        if !f.fieldtype.is_child_table() {
            continue;
        }
        let Some(ref child_name) = f.options.child_doctype else {
            continue;
        };
        let Some(child_spec) = registry.get_by_name(child_name) else {
            continue;
        };
        let child_table = format!("doc_{}", child_spec.slug);
        let cols = select_column_list(child_spec);
        let sql = format!(
            "SELECT {cols} FROM \"{child_table}\" WHERE \"parenttype\" = $1 AND \"parent\" = $2 AND \"parentfield\" = $3 ORDER BY \"idx\" ASC"
        );
        let rows = sqlx::query(&sql)
            .bind(&spec.name)
            .bind(parent_name)
            .bind(&f.fieldname)
            .fetch_all(&mut **tx)
            .await?;

        let mut items = Vec::with_capacity(rows.len());
        for row in &rows {
            items.push(Value::Object(row_to_json(row, child_spec)?));
        }
        doc.insert(f.fieldname.clone(), Value::Array(items));
    }
    Ok(())
}

/// Serializes and checks the `(production_plan, production_plan_item)` key of
/// a Work Order. The tuple has no DB unique constraint because the spec/codegen
/// surface only supports single-field unique indexes, so every write path must
/// take this transaction-scoped advisory lock before checking.
///
/// Returns the name of another non-cancelled Work Order holding the tuple.
pub(crate) async fn lock_work_order_production_plan_item(
    tx: &mut Transaction<'_, Postgres>,
    company: &str,
    production_plan: Option<&str>,
    production_plan_item: Option<&str>,
    exclude_name: Option<&str>,
) -> Result<Option<String>, ServerError> {
    let (Some(plan), Some(item)) = (production_plan, production_plan_item) else {
        return Ok(None);
    };
    let (plan, item) = (plan.trim(), item.trim());
    if plan.is_empty() || item.is_empty() {
        return Ok(None);
    }
    let lock_key = format!("work_order:{company}:{plan}:{item}");
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(&lock_key)
        .execute(&mut **tx)
        .await?;
    let existing: Option<String> = sqlx::query_scalar(
        "SELECT name FROM doc_work_order \
         WHERE company = $1 AND production_plan = $2 AND production_plan_item = $3 \
           AND docstatus <> 2 AND ($4::text IS NULL OR name <> $4) \
         ORDER BY name LIMIT 1",
    )
    .bind(company)
    .bind(plan)
    .bind(item)
    .bind(exclude_name)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(existing)
}

pub(crate) async fn insert_physical_row(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    name: &str,
    payload: &Map<String, Value>,
    owner_user_id: &str,
    parent_ctx: Option<(&str, &str, &str, i32)>,
    cipher: &SecretCipher,
) -> Result<(), ServerError> {
    let table = format!("doc_{}", spec.slug);
    let field_map: BTreeMap<&str, &FieldSpec> = physical_field_specs(spec)
        .into_iter()
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    let mut qb: QueryBuilder<'_, Postgres> = QueryBuilder::new(format!(
        "INSERT INTO \"{table}\" (\"name\", \"owner\", \"modified_by\""
    ));
    let mut vals: Vec<(String, BindValue)> = vec![
        (
            "owner".to_owned(),
            BindValue::Text(Some(owner_user_id.to_owned())),
        ),
        (
            "modified_by".to_owned(),
            BindValue::Text(Some(owner_user_id.to_owned())),
        ),
    ];

    if let Some((p_name, p_type, p_field, idx)) = parent_ctx {
        qb.push(", \"parent\", \"parenttype\", \"parentfield\", \"idx\"");
        vals.push((
            "parent".to_owned(),
            BindValue::Text(Some(p_name.to_owned())),
        ));
        vals.push((
            "parenttype".to_owned(),
            BindValue::Text(Some(p_type.to_owned())),
        ));
        vals.push((
            "parentfield".to_owned(),
            BindValue::Text(Some(p_field.to_owned())),
        ));
        vals.push(("idx".to_owned(), BindValue::Int4(idx)));
    }

    if spec.kind == EntityKind::Submittable
        && let Some(am) = payload.get("amended_from").and_then(Value::as_str)
    {
        qb.push(", \"amended_from\"");
        vals.push((
            "amended_from".to_owned(),
            BindValue::Text(Some(am.to_owned())),
        ));
    }

    if spec.kind == EntityKind::Tree {
        if let Some(v) = payload.get("lft") {
            qb.push(", \"lft\"");
            vals.push((
                "lft".to_owned(),
                BindValue::Int4(value_as_i64(v, "lft")? as i32),
            ));
        }
        if let Some(v) = payload.get("rgt") {
            qb.push(", \"rgt\"");
            vals.push((
                "rgt".to_owned(),
                BindValue::Int4(value_as_i64(v, "rgt")? as i32),
            ));
        }
        if let Some(v) = payload.get("is_group") {
            qb.push(", \"is_group\"");
            vals.push(("is_group".to_owned(), BindValue::Bool(value_as_bool(v))));
        }
        if let Some(ref p_col) = spec.tree_parent_field
            && let Some(v) = payload.get(p_col)
        {
            qb.push(format!(", \"{p_col}\""));
            vals.push((p_col.clone(), BindValue::Text(value_as_opt_string(v))));
        }
    }

    // Collect regular physical fields from payload or default_value
    let mut col_binds: Vec<(&FieldSpec, Value)> = Vec::new();
    for (col_name, fspec) in &field_map {
        if let Some(v) = payload.get(*col_name) {
            qb.push(format!(", \"{col_name}\""));
            col_binds.push((*fspec, v.clone()));
        } else if let Some(def) = default_value_for(fspec) {
            qb.push(format!(", \"{col_name}\""));
            col_binds.push((*fspec, def));
        }
    }

    qb.push(") VALUES (");
    qb.push_bind(name.to_owned());
    for (_, b) in vals {
        qb.push(", ");
        match b {
            BindValue::Text(s) => {
                qb.push_bind(s);
            }
            BindValue::Int4(n) => {
                qb.push_bind(n);
            }
            BindValue::Bool(v) => {
                qb.push_bind(v);
            }
        }
    }
    for (fspec, v) in &col_binds {
        qb.push(", ");
        push_typed_bind(&mut qb, fspec.fieldtype, &fspec.fieldname, v, cipher)?;
    }
    qb.push(")");

    qb.build().execute(&mut **tx).await?;
    Ok(())
}

enum BindValue {
    Text(Option<String>),
    Int4(i32),
    Bool(bool),
}

pub(crate) async fn replace_children(
    tx: &mut Transaction<'_, Postgres>,
    state: &AppState,
    parent_spec: &DoctypeSpec,
    parent_name: &str,
    payload: &Map<String, Value>,
    owner_user_id: &str,
    delete_existing: bool,
) -> Result<(), ServerError> {
    for f in &parent_spec.fields {
        if !f.fieldtype.is_child_table() {
            continue;
        }
        let Some(arr) = payload.get(&f.fieldname).and_then(Value::as_array) else {
            continue;
        };
        let Some(ref child_name) = f.options.child_doctype else {
            continue;
        };
        let Some(child_spec) = state.registry.get_by_name(child_name) else {
            continue;
        };
        let child_table = format!("doc_{}", child_spec.slug);
        if delete_existing {
            sqlx::query(&format!(
                "DELETE FROM \"{child_table}\" WHERE \"parenttype\" = $1 AND \"parent\" = $2 AND \"parentfield\" = $3"
            ))
            .bind(&parent_spec.name)
            .bind(parent_name)
            .bind(&f.fieldname)
            .execute(&mut **tx)
            .await?;
        }
        for (i, row_val) in arr.iter().enumerate() {
            let row_map = row_val.as_object().ok_or_else(|| {
                ServerError::Validation(format!(
                    "baris pada tabel anak '{}' harus berupa objek JSON",
                    f.fieldname
                ))
            })?;
            let child_row_name = generate_doc_name(tx, child_spec, row_map).await?;
            insert_physical_row(
                tx,
                child_spec,
                &child_row_name,
                row_map,
                owner_user_id,
                Some((parent_name, &parent_spec.name, &f.fieldname, (i + 1) as i32)),
                state.auth_service.cipher(),
            )
            .await?;
        }
    }
    Ok(())
}

async fn read_single_doc(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
) -> Result<Map<String, Value>, ServerError> {
    let rows = sqlx::query(
        r#"SELECT "field", "value", "modified", "modified_by" FROM "sys_singles" WHERE "doctype" = $1"#,
    )
    .bind(&spec.name)
    .fetch_all(&mut **tx)
    .await?;

    let stored: BTreeMap<String, Option<String>> = rows
        .into_iter()
        .map(|r| {
            (
                r.get::<String, _>("field"),
                r.get::<Option<String>, _>("value"),
            )
        })
        .collect();

    let mut doc = Map::new();
    doc.insert("name".to_owned(), Value::String(spec.name.clone()));
    doc.insert("doctype".to_owned(), Value::String(spec.name.clone()));
    doc.insert("docstatus".to_owned(), json!(0));

    for f in &spec.fields {
        if f.fieldtype.is_layout_only() || f.fieldtype.is_child_table() || f.is_virtual {
            continue;
        }
        let raw_opt = stored.get(&f.fieldname).and_then(|v| v.as_deref());
        let val = match (f.fieldtype, raw_opt) {
            (FieldType::Password, _) => Value::Null,
            (FieldType::Check, Some(s)) => Value::Bool(s == "1" || s.eq_ignore_ascii_case("true")),
            (FieldType::Check, None) => Value::Bool(false),
            (FieldType::Int | FieldType::Duration, Some(s)) => {
                json!(s.parse::<i64>().unwrap_or(0))
            }
            (FieldType::Int | FieldType::Duration, None) => json!(0),
            (FieldType::Currency | FieldType::Float | FieldType::Percent, Some(s)) => {
                Value::String(s.to_owned())
            }
            (FieldType::Currency | FieldType::Float | FieldType::Percent, None) => {
                Value::String("0".to_owned())
            }
            (_, Some(s)) => Value::String(s.to_owned()),
            (_, None) => default_value_for(f).unwrap_or(Value::Null),
        };
        doc.insert(f.fieldname.clone(), val);
    }
    Ok(doc)
}

async fn upsert_single_doc(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    payload: &Map<String, Value>,
    modified_by: &str,
    cipher: &SecretCipher,
) -> Result<Map<String, Value>, ServerError> {
    let allowed: BTreeMap<&str, &FieldSpec> = spec
        .fields
        .iter()
        .filter(|f| !f.fieldtype.is_layout_only() && !f.fieldtype.is_child_table() && !f.is_virtual)
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    for (key, val) in payload {
        let Some(fspec) = allowed.get(key.as_str()) else {
            continue;
        };
        let as_text = match fspec.fieldtype {
            FieldType::Check => Some(if value_as_bool(val) { "1" } else { "0" }.to_owned()),
            FieldType::Currency | FieldType::Float | FieldType::Percent => Some(
                value_as_decimal(val, &fspec.fieldname)?
                    .normalize()
                    .to_string(),
            ),
            FieldType::Int | FieldType::Duration => {
                Some(value_as_i64(val, &fspec.fieldname)?.to_string())
            }
            FieldType::Password => match val.as_str().filter(|s| !s.is_empty()) {
                Some(s) => Some(cipher.encrypt_str(PURPOSE_DOC_PASSWORD, s)?),
                None => None,
            },
            _ => value_as_opt_string(val),
        };
        sqlx::query(
            r#"
            INSERT INTO "sys_singles" ("doctype", "field", "value", "modified", "modified_by")
            VALUES ($1, $2, $3, NOW(), $4)
            ON CONFLICT ("doctype", "field") DO UPDATE
                SET "value" = EXCLUDED."value",
                    "modified" = NOW(),
                    "modified_by" = EXCLUDED."modified_by"
            "#,
        )
        .bind(&spec.name)
        .bind(key)
        .bind(as_text)
        .bind(modified_by)
        .execute(&mut **tx)
        .await?;
    }
    read_single_doc(tx, spec).await
}

pub async fn health(State(state): State<AppState>) -> Result<Json<Value>, ServerError> {
    let tables: i64 = sqlx::query(
        "SELECT COUNT(*) FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_name LIKE 'doc\\_%' ESCAPE '\\'",
    )
    .fetch_one(&state.pool)
    .await?
    .get(0);

    Ok(Json(json!({
        "status": "ok",
        "mode": "phase_1",
        "doctypes": state.registry.len(),
        "physical_tables": tables
    })))
}

pub async fn list_meta_doctypes(State(state): State<AppState>) -> Json<Value> {
    let items: Vec<Value> = state
        .registry
        .doctypes()
        .map(|d| {
            json!({
                "slug": d.slug,
                "name": d.name,
                "label_id": d.label_id,
                "module": d.module,
                "area_nav": d.area_nav,
                "kind": d.kind,
                "field_count": d.fields.len(),
            })
        })
        .collect();
    Json(json!({ "count": items.len(), "doctypes": items }))
}

pub async fn get_meta_doctype(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(&state, &slug)?;
    Ok(Json(
        serde_json::to_value(spec).map_err(|e| ServerError::Internal(e.to_string()))?,
    ))
}

pub async fn v1_list_docs(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<ListQuery>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    v1_list_docs_inner(&state, &slug, &query, &principal).await
}

async fn v1_list_docs_inner(
    state: &AppState,
    slug: &str,
    query: &ListQuery,
    principal: &AuthPrincipal,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(state, slug)?;
    let perm =
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Read).await?;

    if spec.kind == EntityKind::Single {
        let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;
        let mut doc = read_single_doc(auth_tx.tx_mut(), spec).await?;
        auth_tx.commit().await?;
        RlsCompiler::redact_document_fields(&mut doc, spec, perm.max_readable_permlevel);
        return Ok(Json(json!({ "items": [doc], "total": 1 })));
    }
    if spec.kind == EntityKind::Virtual {
        let provider = LiveVirtualDocProvider;
        let items = provider.list_virtual(spec, query.q.as_deref());
        let total = items.len();
        return Ok(Json(json!({ "items": items, "total": total })));
    }

    let scopes = authz::load_user_permission_scopes(state, principal).await?;
    let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;

    let table = format!("doc_{}", spec.slug);
    let cols = select_column_list(spec);
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let offset = query.offset.unwrap_or(0).max(0);
    let q = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let mut qb: QueryBuilder<'_, Postgres> =
        QueryBuilder::new(format!("SELECT {cols} FROM \"{table}\" WHERE 1=1"));
    let mut count_qb: QueryBuilder<'_, Postgres> =
        QueryBuilder::new(format!("SELECT COUNT(*) FROM \"{table}\" WHERE 1=1"));

    RlsCompiler::push_and_rls_where(&mut qb, principal, spec, perm.if_owner_only, &scopes);
    RlsCompiler::push_and_rls_where(&mut count_qb, principal, spec, perm.if_owner_only, &scopes);

    if let Some(ref pattern) = q {
        let title_col = spec
            .title_field
            .as_deref()
            .filter(|t| physical_field_specs(spec).iter().any(|f| f.fieldname == *t));
        if let Some(tc) = title_col {
            qb.push(" AND (\"name\" ILIKE ");
            qb.push_bind(pattern.clone());
            qb.push(format!(" OR CAST(\"{tc}\" AS TEXT) ILIKE "));
            qb.push_bind(pattern.clone());
            qb.push(")");

            count_qb.push(" AND (\"name\" ILIKE ");
            count_qb.push_bind(pattern.clone());
            count_qb.push(format!(" OR CAST(\"{tc}\" AS TEXT) ILIKE "));
            count_qb.push_bind(pattern.clone());
            count_qb.push(")");
        } else {
            qb.push(" AND \"name\" ILIKE ");
            qb.push_bind(pattern.clone());
            count_qb.push(" AND \"name\" ILIKE ");
            count_qb.push_bind(pattern.clone());
        }
    }

    qb.push(" ORDER BY \"modified\" DESC, \"name\" ASC LIMIT ");
    qb.push_bind(limit);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let rows = qb.build().fetch_all(&mut **auth_tx.tx_mut()).await?;
    let total: i64 = count_qb
        .build()
        .fetch_one(&mut **auth_tx.tx_mut())
        .await?
        .get(0);
    auth_tx.commit().await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        let mut doc = row_to_json(row, spec)?;
        RlsCompiler::redact_document_fields(&mut doc, spec, perm.max_readable_permlevel);
        items.push(Value::Object(doc));
    }
    Ok(Json(json!({ "items": items, "total": total })))
}

pub async fn v1_get_doc(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    v1_get_doc_inner(&state, &slug, &name, &principal).await
}

async fn v1_get_doc_inner(
    state: &AppState,
    slug: &str,
    name: &str,
    principal: &AuthPrincipal,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(state, slug)?;
    let perm =
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Read).await?;

    if spec.kind == EntityKind::Single {
        let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;
        let mut doc = read_single_doc(auth_tx.tx_mut(), spec).await?;
        auth_tx.commit().await?;
        RlsCompiler::redact_document_fields(&mut doc, spec, perm.max_readable_permlevel);
        return Ok(Json(Value::Object(doc)));
    }
    if spec.kind == EntityKind::Virtual {
        let provider = LiveVirtualDocProvider;
        let doc = provider.get_virtual(spec, name).ok_or_else(|| {
            ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id))
        })?;
        return Ok(Json(doc));
    }

    let scopes = authz::load_user_permission_scopes(state, principal).await?;
    let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let table = format!("doc_{}", spec.slug);
    let cols = select_column_list(spec);
    let sql = format!("SELECT {cols} FROM \"{table}\" WHERE \"name\" = $1");
    let row = sqlx::query(&sql)
        .bind(name)
        .fetch_optional(&mut **auth_tx.tx_mut())
        .await?
        .ok_or_else(|| {
            ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id))
        })?;

    authz::verify_row_rls_access(
        auth_tx.tx_mut(),
        principal,
        spec,
        name,
        perm.if_owner_only,
        &scopes,
        "dokumen ini berada di luar cakupan User Permission / kepemilikan akun Anda",
    )
    .await?;

    let mut doc = row_to_json(&row, spec)?;
    attach_children(auth_tx.tx_mut(), &state.registry, spec, &mut doc, name).await?;
    auth_tx.commit().await?;
    RlsCompiler::redact_document_fields(&mut doc, spec, perm.max_readable_permlevel);
    Ok(Json(Value::Object(doc)))
}

const IMMUTABLE_LEDGER_SLUGS: &[&str] = &[
    "gl_entry",
    "stock_ledger_entry",
    "payment_ledger_entry",
    "bin",
    "repost_item_valuation_log",
];

const COMMERCIAL_TOTAL_SLUGS: &[&str] = &[
    "sales_invoice",
    "purchase_invoice",
    "sales_order",
    "purchase_order",
];

const READ_ONLY_CLIENT_ALLOWLIST: &[&str] = &["amended_from", "return_against"];

pub fn is_immutable_ledger_slug(slug: &str) -> bool {
    IMMUTABLE_LEDGER_SLUGS.contains(&slug)
}

pub(crate) fn ensure_not_immutable_ledger(spec: &DoctypeSpec) -> Result<(), ServerError> {
    if is_immutable_ledger_slug(&spec.slug) {
        return Err(ServerError::Forbidden(format!(
            "tabel ledger '{}' bersifat permanen dan tidak boleh diubah langsung melalui Generic CRUD; gunakan endpoint submit/cancel/repost resmi",
            spec.slug
        )));
    }
    Ok(())
}

/// Strips client-supplied tree interval fields (`lft`/`rgt`) and `read_only` metadata fields
/// (except the narrow workflow-link allowlist) so server engines remain the sole source of truth.
pub(crate) fn strip_protected_fields(spec: &DoctypeSpec, payload: &mut Map<String, Value>) {
    if spec.kind == EntityKind::Tree {
        payload.remove("lft");
        payload.remove("rgt");
    }
    let read_only_fields: Vec<String> = spec
        .fields
        .iter()
        .filter(|f| f.read_only && !READ_ONLY_CLIENT_ALLOWLIST.contains(&f.fieldname.as_str()))
        .map(|f| f.fieldname.clone())
        .collect();
    for field in read_only_fields {
        payload.remove(&field);
    }
}

fn json_to_decimal_or_zero(value: Option<&Value>) -> Decimal {
    match value {
        Some(Value::String(s)) => s.trim().parse::<Decimal>().unwrap_or(Decimal::ZERO),
        Some(Value::Number(n)) => n.to_string().parse::<Decimal>().unwrap_or(Decimal::ZERO),
        _ => Decimal::ZERO,
    }
}

/// Recomputes commercial header totals from child `items` and `taxes` using exact `Decimal`.
pub(crate) fn recalculate_commercial_totals(
    spec: &DoctypeSpec,
    payload: &mut Map<String, Value>,
    existing_doc: Option<&Map<String, Value>>,
    doc_status: DocStatus,
) {
    if !COMMERCIAL_TOTAL_SLUGS.contains(&spec.slug.as_str()) {
        return;
    }

    let items_source = payload
        .get("items")
        .or_else(|| existing_doc.and_then(|d| d.get("items")));
    let mut items_total = Decimal::ZERO;
    let mut total_qty = Decimal::ZERO;
    if let Some(Value::Array(items)) = items_source {
        for item in items {
            if let Some(obj) = item.as_object() {
                let qty = json_to_decimal_or_zero(obj.get("qty"));
                let rate = json_to_decimal_or_zero(obj.get("rate"));
                let has_qty_and_rate = obj.contains_key("qty") && obj.contains_key("rate");
                let line_amount = if has_qty_and_rate {
                    (qty * rate).round_dp(4)
                } else {
                    json_to_decimal_or_zero(obj.get("amount")).round_dp(4)
                };
                total_qty += qty;
                items_total += line_amount;
            }
        }
    }

    let disc_amount_raw = json_to_decimal_or_zero(
        payload
            .get("discount_amount")
            .or_else(|| existing_doc.and_then(|d| d.get("discount_amount"))),
    );
    let disc_pct_raw = json_to_decimal_or_zero(
        payload
            .get("additional_discount_percentage")
            .or_else(|| existing_doc.and_then(|d| d.get("additional_discount_percentage"))),
    );
    let discount = if disc_amount_raw > Decimal::ZERO {
        disc_amount_raw
    } else if disc_pct_raw > Decimal::ZERO {
        (items_total * disc_pct_raw / Decimal::from(100)).round_dp(4)
    } else {
        Decimal::ZERO
    };
    let net_total = (items_total - discount).max(Decimal::ZERO);

    let taxes_source = payload
        .get("taxes")
        .or_else(|| existing_doc.and_then(|d| d.get("taxes")));
    let mut total_taxes = Decimal::ZERO;
    if let Some(Value::Array(taxes)) = taxes_source {
        for tax in taxes {
            if let Some(obj) = tax.as_object() {
                let row_tax = json_to_decimal_or_zero(obj.get("tax_amount")).round_dp(4);
                let is_deduct = obj
                    .get("add_deduct_tax")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.trim().eq_ignore_ascii_case("Deduct"));
                if is_deduct {
                    total_taxes -= row_tax;
                } else {
                    total_taxes += row_tax;
                }
            }
        }
    }

    let conversion_rate = {
        let cr = json_to_decimal_or_zero(
            payload
                .get("conversion_rate")
                .or_else(|| existing_doc.and_then(|d| d.get("conversion_rate"))),
        );
        if cr > Decimal::ZERO { cr } else { Decimal::ONE }
    };

    let grand_total = (net_total + total_taxes).round_dp(2);
    let base_total = (items_total * conversion_rate).round_dp(2);
    let base_net_total = (net_total * conversion_rate).round_dp(2);
    let base_total_taxes = (total_taxes * conversion_rate).round_dp(2);
    let base_grand_total = (grand_total * conversion_rate).round_dp(2);

    let has_field = |name: &str| spec.fields.iter().any(|f| f.fieldname == name);
    let set_dec = |map: &mut Map<String, Value>, name: &str, val: Decimal| {
        if has_field(name) {
            map.insert(name.to_owned(), Value::String(val.normalize().to_string()));
        }
    };

    if doc_status == DocStatus::Draft {
        set_dec(payload, "total_qty", total_qty);
        set_dec(payload, "total", items_total.round_dp(2));
        set_dec(payload, "net_total", net_total.round_dp(2));
        set_dec(payload, "total_taxes_and_charges", total_taxes.round_dp(2));
        set_dec(payload, "grand_total", grand_total);
        set_dec(payload, "base_total", base_total);
        set_dec(payload, "base_net_total", base_net_total);
        set_dec(payload, "base_total_taxes_and_charges", base_total_taxes);
        set_dec(payload, "base_grand_total", base_grand_total);
        if matches!(spec.slug.as_str(), "sales_invoice" | "purchase_invoice") {
            set_dec(payload, "outstanding_amount", grand_total);
        }
    }
}

pub async fn v1_create_doc(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<Value>), ServerError> {
    v1_create_doc_inner(&state, &slug, &principal, body).await
}

async fn v1_create_doc_inner(
    state: &AppState,
    slug: &str,
    principal: &AuthPrincipal,
    body: Value,
) -> Result<(StatusCode, Json<Value>), ServerError> {
    let spec = resolve_spec(state, slug)?;
    ensure_not_immutable_ledger(spec)?;
    let perm =
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Create).await?;
    if spec.kind == EntityKind::Virtual {
        return Err(ServerError::Validation(
            "dokumen Virtual bersifat baca-saja dan tidak dapat dibuat".to_owned(),
        ));
    }

    let mut payload = body
        .as_object()
        .cloned()
        .ok_or_else(|| ServerError::Validation("body JSON harus berupa objek".to_owned()))?;

    RlsCompiler::check_writable_fields(&payload, spec, perm.max_writable_permlevel)?;
    strip_protected_fields(spec, &mut payload);
    recalculate_commercial_totals(spec, &mut payload, None, DocStatus::Draft);
    authz::enforce_authorization_rules(state, principal, spec, &payload, None).await?;

    if spec.kind == EntityKind::Single {
        let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;
        FetchFromResolver::resolve_for_write(auth_tx.tx_mut(), &state.registry, spec, &mut payload)
            .await?;
        let mut saved = upsert_single_doc(
            auth_tx.tx_mut(),
            spec,
            &payload,
            &principal.user_id,
            state.auth_service.cipher(),
        )
        .await?;
        auth_tx.commit().await?;
        RlsCompiler::redact_document_fields(&mut saved, spec, perm.max_readable_permlevel);
        return Ok((StatusCode::CREATED, Json(Value::Object(saved))));
    }

    validate_required_fields(spec, &payload)?;

    let scopes = authz::load_user_permission_scopes(state, principal).await?;
    let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;
    FetchFromResolver::resolve_for_write(auth_tx.tx_mut(), &state.registry, spec, &mut payload)
        .await?;
    if spec.slug == "work_order" {
        let company = payload
            .get("company")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let plan = payload.get("production_plan").and_then(Value::as_str);
        let item = payload.get("production_plan_item").and_then(Value::as_str);
        if let Some(existing) =
            lock_work_order_production_plan_item(auth_tx.tx_mut(), company, plan, item, None)
                .await?
        {
            return Err(ServerError::Conflict(format!(
                "Work Order '{existing}' sudah memakai Production Plan item tersebut"
            )));
        }
    }

    let name = generate_doc_name(auth_tx.tx_mut(), spec, &payload).await?;
    let parent_ctx = if spec.kind == EntityKind::ChildTable {
        let p = payload
            .get("parent")
            .and_then(Value::as_str)
            .unwrap_or("STANDALONE")
            .to_owned();
        let pt = payload
            .get("parenttype")
            .and_then(Value::as_str)
            .unwrap_or("Standalone")
            .to_owned();
        let pf = payload
            .get("parentfield")
            .and_then(Value::as_str)
            .unwrap_or("items")
            .to_owned();
        Some((p, pt, pf, 1))
    } else {
        None
    };

    if spec.kind == EntityKind::Tree && !payload.contains_key("lft") && !payload.contains_key("rgt")
    {
        let p_col = TreeEngine::parent_column(spec);
        let parent_val = payload
            .get(&p_col)
            .and_then(Value::as_str)
            .map(str::to_owned);
        if let Some(ref p) = parent_val
            && !p.trim().is_empty()
        {
            // Only allocate interval via TreeEngine if parent row already exists; else allow standalone root/legacy spike seed
            let table = format!("doc_{}", spec.slug);
            let parent_exists: bool = sqlx::query(&format!(
                "SELECT EXISTS(SELECT 1 FROM \"{table}\" WHERE \"name\" = $1)"
            ))
            .bind(p.trim())
            .fetch_one(&mut **auth_tx.tx_mut())
            .await?
            .get(0);
            if parent_exists {
                let (lft, rgt) =
                    TreeEngine::insert_node(auth_tx.tx_mut(), spec, &name, Some(p.trim())).await?;
                payload.insert("lft".to_owned(), json!(lft));
                payload.insert("rgt".to_owned(), json!(rgt));
            } else {
                payload.insert("lft".to_owned(), json!(1));
                payload.insert("rgt".to_owned(), json!(2));
            }
        } else {
            let (lft, rgt) = TreeEngine::insert_node(auth_tx.tx_mut(), spec, &name, None).await?;
            payload.insert("lft".to_owned(), json!(lft));
            payload.insert("rgt".to_owned(), json!(rgt));
        }
    }

    let parent_ref = parent_ctx
        .as_ref()
        .map(|(p, pt, pf, idx)| (p.as_str(), pt.as_str(), pf.as_str(), *idx));
    insert_physical_row(
        auth_tx.tx_mut(),
        spec,
        &name,
        &payload,
        &principal.user_id,
        parent_ref,
        state.auth_service.cipher(),
    )
    .await?;
    replace_children(
        auth_tx.tx_mut(),
        state,
        spec,
        &name,
        &payload,
        &principal.user_id,
        false,
    )
    .await?;

    authz::verify_row_rls_access(
        auth_tx.tx_mut(),
        principal,
        spec,
        &name,
        perm.if_owner_only,
        &scopes,
        "dokumen baru berada di luar cakupan User Permission akun Anda",
    )
    .await?;

    auth_tx.commit().await?;
    authz::record_erp_audit_event(state, principal, "DOC_CREATE", &spec.name, &name).await;

    let Json(created) = v1_get_doc_inner(state, slug, &name, principal).await?;
    crate::messaging_routes::emit_document_webhooks(
        state,
        principal,
        &spec.name,
        "after_insert",
        &created,
    )
    .await;
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn v1_update_doc(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    v1_update_doc_inner(&state, &slug, &name, &principal, body).await
}

async fn v1_update_doc_inner(
    state: &AppState,
    slug: &str,
    name: &str,
    principal: &AuthPrincipal,
    body: Value,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(state, slug)?;
    ensure_not_immutable_ledger(spec)?;
    let perm =
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Write).await?;
    if spec.kind == EntityKind::Virtual {
        return Err(ServerError::Validation(
            "dokumen Virtual bersifat baca-saja dan tidak dapat diubah".to_owned(),
        ));
    }

    let mut payload = body
        .as_object()
        .cloned()
        .ok_or_else(|| ServerError::Validation("body JSON harus berupa objek".to_owned()))?;

    RlsCompiler::check_writable_fields(&payload, spec, perm.max_writable_permlevel)?;
    strip_protected_fields(spec, &mut payload);

    if spec.kind == EntityKind::Single {
        let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;
        let existing_single = read_single_doc(auth_tx.tx_mut(), spec).await?;
        authz::enforce_authorization_rules(
            state,
            principal,
            spec,
            &payload,
            Some(&existing_single),
        )
        .await?;
        FetchFromResolver::resolve_for_write(auth_tx.tx_mut(), &state.registry, spec, &mut payload)
            .await?;
        let mut saved = upsert_single_doc(
            auth_tx.tx_mut(),
            spec,
            &payload,
            &principal.user_id,
            state.auth_service.cipher(),
        )
        .await?;
        auth_tx.commit().await?;
        RlsCompiler::redact_document_fields(&mut saved, spec, perm.max_readable_permlevel);
        return Ok(Json(Value::Object(saved)));
    }

    let scopes = authz::load_user_permission_scopes(state, principal).await?;
    let table = format!("doc_{}", spec.slug);
    let cols = select_column_list(spec);
    let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let existing_row = sqlx::query(&format!(
        "SELECT {cols} FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(name)
    .fetch_optional(&mut **auth_tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id)))?;

    authz::verify_row_rls_access(
        auth_tx.tx_mut(),
        principal,
        spec,
        name,
        perm.if_owner_only,
        &scopes,
        "hanya pemilik atau pengguna dalam cakupan User Permission yang dapat mengubah dokumen ini",
    )
    .await?;

    let mut existing_doc = row_to_json(&existing_row, spec)?;
    attach_children(
        auth_tx.tx_mut(),
        &state.registry,
        spec,
        &mut existing_doc,
        name,
    )
    .await?;
    let current_status = DocStatus::try_from(existing_row.get::<i16, _>("docstatus"))
        .map_err(|e| ServerError::Internal(e.to_string()))?;

    if current_status == DocStatus::Cancelled {
        return Err(ServerError::Validation(
            "dokumen berstatus Dibatalkan bersifat permanen dan tidak dapat diubah".to_owned(),
        ));
    }

    let next_status = current_status;
    if let Some(ds_val) = payload.get("docstatus") {
        let req_i16 = value_as_i64(ds_val, "docstatus")? as i16;
        let requested =
            DocStatus::try_from(req_i16).map_err(|e| ServerError::Validation(e.to_string()))?;
        if requested != current_status {
            return Err(ServerError::Validation(format!(
                "perubahan status dokumen (docstatus) melalui PUT tidak diizinkan; \
                 gunakan POST /api/v1/docs/{slug}/{name}/submit atau /cancel"
            )));
        }
    }

    recalculate_commercial_totals(spec, &mut payload, Some(&existing_doc), current_status);
    authz::enforce_authorization_rules(state, principal, spec, &payload, Some(&existing_doc))
        .await?;

    let all_fields_by_name: BTreeMap<&str, &FieldSpec> = spec
        .fields
        .iter()
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    if current_status == DocStatus::Submitted {
        for key in payload.keys() {
            if matches!(
                key.as_str(),
                "docstatus" | "name" | "creation" | "modified" | "modified_by" | "owner" | "idx"
            ) {
                continue;
            }
            if let Some(fspec) = all_fields_by_name.get(key.as_str())
                && !fspec.allow_on_submit
            {
                return Err(ServerError::Validation(format!(
                    "kolom '{}' ({}) tidak dapat diubah setelah dokumen Disubmit",
                    fspec.label_id, key
                )));
            }
        }
    }

    if current_status == DocStatus::Draft {
        FetchFromResolver::resolve_for_write(auth_tx.tx_mut(), &state.registry, spec, &mut payload)
            .await?;
    }

    if spec.slug == "work_order" {
        let existing_company: Option<String> = existing_row.try_get("company")?;
        let existing_plan: Option<String> = existing_row.try_get("production_plan")?;
        let existing_item: Option<String> = existing_row.try_get("production_plan_item")?;
        let resolved = |key: &str, existing: Option<String>| match payload.get(key) {
            Some(Value::Null) => None,
            Some(value) => value.as_str().map(str::to_owned),
            None => existing,
        };
        let company = resolved("company", existing_company);
        let plan = resolved("production_plan", existing_plan);
        let item = resolved("production_plan_item", existing_item);
        if let Some(existing) = lock_work_order_production_plan_item(
            auth_tx.tx_mut(),
            company.as_deref().unwrap_or_default(),
            plan.as_deref(),
            item.as_deref(),
            Some(name),
        )
        .await?
        {
            return Err(ServerError::Conflict(format!(
                "Work Order '{existing}' sudah memakai Production Plan item tersebut"
            )));
        }
    }

    let physical_map: BTreeMap<&str, &FieldSpec> = physical_field_specs(spec)
        .into_iter()
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    let mut qb: QueryBuilder<'_, Postgres> = QueryBuilder::new(format!(
        "UPDATE \"{table}\" SET \"modified\" = NOW(), \"modified_by\" = "
    ));
    qb.push_bind(principal.user_id.clone());
    qb.push(", \"docstatus\" = ");
    qb.push_bind(next_status.as_i16());

    let mut tree_parent_to_move: Option<Option<String>> = None;
    if spec.kind == EntityKind::Tree {
        if let Some(v) = payload.get("is_group") {
            qb.push(", \"is_group\" = ");
            qb.push_bind(value_as_bool(v));
        }
        if let Some(ref p_col) = spec.tree_parent_field
            && let Some(v) = payload.get(p_col)
        {
            tree_parent_to_move = Some(value_as_opt_string(v));
        }
    }

    for (key, val) in &payload {
        if let Some(fspec) = physical_map.get(key.as_str()) {
            qb.push(format!(", \"{key}\" = "));
            push_typed_bind(
                &mut qb,
                fspec.fieldtype,
                key,
                val,
                state.auth_service.cipher(),
            )?;
        }
    }

    qb.push(" WHERE \"name\" = ");
    qb.push_bind(name.to_owned());
    qb.build().execute(&mut **auth_tx.tx_mut()).await?;

    if let Some(new_parent_opt) = tree_parent_to_move {
        TreeEngine::move_node(auth_tx.tx_mut(), spec, name, new_parent_opt.as_deref()).await?;
    }

    replace_children(
        auth_tx.tx_mut(),
        state,
        spec,
        name,
        &payload,
        &principal.user_id,
        true,
    )
    .await?;

    authz::verify_row_rls_access(
        auth_tx.tx_mut(),
        principal,
        spec,
        name,
        perm.if_owner_only,
        &scopes,
        "perubahan menempatkan dokumen di luar cakupan User Permission akun Anda",
    )
    .await?;

    auth_tx.commit().await?;
    authz::record_erp_audit_event(state, principal, "DOC_UPDATE", &spec.name, name).await;

    let Json(updated) = v1_get_doc_inner(state, slug, name, principal).await?;
    crate::messaging_routes::emit_document_webhooks(
        state,
        principal,
        &spec.name,
        "on_update",
        &updated,
    )
    .await;
    Ok(Json(updated))
}

pub async fn v1_delete_doc(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    v1_delete_doc_inner(&state, &slug, &name, &principal).await
}

async fn v1_delete_doc_inner(
    state: &AppState,
    slug: &str,
    name: &str,
    principal: &AuthPrincipal,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(state, slug)?;
    ensure_not_immutable_ledger(spec)?;
    let perm =
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Delete).await?;
    if matches!(spec.kind, EntityKind::Single | EntityKind::Virtual) {
        return Err(ServerError::Validation(
            "dokumen Single/Virtual tidak dapat dihapus".to_owned(),
        ));
    }
    let scopes = authz::load_user_permission_scopes(state, principal).await?;
    let table = format!("doc_{}", spec.slug);
    let cols = select_column_list(spec);
    let mut auth_tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let row = sqlx::query(&format!(
        "SELECT {cols} FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(name)
    .fetch_optional(&mut **auth_tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id)))?;

    authz::verify_row_rls_access(
        auth_tx.tx_mut(),
        principal,
        spec,
        name,
        perm.if_owner_only,
        &scopes,
        "hanya pemilik atau pengguna dalam cakupan User Permission yang dapat menghapus dokumen ini",
    )
    .await?;

    let existing_doc = row_to_json(&row, spec)?;
    authz::enforce_authorization_rules(state, principal, spec, &Map::new(), Some(&existing_doc))
        .await?;

    let ds: i16 = row.try_get("docstatus")?;
    if ds != 0 {
        return Err(ServerError::Validation(
            "hanya dokumen berstatus Draf (0) yang boleh dihapus".to_owned(),
        ));
    }

    if spec.kind == EntityKind::Tree
        && let Some(ref pfield) = spec.tree_parent_field
    {
        let child_count: i64 = sqlx::query_scalar(&format!(
            "SELECT COUNT(*) FROM \"{table}\" WHERE \"{pfield}\" = $1"
        ))
        .bind(name)
        .fetch_one(&mut **auth_tx.tx_mut())
        .await?;
        if child_count > 0 {
            return Err(ServerError::Validation(format!(
                "{} '{name}' tidak dapat dihapus karena masih memiliki {child_count} turunan aktif",
                spec.label_id
            )));
        }
    }

    for f in &spec.fields {
        if f.fieldtype.is_child_table()
            && let Some(ref cname) = f.options.child_doctype
            && let Some(cspec) = state.registry.get_by_name(cname)
        {
            sqlx::query(&format!(
                "DELETE FROM \"doc_{}\" WHERE \"parenttype\" = $1 AND \"parent\" = $2 AND \"parentfield\" = $3",
                cspec.slug
            ))
            .bind(&spec.name)
            .bind(name)
            .bind(&f.fieldname)
            .execute(&mut **auth_tx.tx_mut())
            .await?;
        }
    }

    sqlx::query(&format!("DELETE FROM \"{table}\" WHERE \"name\" = $1"))
        .bind(name)
        .execute(&mut **auth_tx.tx_mut())
        .await?;

    auth_tx.commit().await?;
    authz::record_erp_audit_event(state, principal, "DOC_DELETE", &spec.name, name).await;
    let deleted_doc = Value::Object(existing_doc);
    crate::messaging_routes::emit_document_webhooks(
        state,
        principal,
        &spec.name,
        "on_trash",
        &deleted_doc,
    )
    .await;
    Ok(Json(json!({ "deleted": name })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn crud_integrity_locks_ledger_readonly_tree_and_recalculates_totals() {
        for slug in [
            "gl_entry",
            "stock_ledger_entry",
            "payment_ledger_entry",
            "bin",
            "repost_item_valuation_log",
        ] {
            assert!(is_immutable_ledger_slug(slug), "{slug} must be immutable");
        }
        assert!(!is_immutable_ledger_slug("sales_invoice"));

        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let registry = countimo_metadata::MetadataRegistry::load_from_dir(&specs_dir).unwrap();
        let account_spec = registry.get_by_name("Account").unwrap();
        let mut tree_payload = json!({
            "account_name": "Kas",
            "lft": 999,
            "rgt": 1000
        })
        .as_object()
        .unwrap()
        .clone();
        strip_protected_fields(account_spec, &mut tree_payload);
        assert!(!tree_payload.contains_key("lft"));
        assert!(!tree_payload.contains_key("rgt"));

        let si_spec = registry.get_by_name("Sales Invoice").unwrap();
        let mut si_payload = json!({
            "company": "PT Uji",
            "amended_from": "SI-OLD-001",
            "grand_total": "1",
            "outstanding_amount": "0",
            "conversion_rate": "1",
            "items": [
                { "item_code": "A", "qty": "2", "rate": "500000", "amount": "1" }
            ],
            "taxes": [
                { "charge_type": "On Net Total", "tax_amount": "110000" }
            ]
        })
        .as_object()
        .unwrap()
        .clone();
        strip_protected_fields(si_spec, &mut si_payload);
        assert_eq!(si_payload.get("amended_from"), Some(&json!("SI-OLD-001")));
        assert!(!si_payload.contains_key("grand_total"));
        assert!(!si_payload.contains_key("outstanding_amount"));
        recalculate_commercial_totals(si_spec, &mut si_payload, None, DocStatus::Draft);
        assert_eq!(si_payload["net_total"], json!("1000000"));
        assert_eq!(si_payload["total_taxes_and_charges"], json!("110000"));
        assert_eq!(si_payload["grand_total"], json!("1110000"));
        assert_eq!(si_payload["outstanding_amount"], json!("1110000"));

        // Verify discount_amount + Deduct tax (e.g. PPh 23) match MetadataFormView.
        let mut disc_payload = json!({
            "company": "PT Uji",
            "discount_amount": "100000",
            "items": [{ "item_code": "A", "qty": "2", "rate": "500000" }],
            "taxes": [
                { "charge_type": "On Net Total", "add_deduct_tax": "Add", "tax_amount": "99000" },
                { "charge_type": "On Net Total", "add_deduct_tax": "Deduct", "tax_amount": "18000" }
            ]
        })
        .as_object()
        .unwrap()
        .clone();
        recalculate_commercial_totals(si_spec, &mut disc_payload, None, DocStatus::Draft);
        assert_eq!(disc_payload["total"], json!("1000000"));
        assert_eq!(disc_payload["net_total"], json!("900000"));
        assert_eq!(disc_payload["total_taxes_and_charges"], json!("81000"));
        assert_eq!(disc_payload["grand_total"], json!("981000"));
        assert_eq!(disc_payload["outstanding_amount"], json!("981000"));

        // Verify additional_discount_percentage works when discount_amount is absent.
        let mut pct_payload = json!({
            "company": "PT Uji",
            "additional_discount_percentage": "10",
            "items": [{ "item_code": "A", "qty": "1", "rate": "500000" }],
            "taxes": []
        })
        .as_object()
        .unwrap()
        .clone();
        recalculate_commercial_totals(si_spec, &mut pct_payload, None, DocStatus::Draft);
        assert_eq!(pct_payload["total"], json!("500000"));
        assert_eq!(pct_payload["net_total"], json!("450000"));
        assert_eq!(pct_payload["grand_total"], json!("450000"));
    }
}
