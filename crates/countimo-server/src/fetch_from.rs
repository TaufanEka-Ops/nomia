use std::collections::HashMap;

use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use countimo_metadata::{DoctypeSpec, EntityKind, FieldSpec, FieldType, MetadataRegistry};
use countimo_rbac::AuthorizedTx;
use countimo_types::DoctypeSlug;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::{Postgres, Row, Transaction};

use crate::AppState;
use crate::auth_routes::ApiV1Principal;
use crate::error::ServerError;

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/meta/resolve-fetch", post(http_resolve_fetch))
}

#[derive(Debug, Deserialize)]
pub struct ResolveFetchRequest {
    pub doctype: String,
    pub doc: Map<String, Value>,
}

trait FetchTargetLookup {
    async fn fetch_column(
        &mut self,
        target_spec: &DoctypeSpec,
        link_name: &str,
        target_field: &str,
    ) -> Result<Option<Value>, ServerError>;
}

impl FetchTargetLookup for Transaction<'_, Postgres> {
    async fn fetch_column(
        &mut self,
        target_spec: &DoctypeSpec,
        link_name: &str,
        target_field: &str,
    ) -> Result<Option<Value>, ServerError> {
        fetch_target_column(self, target_spec, link_name, target_field).await
    }
}

/// Per-transaction memoizing wrapper so repeated `fetch_from` lookups on the same
/// `(target_doctype, link_name)` across multi-line invoices hit PostgreSQL at most once.
struct CachedTxLookup<'a, 'b> {
    tx: &'a mut Transaction<'b, Postgres>,
    cache: HashMap<(String, String, String), Option<Value>>,
}

impl FetchTargetLookup for CachedTxLookup<'_, '_> {
    async fn fetch_column(
        &mut self,
        target_spec: &DoctypeSpec,
        link_name: &str,
        target_field: &str,
    ) -> Result<Option<Value>, ServerError> {
        let key = (
            target_spec.slug.clone(),
            link_name.to_owned(),
            target_field.to_owned(),
        );
        if let Some(cached) = self.cache.get(&key) {
            return Ok(cached.clone());
        }
        let val = fetch_target_column(self.tx, target_spec, link_name, target_field).await?;
        self.cache.insert(key, val.clone());
        Ok(val)
    }
}

/// Server-authoritative `fetch_from` evaluator (respecting target PG RLS via caller transaction).
///
/// Precedence rules:
/// - `read_only = true` OR `if_empty = false` -> ALWAYS overwrite with resolved target value.
/// - `!read_only` AND `if_empty = true` -> preserve non-empty user override; populate only if empty.
/// - Handles intra-document rules without dots (`source_field == ""`).
pub struct FetchFromResolver;

impl FetchFromResolver {
    pub async fn resolve_for_write(
        tx: &mut Transaction<'_, Postgres>,
        registry: &MetadataRegistry,
        spec: &DoctypeSpec,
        payload: &mut Map<String, Value>,
    ) -> Result<Vec<String>, ServerError> {
        let mut cached = CachedTxLookup {
            tx,
            cache: HashMap::new(),
        };
        Self::resolve_for_write_with(&mut cached, registry, spec, payload).await
    }

    async fn resolve_for_write_with<L: FetchTargetLookup>(
        lookup: &mut L,
        registry: &MetadataRegistry,
        spec: &DoctypeSpec,
        payload: &mut Map<String, Value>,
    ) -> Result<Vec<String>, ServerError> {
        let mut updated = Self::resolve_doc_fields(lookup, registry, spec, payload, None).await?;

        // Recursively resolve fetch_from rules inside child table rows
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
            let parent_snapshot = payload.clone();
            if let Some(Value::Array(rows)) = payload.get_mut(&f.fieldname) {
                for (idx, row_val) in rows.iter_mut().enumerate() {
                    if let Some(row_map) = row_val.as_object_mut() {
                        let child_updated = Self::resolve_doc_fields(
                            lookup,
                            registry,
                            child_spec,
                            row_map,
                            Some(&parent_snapshot),
                        )
                        .await?;
                        for cu in child_updated {
                            updated.push(format!("{}[{idx}].{cu}", f.fieldname));
                        }
                    }
                }
            }
        }

        Ok(updated)
    }

    async fn resolve_doc_fields<L: FetchTargetLookup>(
        lookup: &mut L,
        registry: &MetadataRegistry,
        spec: &DoctypeSpec,
        doc: &mut Map<String, Value>,
        parent_doc: Option<&Map<String, Value>>,
    ) -> Result<Vec<String>, ServerError> {
        let field_by_name: HashMap<&str, &FieldSpec> = spec
            .fields
            .iter()
            .map(|f| (f.fieldname.as_str(), f))
            .collect();

        let mut updated_fields = Vec::new();

        for f in &spec.fields {
            let Some(ref rule) = f.fetch_from else {
                continue;
            };
            if f.is_virtual || f.fieldtype.is_layout_only() || f.fieldtype.is_child_table() {
                continue;
            }

            let must_overwrite = f.read_only || !rule.if_empty;
            let currently_empty = is_value_empty(doc.get(&f.fieldname));
            if !must_overwrite && !currently_empty {
                continue;
            }

            let resolved_val = if rule.source_field.is_empty() {
                // Intra-document rule without dots (e.g. `payment_amount`, `target_unit`)
                doc.get(&rule.target_field)
                    .cloned()
                    .or_else(|| parent_doc.and_then(|p| p.get(&rule.target_field).cloned()))
            } else {
                let link_value = doc
                    .get(&rule.source_field)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty());

                let target_spec = field_by_name
                    .get(rule.source_field.as_str())
                    .and_then(|src_field| match src_field.fieldtype {
                        FieldType::Link => src_field.options.link_target.as_deref(),
                        FieldType::DynamicLink => src_field
                            .options
                            .dynamic_link_pointer
                            .as_deref()
                            .and_then(|ptr| doc.get(ptr))
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .filter(|s| !s.is_empty()),
                        _ => None,
                    })
                    .and_then(|dt_name| registry.get_by_name(dt_name));

                match (link_value, target_spec) {
                    (Some(lv), Some(ts)) => lookup.fetch_column(ts, lv, &rule.target_field).await?,
                    _ => None,
                }
            };

            if let Some(val) = resolved_val {
                doc.insert(f.fieldname.clone(), val);
                updated_fields.push(f.fieldname.clone());
            } else if must_overwrite {
                let source_supplied =
                    !rule.source_field.is_empty() && doc.contains_key(&rule.source_field);
                let field_non_null = !matches!(doc.get(&f.fieldname), None | Some(Value::Null));
                if (field_non_null || source_supplied)
                    && doc.get(&f.fieldname) != Some(&Value::Null)
                {
                    doc.insert(f.fieldname.clone(), Value::Null);
                    updated_fields.push(f.fieldname.clone());
                }
            }
        }

        Ok(updated_fields)
    }
}

fn is_value_empty(val: Option<&Value>) -> bool {
    match val {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        _ => false,
    }
}

async fn fetch_target_column(
    tx: &mut Transaction<'_, Postgres>,
    target_spec: &DoctypeSpec,
    link_name: &str,
    target_field: &str,
) -> Result<Option<Value>, ServerError> {
    if target_spec.kind == EntityKind::Virtual {
        return Ok(None);
    }

    if target_spec.kind == EntityKind::Single {
        let row = sqlx::query(
            r#"SELECT "value" FROM "sys_singles" WHERE "doctype" = $1 AND "field" = $2"#,
        )
        .bind(&target_spec.name)
        .bind(target_field)
        .fetch_optional(&mut **tx)
        .await?;
        return Ok(row.and_then(|r| r.get::<Option<String>, _>("value").map(Value::String)));
    }

    // Validate target_field is a real physical or standard system column on target_spec (prevents SQL injection)
    let target_fspec = target_spec.fields.iter().find(|f| {
        f.fieldname == target_field && !f.is_virtual && f.fieldtype.sql_column_type().is_some()
    });
    let is_sys_col = matches!(
        target_field,
        "name" | "owner" | "modified_by" | "creation" | "modified" | "docstatus"
    );
    if target_fspec.is_none() && !is_sys_col {
        return Ok(None);
    }

    let table = format!("doc_{}", target_spec.slug);
    let sql = format!("SELECT \"{target_field}\" FROM \"{table}\" WHERE \"name\" = $1");
    let Some(row) = sqlx::query(&sql)
        .bind(link_name)
        .fetch_optional(&mut **tx)
        .await?
    else {
        return Ok(None);
    };

    if is_sys_col {
        return Ok(match target_field {
            "creation" | "modified" => {
                Some(json!(row.try_get::<DateTime<Utc>, _>(0)?.to_rfc3339()))
            }
            "docstatus" => Some(json!(row.try_get::<i16, _>(0)?)),
            _ => row.try_get::<Option<String>, _>(0)?.map(Value::String),
        });
    }

    let fspec = target_fspec.expect("validated above");
    let val = match fspec.fieldtype {
        FieldType::Currency | FieldType::Float | FieldType::Percent => {
            match row.try_get::<Option<Decimal>, _>(0)? {
                Some(d) => Value::String(d.normalize().to_string()),
                None => Value::Null,
            }
        }
        FieldType::Check => Value::Bool(row.try_get::<bool, _>(0)?),
        FieldType::Int | FieldType::Duration => json!(row.try_get::<i64, _>(0)?),
        FieldType::Date => json!(
            row.try_get::<Option<NaiveDate>, _>(0)?
                .map(|d| d.to_string())
        ),
        FieldType::Datetime => json!(
            row.try_get::<Option<DateTime<Utc>>, _>(0)?
                .map(|d| d.to_rfc3339())
        ),
        FieldType::Time => json!(
            row.try_get::<Option<NaiveTime>, _>(0)?
                .map(|t| t.to_string())
        ),
        FieldType::Json | FieldType::Geolocation => {
            row.try_get::<Option<Value>, _>(0)?.unwrap_or(Value::Null)
        }
        FieldType::Password => Value::Null,
        _ => row
            .try_get::<Option<String>, _>(0)?
            .map(Value::String)
            .unwrap_or(Value::Null),
    };
    Ok(Some(val))
}

async fn http_resolve_fetch(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(req): Json<ResolveFetchRequest>,
) -> Result<Json<Value>, ServerError> {
    let spec = if let Ok(slug) = DoctypeSlug::parse(&req.doctype) {
        state
            .registry
            .get(slug.as_str())
            .or_else(|| state.registry.get_by_name(&req.doctype))
    } else {
        state.registry.get_by_name(&req.doctype)
    }
    .ok_or_else(|| ServerError::NotFound(format!("DocType '{}' tidak ditemukan", req.doctype)))?;

    // Guard source DocType Read permission (prevents cross-module metadata/data probing)
    let _perm = crate::authz::authorize_doctype_action(
        &state,
        &principal,
        spec,
        countimo_types::PermissionAction::Read,
    )
    .await?;

    let mut doc = req.doc;
    let mut auth_tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let resolved_fields =
        FetchFromResolver::resolve_for_write(auth_tx.tx_mut(), &state.registry, spec, &mut doc)
            .await?;
    auth_tx.commit().await?;

    Ok(Json(json!({
        "doctype": spec.slug,
        "resolved_fields": resolved_fields,
        "doc": doc,
    })))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::Path;

    use super::*;

    struct FakeFetchLookup {
        rows: HashMap<(String, String, String), Value>,
    }

    impl FakeFetchLookup {
        fn new() -> Self {
            Self {
                rows: HashMap::new(),
            }
        }
    }

    impl FetchTargetLookup for FakeFetchLookup {
        async fn fetch_column(
            &mut self,
            target_spec: &DoctypeSpec,
            link_name: &str,
            target_field: &str,
        ) -> Result<Option<Value>, ServerError> {
            Ok(self
                .rows
                .get(&(
                    target_spec.slug.clone(),
                    link_name.to_owned(),
                    target_field.to_owned(),
                ))
                .cloned())
        }
    }

    fn load_registry() -> MetadataRegistry {
        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        MetadataRegistry::load_from_dir(&specs_dir).expect("load specs/")
    }

    #[tokio::test]
    async fn must_overwrite_clears_spoofed_value_when_target_link_missing_or_rls_denied() {
        let registry = load_registry();
        let si_spec = registry.get("sales_invoice").expect("sales_invoice spec");
        let mut lookup = FakeFetchLookup::new();

        // Case 1: target customer is missing or hidden by PG RLS -> lookup returns None.
        // `customer_name` on Sales Invoice has `read_only = true` & `if_empty = false` (`must_overwrite`),
        // so client-supplied "SPOOFED" must NOT pass through.
        let mut doc_missing_link: Map<String, Value> = serde_json::from_value(json!({
            "customer": "CUST-RLS-DENIED",
            "customer_name": "SPOOFED"
        }))
        .unwrap();
        let updated = FetchFromResolver::resolve_for_write_with(
            &mut lookup,
            &registry,
            si_spec,
            &mut doc_missing_link,
        )
        .await
        .unwrap();
        assert!(updated.contains(&"customer_name".to_owned()));
        assert_eq!(doc_missing_link.get("customer_name"), Some(&Value::Null));

        // Case 2: source link omitted or blank while client tries to spoof `customer_name`.
        let mut doc_blank_source: Map<String, Value> = serde_json::from_value(json!({
            "customer": "",
            "customer_name": "SPOOFED"
        }))
        .unwrap();
        FetchFromResolver::resolve_for_write_with(
            &mut lookup,
            &registry,
            si_spec,
            &mut doc_blank_source,
        )
        .await
        .unwrap();
        assert_eq!(doc_blank_source.get("customer_name"), Some(&Value::Null));

        // Case 3: partial update on unrelated field must NOT inject null `customer_name`.
        let mut partial_doc: Map<String, Value> = serde_json::from_value(json!({
            "remarks": "Catatan baru"
        }))
        .unwrap();
        FetchFromResolver::resolve_for_write_with(
            &mut lookup,
            &registry,
            si_spec,
            &mut partial_doc,
        )
        .await
        .unwrap();
        assert!(!partial_doc.contains_key("customer_name"));

        // Case 4: valid target resolves authoritatively over "SPOOFED".
        lookup.rows.insert(
            (
                "customer".to_owned(),
                "CUST-2026-00001".to_owned(),
                "customer_name".to_owned(),
            ),
            json!("PT Sumber Rejeki"),
        );
        let mut valid_doc: Map<String, Value> = serde_json::from_value(json!({
            "customer": "CUST-2026-00001",
            "customer_name": "SPOOFED"
        }))
        .unwrap();
        FetchFromResolver::resolve_for_write_with(&mut lookup, &registry, si_spec, &mut valid_doc)
            .await
            .unwrap();
        assert_eq!(
            valid_doc.get("customer_name"),
            Some(&json!("PT Sumber Rejeki"))
        );
    }
}
