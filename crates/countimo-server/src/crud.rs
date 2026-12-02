use std::collections::{BTreeMap, HashSet};
use std::str::FromStr;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use countimo_metadata::{DoctypeSpec, EntityKind, FieldSpec, FieldType};
use countimo_types::{DocStatus, DoctypeSlug};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::postgres::PgRow;
use sqlx::{Postgres, QueryBuilder, Row, Transaction};

use crate::AppState;
use crate::autoname::generate_doc_name;
use crate::error::ServerError;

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

fn select_column_list(spec: &DoctypeSpec) -> String {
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

fn row_to_json(row: &PgRow, spec: &DoctypeSpec) -> Result<Map<String, Value>, ServerError> {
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
                let dec: Decimal = row.try_get(col)?;
                Value::String(dec.normalize().to_string())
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
            let bytes = val
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|s| s.as_bytes().to_vec());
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
        FieldType::Datetime if raw.eq_ignore_ascii_case("Now") => {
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
    state: &AppState,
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
        let Some(child_spec) = state.registry.get_by_name(child_name) else {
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
            .fetch_all(&state.pool)
            .await?;

        let mut items = Vec::with_capacity(rows.len());
        for row in &rows {
            items.push(Value::Object(row_to_json(row, child_spec)?));
        }
        doc.insert(f.fieldname.clone(), Value::Array(items));
    }
    Ok(())
}

async fn insert_physical_row(
    tx: &mut Transaction<'_, Postgres>,
    spec: &DoctypeSpec,
    name: &str,
    payload: &Map<String, Value>,
    parent_ctx: Option<(&str, &str, &str, i32)>,
) -> Result<(), ServerError> {
    let table = format!("doc_{}", spec.slug);
    let field_map: BTreeMap<&str, &FieldSpec> = physical_field_specs(spec)
        .into_iter()
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    let mut qb: QueryBuilder<'_, Postgres> =
        QueryBuilder::new(format!("INSERT INTO \"{table}\" (\"name\""));
    let mut vals: Vec<(String, BindValue)> = Vec::new();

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
        push_typed_bind(&mut qb, fspec.fieldtype, &fspec.fieldname, v)?;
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

async fn replace_children(
    tx: &mut Transaction<'_, Postgres>,
    state: &AppState,
    parent_spec: &DoctypeSpec,
    parent_name: &str,
    payload: &Map<String, Value>,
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
                Some((parent_name, &parent_spec.name, &f.fieldname, (i + 1) as i32)),
            )
            .await?;
        }
    }
    Ok(())
}

async fn read_single_doc(
    state: &AppState,
    spec: &DoctypeSpec,
) -> Result<Map<String, Value>, ServerError> {
    let rows = sqlx::query(
        r#"SELECT "field", "value", "modified", "modified_by" FROM "sys_singles" WHERE "doctype" = $1"#,
    )
    .bind(&spec.name)
    .fetch_all(&state.pool)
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
    state: &AppState,
    spec: &DoctypeSpec,
    payload: &Map<String, Value>,
) -> Result<Map<String, Value>, ServerError> {
    let allowed: BTreeMap<&str, &FieldSpec> = spec
        .fields
        .iter()
        .filter(|f| !f.fieldtype.is_layout_only() && !f.fieldtype.is_child_table() && !f.is_virtual)
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    let mut tx = state.pool.begin().await?;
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
            _ => value_as_opt_string(val),
        };
        sqlx::query(
            r#"
            INSERT INTO "sys_singles" ("doctype", "field", "value", "modified", "modified_by")
            VALUES ($1, $2, $3, NOW(), 'spike-dev')
            ON CONFLICT ("doctype", "field") DO UPDATE
                SET "value" = EXCLUDED."value",
                    "modified" = NOW(),
                    "modified_by" = 'spike-dev'
            "#,
        )
        .bind(&spec.name)
        .bind(key)
        .bind(as_text)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    read_single_doc(state, spec).await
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
        "mode": "phase_0_spike",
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

pub async fn list_docs(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(&state, &slug)?;
    if spec.kind == EntityKind::Single {
        let doc = read_single_doc(&state, spec).await?;
        return Ok(Json(json!({ "items": [doc], "total": 1 })));
    }
    if spec.kind == EntityKind::Virtual {
        return Ok(Json(json!({ "items": [], "total": 0 })));
    }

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
        QueryBuilder::new(format!("SELECT {cols} FROM \"{table}\""));
    let mut count_qb: QueryBuilder<'_, Postgres> =
        QueryBuilder::new(format!("SELECT COUNT(*) FROM \"{table}\""));

    if let Some(ref pattern) = q {
        let title_col = spec
            .title_field
            .as_deref()
            .filter(|t| physical_field_specs(spec).iter().any(|f| f.fieldname == *t));
        if let Some(tc) = title_col {
            qb.push(" WHERE (\"name\" ILIKE ");
            qb.push_bind(pattern.clone());
            qb.push(format!(" OR CAST(\"{tc}\" AS TEXT) ILIKE "));
            qb.push_bind(pattern.clone());
            qb.push(")");

            count_qb.push(" WHERE (\"name\" ILIKE ");
            count_qb.push_bind(pattern.clone());
            count_qb.push(format!(" OR CAST(\"{tc}\" AS TEXT) ILIKE "));
            count_qb.push_bind(pattern.clone());
            count_qb.push(")");
        } else {
            qb.push(" WHERE \"name\" ILIKE ");
            qb.push_bind(pattern.clone());
            count_qb.push(" WHERE \"name\" ILIKE ");
            count_qb.push_bind(pattern.clone());
        }
    }

    qb.push(" ORDER BY \"modified\" DESC, \"name\" ASC LIMIT ");
    qb.push_bind(limit);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let rows = qb.build().fetch_all(&state.pool).await?;
    let total: i64 = count_qb.build().fetch_one(&state.pool).await?.get(0);

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(Value::Object(row_to_json(row, spec)?));
    }
    Ok(Json(json!({ "items": items, "total": total })))
}

pub async fn get_doc(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(&state, &slug)?;
    if spec.kind == EntityKind::Single {
        let doc = read_single_doc(&state, spec).await?;
        return Ok(Json(Value::Object(doc)));
    }
    let table = format!("doc_{}", spec.slug);
    let cols = select_column_list(spec);
    let sql = format!("SELECT {cols} FROM \"{table}\" WHERE \"name\" = $1");
    let row = sqlx::query(&sql)
        .bind(&name)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| {
            ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id))
        })?;

    let mut doc = row_to_json(&row, spec)?;
    attach_children(&state, spec, &mut doc, &name).await?;
    Ok(Json(Value::Object(doc)))
}

pub async fn create_doc(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<Value>), ServerError> {
    let spec = resolve_spec(&state, &slug)?;
    let payload = body
        .as_object()
        .ok_or_else(|| ServerError::Validation("body JSON harus berupa objek".to_owned()))?;

    if spec.kind == EntityKind::Single {
        let saved = upsert_single_doc(&state, spec, payload).await?;
        return Ok((StatusCode::CREATED, Json(Value::Object(saved))));
    }

    validate_required_fields(spec, payload)?;

    let mut tx = state.pool.begin().await?;
    let name = generate_doc_name(&mut tx, spec, payload).await?;
    let parent_ctx = if spec.kind == EntityKind::ChildTable {
        let p = payload
            .get("parent")
            .and_then(Value::as_str)
            .unwrap_or("STANDALONE");
        let pt = payload
            .get("parenttype")
            .and_then(Value::as_str)
            .unwrap_or("Standalone");
        let pf = payload
            .get("parentfield")
            .and_then(Value::as_str)
            .unwrap_or("items");
        Some((p, pt, pf, 1))
    } else {
        None
    };

    insert_physical_row(&mut tx, spec, &name, payload, parent_ctx).await?;
    replace_children(&mut tx, &state, spec, &name, payload, false).await?;
    tx.commit().await?;

    let Json(created) = get_doc(State(state), Path((slug, name))).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn update_doc(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(&state, &slug)?;
    let payload = body
        .as_object()
        .ok_or_else(|| ServerError::Validation("body JSON harus berupa objek".to_owned()))?;

    if spec.kind == EntityKind::Single {
        let saved = upsert_single_doc(&state, spec, payload).await?;
        return Ok(Json(Value::Object(saved)));
    }

    let table = format!("doc_{}", spec.slug);
    let mut tx = state.pool.begin().await?;
    let existing = sqlx::query(&format!(
        "SELECT \"docstatus\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(&name)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id)))?;

    let current_status = DocStatus::try_from(existing.get::<i16, _>("docstatus"))
        .map_err(|e| ServerError::Internal(e.to_string()))?;

    if current_status == DocStatus::Cancelled {
        return Err(ServerError::Validation(
            "dokumen berstatus Dibatalkan bersifat permanen dan tidak dapat diubah".to_owned(),
        ));
    }

    let mut next_status = current_status;
    if let Some(ds_val) = payload.get("docstatus") {
        let req_i16 = value_as_i64(ds_val, "docstatus")? as i16;
        let requested =
            DocStatus::try_from(req_i16).map_err(|e| ServerError::Validation(e.to_string()))?;
        if requested != current_status {
            next_status = current_status
                .transition(requested)
                .map_err(|e| ServerError::Validation(e.to_string()))?;
        }
    }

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

    let physical_map: BTreeMap<&str, &FieldSpec> = physical_field_specs(spec)
        .into_iter()
        .map(|f| (f.fieldname.as_str(), f))
        .collect();

    let mut qb: QueryBuilder<'_, Postgres> = QueryBuilder::new(format!(
        "UPDATE \"{table}\" SET \"modified\" = NOW(), \"docstatus\" = "
    ));
    qb.push_bind(next_status.as_i16());

    if spec.kind == EntityKind::Tree {
        if let Some(v) = payload.get("lft") {
            qb.push(", \"lft\" = ");
            qb.push_bind(value_as_i64(v, "lft")? as i32);
        }
        if let Some(v) = payload.get("rgt") {
            qb.push(", \"rgt\" = ");
            qb.push_bind(value_as_i64(v, "rgt")? as i32);
        }
        if let Some(v) = payload.get("is_group") {
            qb.push(", \"is_group\" = ");
            qb.push_bind(value_as_bool(v));
        }
        if let Some(ref p_col) = spec.tree_parent_field
            && let Some(v) = payload.get(p_col)
        {
            qb.push(format!(", \"{p_col}\" = "));
            qb.push_bind(value_as_opt_string(v));
        }
    }

    for (key, val) in payload {
        if let Some(fspec) = physical_map.get(key.as_str()) {
            qb.push(format!(", \"{key}\" = "));
            push_typed_bind(&mut qb, fspec.fieldtype, key, val)?;
        }
    }

    qb.push(" WHERE \"name\" = ");
    qb.push_bind(name.clone());
    qb.build().execute(&mut *tx).await?;

    replace_children(&mut tx, &state, spec, &name, payload, true).await?;
    tx.commit().await?;

    get_doc(State(state), Path((slug, name))).await
}

pub async fn delete_doc(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
) -> Result<Json<Value>, ServerError> {
    let spec = resolve_spec(&state, &slug)?;
    if matches!(spec.kind, EntityKind::Single | EntityKind::Virtual) {
        return Err(ServerError::Validation(
            "dokumen Single/Virtual tidak dapat dihapus".to_owned(),
        ));
    }
    let table = format!("doc_{}", spec.slug);
    let mut tx = state.pool.begin().await?;
    let row = sqlx::query(&format!(
        "SELECT \"docstatus\" FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(&name)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id)))?;

    let ds: i16 = row.get("docstatus");
    if ds != 0 {
        return Err(ServerError::Validation(
            "hanya dokumen berstatus Draf (0) yang boleh dihapus".to_owned(),
        ));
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
            .bind(&name)
            .bind(&f.fieldname)
            .execute(&mut *tx)
            .await?;
        }
    }

    sqlx::query(&format!("DELETE FROM \"{table}\" WHERE \"name\" = $1"))
        .bind(&name)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(Json(json!({ "deleted": name })))
}
