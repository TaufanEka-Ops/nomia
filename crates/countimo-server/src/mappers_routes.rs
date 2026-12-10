//! Order-to-Cash / Procure-to-Pay draft mappers (Sales Order -> DN/SI, PO -> PR).

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::post;
use chrono::Utc;
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::ensure_policy;

#[derive(Debug, Clone, Deserialize)]
pub struct MapperRequest {
    pub company: String,
    pub source_name: String,
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new().route("/api/v1/mappers/{action}", post(run_mapper))
}

async fn run_mapper(
    State(state): State<AppState>,
    Path(action): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<MapperRequest>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(
        map_document(&state, &principal, &action, &body).await?,
    ))
}

/// Creates a draft target document by copying source header + items.
pub async fn map_document(
    state: &AppState,
    principal: &AuthPrincipal,
    action: &str,
    body: &MapperRequest,
) -> Result<Value, ServerError> {
    if !principal.tier.is_admin_server()
        && !principal
            .allowed_companies
            .iter()
            .any(|company| company == &body.company)
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{}'",
            body.company
        )));
    }
    let (target_slug, source_table, source_child, target_table, target_child, party_col, suffix) =
        match action {
            "make_delivery_note_from_sales_order" => (
                "delivery_note",
                "doc_sales_order",
                "doc_sales_order_item",
                "doc_delivery_note",
                "doc_delivery_note_item",
                "customer",
                "DN",
            ),
            "make_sales_invoice_from_sales_order" => (
                "sales_invoice",
                "doc_sales_order",
                "doc_sales_order_item",
                "doc_sales_invoice",
                "doc_sales_invoice_item",
                "customer",
                "SI",
            ),
            "make_purchase_receipt_from_purchase_order" => (
                "purchase_receipt",
                "doc_purchase_order",
                "doc_purchase_order_item",
                "doc_purchase_receipt",
                "doc_purchase_receipt_item",
                "supplier",
                "PR",
            ),
            other => {
                return Err(ServerError::Validation(format!(
                    "mapper '{other}' tidak dikenal"
                )));
            }
        };
    ensure_policy(state, principal, target_slug, PermissionAction::Write).await?;
    let new_name = format!(
        "{}-{suffix}-{}",
        body.source_name,
        Utc::now().timestamp_millis()
    );

    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let header_sql = if target_slug == "delivery_note" {
        format!(
            "SELECT company, {party_col} AS party, set_warehouse, delivery_date \
             FROM \"{source_table}\" WHERE name = $1 AND company = $2"
        )
    } else {
        format!(
            "SELECT company, {party_col} AS party, set_warehouse \
             FROM \"{source_table}\" WHERE name = $1 AND company = $2"
        )
    };
    let header = sqlx::query(&header_sql)
        .bind(&body.source_name)
        .bind(&body.company)
        .fetch_optional(&mut **tx.tx_mut())
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("sumber '{}'", body.source_name)))?;
    let party: Option<String> = sqlx::Row::try_get(&header, "party")?;
    let set_warehouse: Option<String> = sqlx::Row::try_get(&header, "set_warehouse")?;
    let posting_date: chrono::NaiveDate = if target_slug == "delivery_note" {
        sqlx::Row::try_get::<Option<chrono::NaiveDate>, _>(&header, "delivery_date")?
            .unwrap_or_else(|| Utc::now().date_naive())
    } else {
        Utc::now().date_naive()
    };
    sqlx::query(&format!(
        "INSERT INTO \"{target_table}\" \
            (name, company, {party_col}, posting_date, set_warehouse, docstatus, status, title) \
         VALUES ($1, $2, $3, $4, $5, 0, 'Draft', $1)"
    ))
    .bind(&new_name)
    .bind(&body.company)
    .bind(&party)
    .bind(posting_date)
    .bind(&set_warehouse)
    .execute(&mut **tx.tx_mut())
    .await?;

    let rows = sqlx::query(&format!(
        "SELECT item_code, qty, rate, warehouse, stock_uom, uom, stock_qty, idx \
         FROM \"{source_child}\" WHERE parent = $1 ORDER BY idx, name"
    ))
    .bind(&body.source_name)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    for (index, row) in rows.iter().enumerate() {
        let item_name = format!("{new_name}-ITM-{}", index + 1);
        let warehouse: Option<String> = sqlx::Row::try_get(row, "warehouse")?;
        sqlx::query(&format!(
            "INSERT INTO \"{target_child}\" \
                (name, parent, parenttype, parentfield, idx, item_code, qty, rate, warehouse, \
                 stock_uom, uom, stock_qty) \
             VALUES ($1, $2, $3, 'items', $4, $5, $6, $7, $8, $9, $10, $11)"
        ))
        .bind(&item_name)
        .bind(&new_name)
        .bind(doc_type_name(target_slug))
        .bind(index as i32 + 1)
        .bind(sqlx::Row::try_get::<Option<String>, _>(row, "item_code")?)
        .bind(sqlx::Row::try_get::<rust_decimal::Decimal, _>(row, "qty")?)
        .bind(sqlx::Row::try_get::<rust_decimal::Decimal, _>(row, "rate")?)
        .bind(warehouse.or_else(|| set_warehouse.clone()))
        .bind(sqlx::Row::try_get::<Option<String>, _>(row, "stock_uom")?)
        .bind(sqlx::Row::try_get::<Option<String>, _>(row, "uom")?)
        .bind(sqlx::Row::try_get::<rust_decimal::Decimal, _>(
            row,
            "stock_qty",
        )?)
        .execute(&mut **tx.tx_mut())
        .await?;
    }
    tx.commit().await?;
    Ok(json!({
        "action": action,
        "source": body.source_name,
        "target_doctype": target_slug,
        "target_name": new_name,
        "items": rows.len(),
    }))
}

fn doc_type_name(slug: &str) -> &'static str {
    match slug {
        "delivery_note" => "Delivery Note",
        "sales_invoice" => "Sales Invoice",
        "purchase_receipt" => "Purchase Receipt",
        _ => "Document",
    }
}
