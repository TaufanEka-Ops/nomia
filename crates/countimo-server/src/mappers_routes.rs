//! Order-to-Cash / Procure-to-Pay draft mappers.
//!
//! Every transition is described declaratively in [`MAPPER_SPECS`]; the
//! executor below is shared so later Phase-2 tasks can add actions without
//! branching on a slug. All writes run through [`AuthorizedTx`] (RLS) after
//! `ensure_policy(target_slug, Write)` and an explicit `allowed_companies` check.

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::post;
use chrono::{NaiveDate, Utc};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::postgres::{PgArguments, PgRow};
use sqlx::query::Query;
use sqlx::{Postgres, Row};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::ensure_policy;

#[derive(Debug, Clone, Deserialize)]
pub struct MapperRequest {
    pub company: String,
    pub source_name: String,
}

/// Declarative description of one source → target draft transition.
#[derive(Debug, Clone, Copy)]
pub struct MapperSpec {
    pub action: &'static str,
    pub source_slug: &'static str,
    pub source_doctype: &'static str,
    pub source_table: &'static str,
    pub source_child: &'static str,
    pub target_slug: &'static str,
    pub target_doctype: &'static str,
    pub target_table: &'static str,
    pub target_child: &'static str,
    /// Party column on the source header (customer / supplier / party_name / vendor).
    pub source_party_col: &'static str,
    /// Party column copied to the target header.
    pub target_party_col: &'static str,
    pub suffix: &'static str,
    pub description_id: &'static str,
    /// Source date columns tried in order; the first non-null wins.
    /// Empty means the target draft is dated today.
    pub date_sources: &'static [&'static str],
    /// Target column receiving the resolved date.
    pub date_target: &'static str,
    pub copy_title: bool,
    /// Copy `set_warehouse` from the source header when both sides have it.
    pub copy_warehouse: bool,
    /// Child columns copied by name; fields the target lacks are omitted.
    pub item_fields: &'static [&'static str],
}

/// Fields shared by every source/target child table in the O2C/P2P flow.
const COMMON_ITEM_FIELDS: &[&str] = &[
    "item_code",
    "qty",
    "rate",
    "warehouse",
    "stock_uom",
    "uom",
    "stock_qty",
];

/// Proforma Invoice Item only stores the commercial fields.
const PROFORMA_ITEM_FIELDS: &[&str] = &["item_code", "qty", "uom", "rate"];

/// Request for Quotation Item has no `rate`; the Supplier Quotation draft
/// keeps the schema default (0) until purchasing fills it in.
const RFQ_ITEM_FIELDS: &[&str] = &[
    "item_code",
    "qty",
    "warehouse",
    "stock_uom",
    "uom",
    "stock_qty",
];

/// Single source of truth for the O2C/P2P mapper catalog.
pub static MAPPER_SPECS: &[MapperSpec] = &[
    MapperSpec {
        action: "make_sales_order_from_quotation",
        source_slug: "quotation",
        source_doctype: "Quotation",
        source_table: "doc_quotation",
        source_child: "doc_quotation_item",
        target_slug: "sales_order",
        target_doctype: "Sales Order",
        target_table: "doc_sales_order",
        target_child: "doc_sales_order_item",
        source_party_col: "party_name",
        target_party_col: "customer",
        suffix: "SO",
        description_id: "Petakan Penawaran Penjualan menjadi draf Pesanan Penjualan (Fase 2).",
        date_sources: &["transaction_date"],
        date_target: "transaction_date",
        copy_title: true,
        copy_warehouse: false,
        item_fields: COMMON_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_proforma_invoice_from_sales_order",
        source_slug: "sales_order",
        source_doctype: "Sales Order",
        source_table: "doc_sales_order",
        source_child: "doc_sales_order_item",
        target_slug: "proforma_invoice",
        target_doctype: "Proforma Invoice",
        target_table: "doc_proforma_invoice",
        target_child: "doc_proforma_invoice_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "PFI",
        description_id: "Petakan Pesanan Penjualan menjadi draf Faktur Proforma (Fase 2).",
        date_sources: &[],
        date_target: "proforma_date",
        copy_title: false,
        copy_warehouse: false,
        item_fields: PROFORMA_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_delivery_note_from_sales_order",
        source_slug: "sales_order",
        source_doctype: "Sales Order",
        source_table: "doc_sales_order",
        source_child: "doc_sales_order_item",
        target_slug: "delivery_note",
        target_doctype: "Delivery Note",
        target_table: "doc_delivery_note",
        target_child: "doc_delivery_note_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "DN",
        description_id: "Petakan Pesanan Penjualan menjadi draf Surat Jalan (Fase 2).",
        date_sources: &["delivery_date"],
        date_target: "posting_date",
        copy_title: true,
        copy_warehouse: true,
        item_fields: COMMON_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_sales_invoice_from_delivery_note",
        source_slug: "delivery_note",
        source_doctype: "Delivery Note",
        source_table: "doc_delivery_note",
        source_child: "doc_delivery_note_item",
        target_slug: "sales_invoice",
        target_doctype: "Sales Invoice",
        target_table: "doc_sales_invoice",
        target_child: "doc_sales_invoice_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "SI",
        description_id: "Petakan Surat Jalan menjadi draf Faktur Penjualan (Fase 2).",
        date_sources: &["posting_date"],
        date_target: "posting_date",
        copy_title: true,
        copy_warehouse: true,
        item_fields: COMMON_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_sales_invoice_from_sales_order",
        source_slug: "sales_order",
        source_doctype: "Sales Order",
        source_table: "doc_sales_order",
        source_child: "doc_sales_order_item",
        target_slug: "sales_invoice",
        target_doctype: "Sales Invoice",
        target_table: "doc_sales_invoice",
        target_child: "doc_sales_invoice_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "SI",
        description_id: "Petakan Pesanan Penjualan menjadi draf Faktur Penjualan (Fase 2).",
        date_sources: &[],
        date_target: "posting_date",
        copy_title: true,
        copy_warehouse: true,
        item_fields: COMMON_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_supplier_quotation_from_request_for_quotation",
        source_slug: "request_for_quotation",
        source_doctype: "Request for Quotation",
        source_table: "doc_request_for_quotation",
        source_child: "doc_request_for_quotation_item",
        target_slug: "supplier_quotation",
        target_doctype: "Supplier Quotation",
        target_table: "doc_supplier_quotation",
        target_child: "doc_supplier_quotation_item",
        source_party_col: "vendor",
        target_party_col: "supplier",
        suffix: "SQ",
        description_id: "Petakan Permintaan Penawaran menjadi draf Penawaran Pemasok (Fase 2).",
        date_sources: &["transaction_date"],
        date_target: "transaction_date",
        copy_title: true,
        copy_warehouse: false,
        item_fields: RFQ_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_purchase_order_from_supplier_quotation",
        source_slug: "supplier_quotation",
        source_doctype: "Supplier Quotation",
        source_table: "doc_supplier_quotation",
        source_child: "doc_supplier_quotation_item",
        target_slug: "purchase_order",
        target_doctype: "Purchase Order",
        target_table: "doc_purchase_order",
        target_child: "doc_purchase_order_item",
        source_party_col: "supplier",
        target_party_col: "supplier",
        suffix: "PO",
        description_id: "Petakan Penawaran Pemasok menjadi draf Pesanan Pembelian (Fase 2).",
        date_sources: &["transaction_date"],
        date_target: "transaction_date",
        copy_title: true,
        copy_warehouse: false,
        item_fields: COMMON_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_purchase_receipt_from_purchase_order",
        source_slug: "purchase_order",
        source_doctype: "Purchase Order",
        source_table: "doc_purchase_order",
        source_child: "doc_purchase_order_item",
        target_slug: "purchase_receipt",
        target_doctype: "Purchase Receipt",
        target_table: "doc_purchase_receipt",
        target_child: "doc_purchase_receipt_item",
        source_party_col: "supplier",
        target_party_col: "supplier",
        suffix: "PR",
        description_id: "Petakan Pesanan Pembelian menjadi draf Penerimaan Barang (Fase 2).",
        date_sources: &[],
        date_target: "posting_date",
        copy_title: true,
        copy_warehouse: true,
        item_fields: COMMON_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_purchase_invoice_from_purchase_receipt",
        source_slug: "purchase_receipt",
        source_doctype: "Purchase Receipt",
        source_table: "doc_purchase_receipt",
        source_child: "doc_purchase_receipt_item",
        target_slug: "purchase_invoice",
        target_doctype: "Purchase Invoice",
        target_table: "doc_purchase_invoice",
        target_child: "doc_purchase_invoice_item",
        source_party_col: "supplier",
        target_party_col: "supplier",
        suffix: "PI",
        description_id: "Petakan Penerimaan Barang menjadi draf Faktur Pembelian (Fase 2).",
        date_sources: &["posting_date"],
        date_target: "posting_date",
        copy_title: true,
        copy_warehouse: true,
        item_fields: COMMON_ITEM_FIELDS,
    },
    MapperSpec {
        action: "make_purchase_invoice_from_purchase_order",
        source_slug: "purchase_order",
        source_doctype: "Purchase Order",
        source_table: "doc_purchase_order",
        source_child: "doc_purchase_order_item",
        target_slug: "purchase_invoice",
        target_doctype: "Purchase Invoice",
        target_table: "doc_purchase_invoice",
        target_child: "doc_purchase_invoice_item",
        source_party_col: "supplier",
        target_party_col: "supplier",
        suffix: "PI",
        description_id: "Petakan Pesanan Pembelian menjadi draf Faktur Pembelian (Fase 2).",
        date_sources: &[],
        date_target: "posting_date",
        copy_title: true,
        copy_warehouse: true,
        item_fields: COMMON_ITEM_FIELDS,
    },
];

/// Resolves an action name to its declarative spec.
pub fn spec_for(action: &str) -> Option<&'static MapperSpec> {
    MAPPER_SPECS.iter().find(|spec| spec.action == action)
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
    let spec = spec_for(action)
        .ok_or_else(|| ServerError::Validation(format!("mapper '{action}' tidak dikenal")))?;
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
    ensure_policy(state, principal, spec.target_slug, PermissionAction::Write).await?;

    let new_name = format!(
        "{}-{}-{}",
        body.source_name,
        spec.suffix,
        Utc::now().timestamp_millis()
    );

    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let (party, set_warehouse, posting_date) = read_source_header(&mut tx, spec, body).await?;
    insert_target_header(
        &mut tx,
        spec,
        &new_name,
        &body.company,
        party,
        posting_date,
        set_warehouse.clone(),
    )
    .await?;
    let items = copy_target_items(
        &mut tx,
        spec,
        &body.source_name,
        &new_name,
        set_warehouse.as_deref(),
    )
    .await?;
    tx.commit().await?;

    Ok(json!({
        "action": action,
        "source": body.source_name,
        "target_doctype": spec.target_slug,
        "target_name": new_name,
        "items": items,
    }))
}

type HeaderValues = (Option<String>, Option<String>, NaiveDate);

async fn read_source_header(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    body: &MapperRequest,
) -> Result<HeaderValues, ServerError> {
    let mut select = vec![format!("\"{}\" AS party", spec.source_party_col)];
    if spec.copy_warehouse {
        select.push("\"set_warehouse\" AS set_warehouse".to_owned());
    }
    for (index, source) in spec.date_sources.iter().enumerate() {
        select.push(format!("\"{source}\" AS date_{index}"));
    }
    let sql = format!(
        "SELECT {} FROM \"{}\" WHERE name = $1 AND company = $2",
        select.join(", "),
        spec.source_table
    );
    let header = sqlx::query(&sql)
        .bind(&body.source_name)
        .bind(&body.company)
        .fetch_optional(&mut **tx.tx_mut())
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("sumber '{}'", body.source_name)))?;

    let party: Option<String> = header.try_get("party")?;
    let set_warehouse: Option<String> = if spec.copy_warehouse {
        header.try_get("set_warehouse")?
    } else {
        None
    };
    let mut posting_date = Utc::now().date_naive();
    for index in 0..spec.date_sources.len() {
        let alias = format!("date_{index}");
        if let Some(candidate) = header.try_get::<Option<NaiveDate>, _>(alias.as_str())? {
            posting_date = candidate;
            break;
        }
    }
    Ok((party, set_warehouse, posting_date))
}

async fn insert_target_header(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    new_name: &str,
    company: &str,
    party: Option<String>,
    posting_date: NaiveDate,
    set_warehouse: Option<String>,
) -> Result<(), ServerError> {
    let mut columns = vec![
        "name".to_owned(),
        "company".to_owned(),
        spec.target_party_col.to_owned(),
        spec.date_target.to_owned(),
        "docstatus".to_owned(),
        "status".to_owned(),
    ];
    let mut placeholders = vec![
        "$1".to_owned(),
        "$2".to_owned(),
        "$3".to_owned(),
        "$4".to_owned(),
        "0".to_owned(),
        "'Draft'".to_owned(),
    ];
    if spec.copy_title {
        // `title` is seeded from the document name ($1), so it adds no bind.
        columns.push("title".to_owned());
        placeholders.push("$1".to_owned());
    }
    if spec.copy_warehouse {
        // `set_warehouse` is always the fifth bound value.
        columns.push("set_warehouse".to_owned());
        placeholders.push("$5".to_owned());
    }
    let sql = format!(
        "INSERT INTO \"{}\" ({}) VALUES ({})",
        spec.target_table,
        columns.join(", "),
        placeholders.join(", ")
    );
    let mut query = sqlx::query(&sql)
        .bind(new_name)
        .bind(company)
        .bind(party)
        .bind(posting_date);
    if spec.copy_warehouse {
        query = query.bind(set_warehouse);
    }
    query.execute(&mut **tx.tx_mut()).await?;
    Ok(())
}

async fn copy_target_items(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    source_name: &str,
    new_name: &str,
    fallback_warehouse: Option<&str>,
) -> Result<usize, ServerError> {
    let source_columns = spec
        .item_fields
        .iter()
        .map(|field| format!("\"{field}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let rows = sqlx::query(&format!(
        "SELECT {source_columns} FROM \"{}\" WHERE parent = $1 ORDER BY idx, name",
        spec.source_child
    ))
    .bind(source_name)
    .fetch_all(&mut **tx.tx_mut())
    .await?;

    let mut columns = vec![
        "name".to_owned(),
        "parent".to_owned(),
        "parenttype".to_owned(),
        "parentfield".to_owned(),
        "idx".to_owned(),
    ];
    columns.extend(spec.item_fields.iter().map(|field| (*field).to_owned()));
    let mut placeholders = vec![
        "$1".to_owned(),
        "$2".to_owned(),
        "$3".to_owned(),
        "'items'".to_owned(),
        "$4".to_owned(),
    ];
    for index in 0..spec.item_fields.len() {
        placeholders.push(format!("${}", index + 5));
    }
    let sql = format!(
        "INSERT INTO \"{}\" ({}) VALUES ({})",
        spec.target_child,
        columns.join(", "),
        placeholders.join(", ")
    );

    for (index, row) in rows.iter().enumerate() {
        let item_name = format!("{new_name}-ITM-{}", index + 1);
        let mut query = sqlx::query(&sql)
            .bind(item_name)
            .bind(new_name)
            .bind(spec.target_doctype)
            .bind(index as i32 + 1);
        for field in spec.item_fields {
            query = bind_item_field(query, row, field, fallback_warehouse)?;
        }
        query.execute(&mut **tx.tx_mut()).await?;
    }
    Ok(rows.len())
}

fn bind_item_field<'q>(
    query: Query<'q, Postgres, PgArguments>,
    row: &PgRow,
    field: &str,
    fallback_warehouse: Option<&str>,
) -> Result<Query<'q, Postgres, PgArguments>, ServerError> {
    Ok(match field {
        "item_code" => query.bind(row.try_get::<Option<String>, _>("item_code")?),
        "qty" => query.bind(row.try_get::<Decimal, _>("qty")?),
        "rate" => query.bind(row.try_get::<Decimal, _>("rate")?),
        "warehouse" => query.bind(
            row.try_get::<Option<String>, _>("warehouse")?
                .or_else(|| fallback_warehouse.map(str::to_owned)),
        ),
        "stock_uom" => query.bind(row.try_get::<Option<String>, _>("stock_uom")?),
        "uom" => query.bind(row.try_get::<Option<String>, _>("uom")?),
        "stock_qty" => query.bind(row.try_get::<Decimal, _>("stock_qty")?),
        other => {
            return Err(ServerError::Internal(format!(
                "mapper item field '{other}' tidak didukung"
            )));
        }
    })
}
