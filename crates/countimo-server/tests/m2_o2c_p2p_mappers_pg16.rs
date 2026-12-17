//! PG16 integration: O2C/P2P draft mappers (Task P0).
//!
//! Covers all 10 documented transitions, the AI capability catalog exposure,
//! and the negative policy paths (unknown action 422, cross-company 403,
//! target DocType without write permission 403).

use std::path::Path;
use std::sync::Arc;

use chrono::{NaiveDate, Utc};
use countimo_agent_core::DomainProvider;
use countimo_metadata::MetadataRegistry;
use countimo_server::ServerError;
use countimo_server::domain_provider::ServerDomainProvider;
use countimo_server::mappers_routes::{MapperRequest, map_document};
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use rust_decimal::Decimal;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, QueryBuilder, Row};

const EXPECTED_ACTIONS: &[(&str, &str, &str)] = &[
    (
        "make_sales_order_from_quotation",
        "Quotation",
        "Sales Order",
    ),
    (
        "make_proforma_invoice_from_sales_order",
        "Sales Order",
        "Proforma Invoice",
    ),
    (
        "make_delivery_note_from_sales_order",
        "Sales Order",
        "Delivery Note",
    ),
    (
        "make_sales_invoice_from_delivery_note",
        "Delivery Note",
        "Sales Invoice",
    ),
    (
        "make_sales_invoice_from_sales_order",
        "Sales Order",
        "Sales Invoice",
    ),
    (
        "make_supplier_quotation_from_request_for_quotation",
        "Request for Quotation",
        "Supplier Quotation",
    ),
    (
        "make_purchase_order_from_supplier_quotation",
        "Supplier Quotation",
        "Purchase Order",
    ),
    (
        "make_purchase_receipt_from_purchase_order",
        "Purchase Order",
        "Purchase Receipt",
    ),
    (
        "make_purchase_invoice_from_purchase_receipt",
        "Purchase Receipt",
        "Purchase Invoice",
    ),
    (
        "make_purchase_invoice_from_purchase_order",
        "Purchase Order",
        "Purchase Invoice",
    ),
];

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("connect PostgreSQL 16");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
}

fn registry() -> Arc<MetadataRegistry> {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap())
}

fn principal(company: &str, suffix: u128, tier: UserTier, roles: &[&str]) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-mapper-{suffix}"),
        user_id: format!("mapper-{suffix}@example.id"),
        username: "mapper-tester".to_owned(),
        tier,
        device_id: format!("dev-mapper-{suffix}"),
        session_id: format!("sess-mapper-{suffix}"),
        roles: roles.iter().map(|role| (*role).to_owned()).collect(),
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

/// Inserts a minimal source document header plus one child row.
#[allow(clippy::too_many_arguments)]
async fn insert_source(
    pool: &PgPool,
    table: &str,
    party_col: &str,
    name: &str,
    company: &str,
    party: &str,
    dates: &[(&str, NaiveDate)],
    warehouse: Option<&str>,
    grand_total: Option<Decimal>,
) {
    let mut cols = vec![
        "name".to_owned(),
        "company".to_owned(),
        party_col.to_owned(),
        "docstatus".to_owned(),
    ];
    cols.extend(dates.iter().map(|(col, _)| (*col).to_owned()));
    if warehouse.is_some() {
        cols.push("set_warehouse".to_owned());
    }
    if grand_total.is_some() {
        cols.push("grand_total".to_owned());
    }

    let mut builder = QueryBuilder::<Postgres>::new(format!("INSERT INTO \"{table}\" ("));
    for (index, col) in cols.iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        builder.push(format!("\"{col}\""));
    }
    builder.push(") VALUES (");
    builder.push_bind(name);
    builder.push(", ");
    builder.push_bind(company);
    builder.push(", ");
    builder.push_bind(party);
    builder.push(", 1");
    for (_, date) in dates {
        builder.push(", ");
        builder.push_bind(*date);
    }
    if let Some(warehouse) = warehouse {
        builder.push(", ");
        builder.push_bind(warehouse);
    }
    if let Some(grand_total) = grand_total {
        builder.push(", ");
        builder.push_bind(grand_total);
    }
    builder.push(")");
    builder.build().execute(pool).await.unwrap();
}

/// Inserts one tax child row. Sales tax tables have no `add_deduct_tax`
/// column, purchase tax tables do, so the caller controls that field.
async fn insert_source_tax(
    pool: &PgPool,
    table: &str,
    parenttype: &str,
    name: &str,
    parent: &str,
    tax_amount: i64,
    add_deduct: Option<&str>,
) {
    let mut builder = QueryBuilder::<Postgres>::new(format!(
        "INSERT INTO \"{table}\" \
            (name, parent, parenttype, parentfield, idx, charge_type, account_head, description, \
             rate, tax_amount, total"
    ));
    if add_deduct.is_some() {
        builder.push(", add_deduct_tax");
    }
    builder.push(") VALUES (");
    builder.push_bind(name);
    builder.push(", ");
    builder.push_bind(parent);
    builder.push(", ");
    builder.push_bind(parenttype);
    let (charge_type, rate) = if tax_amount == 330 {
        ("On Net Total", Decimal::from(11))
    } else {
        ("Actual", Decimal::ZERO)
    };
    builder.push(", 'taxes', 1, ");
    builder.push_bind(charge_type);
    builder.push(", 'Pajak PPN', 'PPN 11%', ");
    builder.push_bind(rate);
    builder.push(", ");
    builder.push_bind(Decimal::from(tax_amount));
    builder.push(", ");
    builder.push_bind(Decimal::from(tax_amount));
    if let Some(value) = add_deduct {
        builder.push(", ");
        builder.push_bind(value);
    }
    builder.push(")");
    builder.build().execute(pool).await.unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn insert_source_item(
    pool: &PgPool,
    table: &str,
    parenttype: &str,
    name: &str,
    parent: &str,
    item_code: &str,
    qty: i64,
    rate: Option<i64>,
) {
    let mut builder = QueryBuilder::<Postgres>::new(format!(
        "INSERT INTO \"{table}\" \
            (name, parent, parenttype, parentfield, idx, item_code, qty, warehouse, \
             stock_uom, uom, stock_qty"
    ));
    if rate.is_some() {
        builder.push(", rate");
    }
    builder.push(") VALUES (");
    builder.push_bind(name);
    builder.push(", ");
    builder.push_bind(parent);
    builder.push(", ");
    builder.push_bind(parenttype);
    builder.push(", 'items', 1, ");
    builder.push_bind(item_code);
    builder.push(", ");
    builder.push_bind(Decimal::from(qty));
    builder.push(", 'GUDANG-ITEM', 'Unit', 'Unit', ");
    builder.push_bind(Decimal::from(qty));
    if let Some(rate) = rate {
        builder.push(", ");
        builder.push_bind(Decimal::from(rate));
    }
    builder.push(")");
    builder.build().execute(pool).await.unwrap();
}

struct TargetHeader {
    company: String,
    party: Option<String>,
    date: NaiveDate,
    docstatus: i16,
    status: Option<String>,
    warehouse: Option<String>,
    grand_total: Decimal,
}

async fn fetch_target_header(
    pool: &PgPool,
    table: &str,
    name: &str,
    party_col: &str,
    date_col: &str,
    has_warehouse: bool,
) -> TargetHeader {
    let warehouse_sql = if has_warehouse {
        "set_warehouse"
    } else {
        "NULL::varchar"
    };
    let sql = format!(
        "SELECT company, \"{party_col}\" AS party, \"{date_col}\" AS doc_date, docstatus, status, \
                {warehouse_sql} AS warehouse, grand_total \
         FROM \"{table}\" WHERE name = $1"
    );
    let row = sqlx::query(&sql).bind(name).fetch_one(pool).await.unwrap();
    TargetHeader {
        company: row.try_get("company").unwrap(),
        party: row.try_get("party").unwrap(),
        date: row.try_get("doc_date").unwrap(),
        docstatus: row.try_get("docstatus").unwrap(),
        status: row.try_get("status").unwrap(),
        warehouse: row.try_get("warehouse").unwrap(),
        grand_total: row.try_get("grand_total").unwrap(),
    }
}

#[derive(Debug)]
struct TargetItem {
    item_code: String,
    qty: Decimal,
    rate: Decimal,
    amount: Decimal,
}

async fn fetch_target_items(pool: &PgPool, table: &str, parent: &str) -> Vec<TargetItem> {
    let sql = format!(
        "SELECT item_code, qty, rate, amount FROM \"{table}\" WHERE parent = $1 ORDER BY idx, name"
    );
    sqlx::query(&sql)
        .bind(parent)
        .fetch_all(pool)
        .await
        .unwrap()
        .into_iter()
        .map(|row| TargetItem {
            item_code: row.try_get("item_code").unwrap(),
            qty: row.try_get("qty").unwrap(),
            rate: row.try_get("rate").unwrap(),
            amount: row.try_get("amount").unwrap(),
        })
        .collect()
}

/// Reads the header totals written by the mapper. Only call for target
/// DocTypes that actually expose these columns (Proforma Invoice does not).
async fn fetch_target_totals(
    pool: &PgPool,
    table: &str,
    name: &str,
) -> (Decimal, Decimal, Decimal) {
    let sql = format!(
        "SELECT net_total, total, total_taxes_and_charges FROM \"{table}\" WHERE name = $1"
    );
    let row = sqlx::query(&sql).bind(name).fetch_one(pool).await.unwrap();
    (
        row.try_get("net_total").unwrap(),
        row.try_get("total").unwrap(),
        row.try_get("total_taxes_and_charges").unwrap(),
    )
}

async fn fetch_target_text(pool: &PgPool, table: &str, column: &str, name: &str) -> Option<String> {
    sqlx::query_scalar(&format!(
        "SELECT \"{column}\" FROM \"{table}\" WHERE name = $1"
    ))
    .bind(name)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn run_action(
    state: &countimo_server::AppState,
    principal: &AuthPrincipal,
    action: &str,
    company: &str,
    source_name: &str,
) -> serde_json::Value {
    map_document(
        state,
        principal,
        action,
        &MapperRequest {
            company: company.to_owned(),
            source_name: source_name.to_owned(),
        },
    )
    .await
    .unwrap_or_else(|err| panic!("aksi {action} gagal: {err}"))
}

struct MapperCase<'a> {
    action: &'static str,
    source: &'a str,
    target_table: &'static str,
    party_col: &'static str,
    date_col: &'static str,
    has_warehouse: bool,
    expected_party: &'static str,
    expected_date: NaiveDate,
    expected_warehouse: Option<&'static str>,
    expected_item: &'static str,
    expected_rate: i64,
}

/// Expected totals derived independently from the copied lines
/// (`qty * rate = 2 * 1500 = 3000`) and the source tax rows. The source
/// headers intentionally carry unrelated grand totals (999/888/777/666) to
/// prove the mapper recomputes instead of copying them.
///
/// Returns `(net_total, tax_total, grand_total, target_has_total_columns)`.
fn expected_totals(action: &str) -> (Decimal, Decimal, Decimal, bool) {
    let net = Decimal::from(3000);
    match action {
        "make_sales_order_from_quotation" => (net, Decimal::from(100), Decimal::from(3100), true),
        "make_proforma_invoice_from_sales_order" => {
            // Proforma Invoice only stores grand_total.
            (net, Decimal::ZERO, net, false)
        }
        "make_delivery_note_from_sales_order" => {
            (net, Decimal::from(300), Decimal::from(3300), true)
        }
        "make_sales_invoice_from_delivery_note" => {
            (net, Decimal::from(330), Decimal::from(3330), true)
        }
        "make_sales_invoice_from_sales_order" => {
            (net, Decimal::from(300), Decimal::from(3300), true)
        }
        "make_supplier_quotation_from_request_for_quotation" => {
            // RFQ Item has no rate/amount, so the draft starts at zero.
            (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO, true)
        }
        "make_purchase_order_from_supplier_quotation" => {
            (net, Decimal::from(50), Decimal::from(3050), true)
        }
        "make_purchase_receipt_from_purchase_order" => {
            (net, Decimal::from(700), Decimal::from(3700), true)
        }
        "make_purchase_invoice_from_purchase_receipt" => {
            (net, Decimal::from(200), Decimal::from(3200), true)
        }
        "make_purchase_invoice_from_purchase_order" => {
            (net, Decimal::from(700), Decimal::from(3700), true)
        }
        other => panic!("aksi tanpa ekspektasi total: {other}"),
    }
}

#[tokio::test]
async fn all_o2c_p2p_mappers_copy_headers_and_items_into_drafts() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Mapper P0 {suffix}");
    let principal = principal(
        &company,
        suffix,
        UserTier::Tier0AdminServer,
        &["System Manager"],
    );
    let state = countimo_server::AppState::new(pool.clone(), registry());

    // Source documents, one per distinct source DocType.
    let quotation = format!("QUO-{suffix}");
    let sales_order = format!("SO-{suffix}");
    let delivery_note = format!("DN-{suffix}");
    let rfq = format!("RFQ-{suffix}");
    let supplier_quotation = format!("SQ-{suffix}");
    let purchase_order = format!("PO-{suffix}");
    let purchase_receipt = format!("PR-{suffix}");

    insert_source(
        &pool,
        "doc_quotation",
        "party_name",
        &quotation,
        &company,
        "Pelanggan A",
        &[(
            "transaction_date",
            NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(),
        )],
        None,
        None,
    )
    .await;
    insert_source_item(
        &pool,
        "doc_quotation_item",
        "Quotation",
        &format!("QOI-{suffix}"),
        &quotation,
        "ITEM-Q",
        2,
        Some(1500),
    )
    .await;
    sqlx::query("UPDATE doc_quotation SET customer_name = 'Pelanggan A' WHERE name = $1")
        .bind(&quotation)
        .execute(&pool)
        .await
        .unwrap();
    insert_source_tax(
        &pool,
        "doc_sales_taxes_and_charges",
        "Quotation",
        &format!("QOT-{suffix}"),
        &quotation,
        100,
        None,
    )
    .await;

    insert_source(
        &pool,
        "doc_sales_order",
        "customer",
        &sales_order,
        &company,
        "Pelanggan A",
        &[(
            "delivery_date",
            NaiveDate::from_ymd_opt(2026, 2, 2).unwrap(),
        )],
        Some("GUDANG-A"),
        Some(Decimal::from(999)),
    )
    .await;
    insert_source_item(
        &pool,
        "doc_sales_order_item",
        "Sales Order",
        &format!("SOI-{suffix}"),
        &sales_order,
        "ITEM-SO",
        2,
        Some(1500),
    )
    .await;
    // Exercise the legacy behaviour: a null item warehouse falls back to the
    // source header `set_warehouse` when building the target draft item.
    sqlx::query("UPDATE doc_sales_order_item SET warehouse = NULL WHERE parent = $1")
        .bind(&sales_order)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE doc_sales_order SET po_no = 'PO-REF' WHERE name = $1")
        .bind(&sales_order)
        .execute(&pool)
        .await
        .unwrap();
    insert_source_tax(
        &pool,
        "doc_sales_taxes_and_charges",
        "Sales Order",
        &format!("SOT-{suffix}"),
        &sales_order,
        300,
        None,
    )
    .await;

    insert_source(
        &pool,
        "doc_delivery_note",
        "customer",
        &delivery_note,
        &company,
        "Pelanggan A",
        &[("posting_date", NaiveDate::from_ymd_opt(2026, 2, 3).unwrap())],
        Some("GUDANG-B"),
        Some(Decimal::from(888)),
    )
    .await;
    insert_source_item(
        &pool,
        "doc_delivery_note_item",
        "Delivery Note",
        &format!("DNI-{suffix}"),
        &delivery_note,
        "ITEM-DN",
        2,
        Some(1500),
    )
    .await;
    insert_source_tax(
        &pool,
        "doc_sales_taxes_and_charges",
        "Delivery Note",
        &format!("DNT-{suffix}"),
        &delivery_note,
        330,
        None,
    )
    .await;

    insert_source(
        &pool,
        "doc_request_for_quotation",
        "vendor",
        &rfq,
        &company,
        "Pemasok A",
        &[(
            "transaction_date",
            NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
        )],
        None,
        None,
    )
    .await;
    insert_source_item(
        &pool,
        "doc_request_for_quotation_item",
        "Request for Quotation",
        &format!("RFQI-{suffix}"),
        &rfq,
        "ITEM-RFQ",
        2,
        None,
    )
    .await;

    insert_source(
        &pool,
        "doc_supplier_quotation",
        "supplier",
        &supplier_quotation,
        &company,
        "Pemasok A",
        &[(
            "transaction_date",
            NaiveDate::from_ymd_opt(2026, 3, 2).unwrap(),
        )],
        None,
        None,
    )
    .await;
    insert_source_item(
        &pool,
        "doc_supplier_quotation_item",
        "Supplier Quotation",
        &format!("SQI-{suffix}"),
        &supplier_quotation,
        "ITEM-SQ",
        2,
        Some(1500),
    )
    .await;
    insert_source_tax(
        &pool,
        "doc_purchase_taxes_and_charges",
        "Supplier Quotation",
        &format!("SQT-{suffix}"),
        &supplier_quotation,
        50,
        Some("Add"),
    )
    .await;

    insert_source(
        &pool,
        "doc_purchase_order",
        "supplier",
        &purchase_order,
        &company,
        "Pemasok A",
        &[(
            "transaction_date",
            NaiveDate::from_ymd_opt(2026, 3, 3).unwrap(),
        )],
        Some("GUDANG-C"),
        Some(Decimal::from(777)),
    )
    .await;
    insert_source_item(
        &pool,
        "doc_purchase_order_item",
        "Purchase Order",
        &format!("POI-{suffix}"),
        &purchase_order,
        "ITEM-PO",
        2,
        Some(1500),
    )
    .await;
    insert_source_tax(
        &pool,
        "doc_purchase_taxes_and_charges",
        "Purchase Order",
        &format!("POT-{suffix}"),
        &purchase_order,
        700,
        Some("Add"),
    )
    .await;

    insert_source(
        &pool,
        "doc_purchase_receipt",
        "supplier",
        &purchase_receipt,
        &company,
        "Pemasok A",
        &[("posting_date", NaiveDate::from_ymd_opt(2026, 3, 4).unwrap())],
        Some("GUDANG-D"),
        Some(Decimal::from(666)),
    )
    .await;
    insert_source_item(
        &pool,
        "doc_purchase_receipt_item",
        "Purchase Receipt",
        &format!("PRI-{suffix}"),
        &purchase_receipt,
        "ITEM-PR",
        2,
        Some(1500),
    )
    .await;
    insert_source_tax(
        &pool,
        "doc_purchase_taxes_and_charges",
        "Purchase Receipt",
        &format!("PRT-{suffix}"),
        &purchase_receipt,
        200,
        Some("Add"),
    )
    .await;

    let today = Utc::now().date_naive();
    let d = |y, m, day| NaiveDate::from_ymd_opt(y, m, day).unwrap();

    let cases = [
        MapperCase {
            action: "make_sales_order_from_quotation",
            source: &quotation,
            target_table: "doc_sales_order",
            party_col: "customer",
            date_col: "transaction_date",
            has_warehouse: true,
            expected_party: "Pelanggan A",
            expected_date: d(2026, 1, 5),
            expected_warehouse: None,
            expected_item: "ITEM-Q",
            expected_rate: 1500,
        },
        MapperCase {
            action: "make_proforma_invoice_from_sales_order",
            source: &sales_order,
            target_table: "doc_proforma_invoice",
            party_col: "customer",
            date_col: "proforma_date",
            has_warehouse: false,
            expected_party: "Pelanggan A",
            expected_date: today,
            expected_warehouse: None,
            expected_item: "ITEM-SO",
            expected_rate: 1500,
        },
        MapperCase {
            action: "make_delivery_note_from_sales_order",
            source: &sales_order,
            target_table: "doc_delivery_note",
            party_col: "customer",
            date_col: "posting_date",
            has_warehouse: true,
            expected_party: "Pelanggan A",
            expected_date: d(2026, 2, 2),
            expected_warehouse: Some("GUDANG-A"),
            expected_item: "ITEM-SO",
            expected_rate: 1500,
        },
        MapperCase {
            action: "make_sales_invoice_from_delivery_note",
            source: &delivery_note,
            target_table: "doc_sales_invoice",
            party_col: "customer",
            date_col: "posting_date",
            has_warehouse: true,
            expected_party: "Pelanggan A",
            expected_date: d(2026, 2, 3),
            expected_warehouse: Some("GUDANG-B"),
            expected_item: "ITEM-DN",
            expected_rate: 1500,
        },
        MapperCase {
            action: "make_sales_invoice_from_sales_order",
            source: &sales_order,
            target_table: "doc_sales_invoice",
            party_col: "customer",
            date_col: "posting_date",
            has_warehouse: true,
            expected_party: "Pelanggan A",
            expected_date: today,
            expected_warehouse: Some("GUDANG-A"),
            expected_item: "ITEM-SO",
            expected_rate: 1500,
        },
        MapperCase {
            action: "make_supplier_quotation_from_request_for_quotation",
            source: &rfq,
            target_table: "doc_supplier_quotation",
            party_col: "supplier",
            date_col: "transaction_date",
            has_warehouse: false,
            expected_party: "Pemasok A",
            expected_date: d(2026, 3, 1),
            expected_warehouse: None,
            expected_item: "ITEM-RFQ",
            expected_rate: 0,
        },
        MapperCase {
            action: "make_purchase_order_from_supplier_quotation",
            source: &supplier_quotation,
            target_table: "doc_purchase_order",
            party_col: "supplier",
            date_col: "transaction_date",
            has_warehouse: true,
            expected_party: "Pemasok A",
            expected_date: d(2026, 3, 2),
            expected_warehouse: None,
            expected_item: "ITEM-SQ",
            expected_rate: 1500,
        },
        MapperCase {
            action: "make_purchase_receipt_from_purchase_order",
            source: &purchase_order,
            target_table: "doc_purchase_receipt",
            party_col: "supplier",
            date_col: "posting_date",
            has_warehouse: true,
            expected_party: "Pemasok A",
            expected_date: today,
            expected_warehouse: Some("GUDANG-C"),
            expected_item: "ITEM-PO",
            expected_rate: 1500,
        },
        MapperCase {
            action: "make_purchase_invoice_from_purchase_receipt",
            source: &purchase_receipt,
            target_table: "doc_purchase_invoice",
            party_col: "supplier",
            date_col: "posting_date",
            has_warehouse: true,
            expected_party: "Pemasok A",
            expected_date: d(2026, 3, 4),
            expected_warehouse: Some("GUDANG-D"),
            expected_item: "ITEM-PR",
            expected_rate: 1500,
        },
        MapperCase {
            action: "make_purchase_invoice_from_purchase_order",
            source: &purchase_order,
            target_table: "doc_purchase_invoice",
            party_col: "supplier",
            date_col: "posting_date",
            has_warehouse: true,
            expected_party: "Pemasok A",
            expected_date: today,
            expected_warehouse: Some("GUDANG-C"),
            expected_item: "ITEM-PO",
            expected_rate: 1500,
        },
    ];

    for case in &cases {
        let action = case.action;
        let result = run_action(&state, &principal, action, &company, case.source).await;
        let target_name = result["target_name"].as_str().unwrap().to_owned();
        assert_eq!(result["items"].as_i64(), Some(1), "aksi {action}");

        let header = fetch_target_header(
            &pool,
            case.target_table,
            &target_name,
            case.party_col,
            case.date_col,
            case.has_warehouse,
        )
        .await;
        assert_eq!(header.company, company, "company target {action}");
        assert_eq!(
            header.party.as_deref(),
            Some(case.expected_party),
            "party {action}"
        );
        assert_eq!(header.date, case.expected_date, "tanggal target {action}");
        assert_eq!(header.docstatus, 0, "target harus draft: {action}");
        assert_eq!(
            header.status.as_deref(),
            Some("Draft"),
            "status target {action}"
        );
        if case.has_warehouse {
            assert_eq!(
                header.warehouse.as_deref(),
                case.expected_warehouse,
                "gudang target {action}"
            );
        }
        let (expected_net, expected_tax, expected_grand, has_totals) = expected_totals(action);
        assert_eq!(
            header.grand_total, expected_grand,
            "grand_total {action} harus dihitung dari baris yang disalin"
        );
        let response_grand: Decimal = result["grand_total"].as_str().unwrap().parse().unwrap();
        assert_eq!(
            response_grand, expected_grand,
            "grand_total response {action}"
        );
        if has_totals {
            let (net_total, total, tax_total) =
                fetch_target_totals(&pool, case.target_table, &target_name).await;
            assert_eq!(net_total, expected_net, "net_total {action}");
            assert_eq!(total, expected_net, "total {action}");
            assert_eq!(tax_total, expected_tax, "total_taxes_and_charges {action}");
            assert_eq!(
                net_total + tax_total,
                expected_grand,
                "grand_total = net + tax {action}"
            );
        }

        let items =
            fetch_target_items(&pool, &format!("{}_item", case.target_table), &target_name).await;
        assert_eq!(items.len(), 1, "jumlah item {action}");
        assert_eq!(items[0].item_code, case.expected_item, "item_code {action}");
        assert_eq!(items[0].qty, Decimal::from(2), "qty {action}");
        assert_eq!(
            items[0].rate,
            Decimal::from(case.expected_rate),
            "rate {action}"
        );
        assert_eq!(
            items[0].amount,
            Decimal::from(case.expected_rate) * Decimal::from(2),
            "amount hasil transform qty x rate {action}"
        );

        // Declarative extra-header mapping (source → target column) is proven
        // per action instead of relying on a hard-coded executor branch.
        match action {
            "make_sales_order_from_quotation" => {
                assert_eq!(
                    fetch_target_text(&pool, case.target_table, "customer_name", &target_name)
                        .await
                        .as_deref(),
                    Some("Pelanggan A"),
                    "customer_name dari header_fields"
                );
            }
            "make_proforma_invoice_from_sales_order" => {
                assert_eq!(
                    fetch_target_text(&pool, case.target_table, "sales_order", &target_name)
                        .await
                        .as_deref(),
                    Some(sales_order.as_str()),
                    "link sales_order dari header_fields"
                );
            }
            "make_delivery_note_from_sales_order" => {
                assert_eq!(
                    fetch_target_text(&pool, case.target_table, "po_no", &target_name)
                        .await
                        .as_deref(),
                    Some("PO-REF"),
                    "po_no dari header_fields"
                );
                let warehouse: Option<String> = sqlx::query_scalar(&format!(
                    "SELECT warehouse FROM \"{}_item\" WHERE parent = $1",
                    case.target_table
                ))
                .bind(&target_name)
                .fetch_one(&pool)
                .await
                .unwrap();
                assert_eq!(
                    warehouse.as_deref(),
                    Some("GUDANG-A"),
                    "item tanpa gudang harus memakai set_warehouse header (perilaku lama)"
                );
            }
            "make_purchase_order_from_supplier_quotation" => {
                assert_eq!(
                    fetch_target_text(&pool, case.target_table, "ref_sq", &target_name)
                        .await
                        .as_deref(),
                    Some(supplier_quotation.as_str()),
                    "ref_sq dari header_fields"
                );
            }
            _ => {}
        }
    }
}

#[tokio::test]
async fn ai_catalog_exposes_all_ten_mappers_as_confirmed_draft_actions() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Katalog P0 {suffix}");
    let principal = principal(&company, suffix, UserTier::Tier2Head, &["Sales Manager"]);
    let provider = ServerDomainProvider::new(registry(), pool);

    let catalog = provider.find_domain_actions(&principal, "").await.unwrap();
    let actions = catalog["actions"].as_array().unwrap();
    for (method, source, target) in EXPECTED_ACTIONS {
        let found = actions
            .iter()
            .find(|entry| entry["method"] == *method)
            .unwrap_or_else(|| panic!("aksi '{method}' tidak ada di katalog AI"));
        assert_eq!(found["source_doctype"], *source, "source {method}");
        assert_eq!(found["target_doctype"], *target, "target {method}");
        assert_eq!(found["risk"], "draft_mapper", "risk {method}");
        assert_eq!(
            found["requires_confirmation"],
            serde_json::json!(true),
            "requires_confirmation {method}"
        );
    }

    let described = provider
        .describe_domain_action(&principal, "make_proforma_invoice_from_sales_order", None)
        .await
        .unwrap();
    assert_eq!(described["target_doctype"], "Proforma Invoice");
    assert_eq!(described["risk"], "draft_mapper");
    assert_eq!(described["matched_by"], "action");

    // Regression: an exact action name must win over an earlier spec that
    // merely matches the same target DocType. Before the two-pass lookup,
    // "Sales Invoice" returned make_sales_invoice_from_delivery_note (spec 4)
    // for the exact make_sales_invoice_from_sales_order request (spec 5).
    let exact = provider
        .describe_domain_action(
            &principal,
            "make_sales_invoice_from_sales_order",
            Some("Sales Invoice"),
        )
        .await
        .unwrap();
    assert_eq!(exact["method"], "make_sales_invoice_from_sales_order");
    assert_eq!(exact["matched_by"], "action");

    // Exact non-mapper action names also win over mapper doctype matches.
    let non_mapper = provider
        .describe_domain_action(
            &principal,
            "export_coretax_xml_batch",
            Some("Sales Invoice"),
        )
        .await
        .unwrap();
    assert_eq!(non_mapper["method"], "export_coretax_xml_batch");
    assert_eq!(non_mapper["matched_by"], "action");

    // Doctype-only callers still get a fallback, marked as such.
    let fallback = provider
        .describe_domain_action(&principal, "bukan_nama_aksi", Some("Delivery Note"))
        .await
        .unwrap();
    assert_eq!(fallback["matched_by"], "doctype");
    assert_eq!(fallback["target_doctype"], "Delivery Note");
}

#[tokio::test]
async fn mapper_rejects_unknown_action_cross_company_and_missing_write_permission() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Negatif P0 {suffix}");
    let other_company = format!("PT Lain P0 {suffix}");
    let source = format!("SO-NEG-{suffix}");
    insert_source(
        &pool,
        "doc_sales_order",
        "customer",
        &source,
        &company,
        "Pelanggan A",
        &[(
            "delivery_date",
            NaiveDate::from_ymd_opt(2026, 2, 2).unwrap(),
        )],
        Some("GUDANG-A"),
        None,
    )
    .await;
    let state = countimo_server::AppState::new(pool.clone(), registry());

    // Unknown action -> 422 (ServerError::Validation).
    let admin = principal(
        &company,
        suffix,
        UserTier::Tier0AdminServer,
        &["System Manager"],
    );
    let unknown = map_document(
        &state,
        &admin,
        "make_unknown_document",
        &MapperRequest {
            company: company.clone(),
            source_name: source.clone(),
        },
    )
    .await;
    assert!(
        matches!(unknown, Err(ServerError::Validation(_))),
        "aksi tak dikenal harus 422, dapat: {unknown:?}"
    );

    // Principal outside allowed_companies -> 403.
    let limited = principal(&company, suffix, UserTier::Tier1AdminOps, &["All"]);
    let cross = map_document(
        &state,
        &limited,
        "make_delivery_note_from_sales_order",
        &MapperRequest {
            company: other_company,
            source_name: source.clone(),
        },
    )
    .await;
    assert!(
        matches!(cross, Err(ServerError::Forbidden(_))),
        "company lain harus 403, dapat: {cross:?}"
    );

    // Role "All" only has read on Sales Invoice -> no write permission -> 403.
    let denied = map_document(
        &state,
        &limited,
        "make_sales_invoice_from_sales_order",
        &MapperRequest {
            company: company.clone(),
            source_name: source.clone(),
        },
    )
    .await;
    assert!(
        matches!(denied, Err(ServerError::Forbidden(_))),
        "tanpa izin write target harus 403, dapat: {denied:?}"
    );

    // Role "Stock Manager" can write Delivery Note but cannot read Sales Order:
    // the source Read check must reject before loading the source header.
    let no_source_read = principal(
        &company,
        suffix,
        UserTier::Tier1AdminOps,
        &["Stock Manager"],
    );
    let denied_source = map_document(
        &state,
        &no_source_read,
        "make_delivery_note_from_sales_order",
        &MapperRequest {
            company: company.clone(),
            source_name: source.clone(),
        },
    )
    .await;
    assert!(
        matches!(denied_source, Err(ServerError::Forbidden(_))),
        "tanpa izin read sumber harus 403, dapat: {denied_source:?}"
    );

    // Sanity: the same source is readable so the 403 came from policy, not lookup.
    let header = fetch_target_header(
        &pool,
        "doc_sales_order",
        &source,
        "customer",
        "delivery_date",
        true,
    )
    .await;
    assert_eq!(header.party.as_deref(), Some("Pelanggan A"));
}

#[tokio::test]
async fn discounted_source_is_rejected_while_clean_source_still_maps() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Mapper Discount {suffix}");
    let principal = principal(
        &company,
        suffix,
        UserTier::Tier0AdminServer,
        &["System Manager"],
    );
    let state = countimo_server::AppState::new(pool.clone(), registry());

    async fn seed_quotation(pool: &PgPool, name: &str, item_row: &str, company: &str) {
        insert_source(
            pool,
            "doc_quotation",
            "party_name",
            name,
            company,
            "Pelanggan A",
            &[(
                "transaction_date",
                NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(),
            )],
            None,
            None,
        )
        .await;
        insert_source_item(
            pool,
            "doc_quotation_item",
            "Quotation",
            item_row,
            name,
            "ITEM-Q",
            2,
            Some(1500),
        )
        .await;
    }

    // 1. Clean source keeps mapping.
    let clean = format!("QUO-CLEAN-{suffix}");
    seed_quotation(&pool, &clean, &format!("QOI-CLEAN-{suffix}"), &company).await;
    let mapped = run_action(
        &state,
        &principal,
        "make_sales_order_from_quotation",
        &company,
        &clean,
    )
    .await;
    assert!(mapped["target_name"].is_string());

    // 2. Header discount is rejected.
    let header_discount = format!("QUO-HDISC-{suffix}");
    seed_quotation(
        &pool,
        &header_discount,
        &format!("QOI-HDISC-{suffix}"),
        &company,
    )
    .await;
    sqlx::query("UPDATE doc_quotation SET discount_amount = 50 WHERE name = $1")
        .bind(&header_discount)
        .execute(&pool)
        .await
        .unwrap();
    let err = map_document(
        &state,
        &principal,
        "make_sales_order_from_quotation",
        &MapperRequest {
            company: company.clone(),
            source_name: header_discount,
        },
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, countimo_server::ServerError::Validation(_)),
        "unexpected error: {err}"
    );
    assert!(
        err.to_string().contains("berdiskon"),
        "pesan diskon header harus jelas: {err}"
    );

    // 3. Item-level discount is rejected too.
    let line_discount = format!("QUO-LDISC-{suffix}");
    seed_quotation(
        &pool,
        &line_discount,
        &format!("QOI-LDISC-{suffix}"),
        &company,
    )
    .await;
    sqlx::query("UPDATE doc_quotation_item SET discount_percentage = 10 WHERE parent = $1")
        .bind(&line_discount)
        .execute(&pool)
        .await
        .unwrap();
    let err = map_document(
        &state,
        &principal,
        "make_sales_order_from_quotation",
        &MapperRequest {
            company: company.clone(),
            source_name: line_discount,
        },
    )
    .await
    .unwrap_err();
    assert!(
        err.to_string().contains("berdiskon"),
        "pesan diskon baris harus jelas: {err}"
    );
}

/// I4: mapping is a business transition, so a draft or cancelled source must not become a
/// target draft. Only a submitted source may be mapped.
#[tokio::test]
async fn mapper_rejects_draft_and_cancelled_sources() {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT Mapper Status {suffix}");
    let principal = principal(
        &company,
        suffix,
        UserTier::Tier0AdminServer,
        &["System Manager"],
    );
    let state = countimo_server::AppState::new(pool.clone(), registry());
    let quotation = format!("QUO-STATUS-{suffix}");
    insert_source(
        &pool,
        "doc_quotation",
        "party_name",
        &quotation,
        &company,
        "Pelanggan A",
        &[(
            "transaction_date",
            NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(),
        )],
        None,
        None,
    )
    .await;
    insert_source_item(
        &pool,
        "doc_quotation_item",
        "Quotation",
        &format!("QOI-STATUS-{suffix}"),
        &quotation,
        "ITEM-Q",
        1,
        Some(1500),
    )
    .await;

    let request = || MapperRequest {
        company: company.clone(),
        source_name: quotation.clone(),
    };

    sqlx::query("UPDATE doc_quotation SET docstatus = 0 WHERE name = $1")
        .bind(&quotation)
        .execute(&pool)
        .await
        .unwrap();
    let draft = map_document(
        &state,
        &principal,
        "make_sales_order_from_quotation",
        &request(),
    )
    .await
    .unwrap_err();
    assert!(
        draft.to_string().contains("draft"),
        "pesan status draft harus jelas: {draft}"
    );

    sqlx::query("UPDATE doc_quotation SET docstatus = 2 WHERE name = $1")
        .bind(&quotation)
        .execute(&pool)
        .await
        .unwrap();
    let cancelled = map_document(
        &state,
        &principal,
        "make_sales_order_from_quotation",
        &request(),
    )
    .await
    .unwrap_err();
    assert!(
        cancelled.to_string().contains("dibatalkan"),
        "pesan status batal harus jelas: {cancelled}"
    );

    sqlx::query("UPDATE doc_quotation SET docstatus = 1 WHERE name = $1")
        .bind(&quotation)
        .execute(&pool)
        .await
        .unwrap();
    let created = map_document(
        &state,
        &principal,
        "make_sales_order_from_quotation",
        &request(),
    )
    .await
    .unwrap();
    assert_eq!(created["items"], 1);
}

#[tokio::test]
async fn inclusive_and_on_net_total_taxes_recompute_without_double_counting_and_cross_company_discount_is_404()
 {
    let pool = setup_pool().await;
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company_a = format!("PT C2 A {suffix}");
    let company_b = format!("PT C2 B {suffix}");
    let principal_a = principal(
        &company_a,
        suffix,
        UserTier::Tier0AdminServer,
        &["System Manager"],
    );
    let principal_b = principal(
        &company_b,
        suffix + 1,
        UserTier::Tier3Staff,
        &["Sales User", "Accounts User"],
    );
    let state = countimo_server::AppState::new(pool.clone(), registry());

    // 1. Inclusive PPN 11% on Sales Order (qty=1, rate=111_000 -> net=100_000, tax=11_000, grand=111_000)
    let so_incl = format!("SO-INCL-{suffix}");
    insert_source(
        &pool,
        "doc_sales_order",
        "customer",
        &so_incl,
        &company_a,
        "Pelanggan Inklusif",
        &[(
            "delivery_date",
            NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
        )],
        Some("GUDANG-A"),
        Some(Decimal::from(111_000)),
    )
    .await;
    insert_source_item(
        &pool,
        "doc_sales_order_item",
        "Sales Order",
        &format!("SOI-INCL-{suffix}"),
        &so_incl,
        "ITEM-INCL",
        1,
        Some(111_000),
    )
    .await;
    sqlx::query(
        "INSERT INTO doc_sales_taxes_and_charges \
            (name, parent, parenttype, parentfield, idx, charge_type, account_head, description, \
             rate, tax_amount, total, included_in_print_rate) \
         VALUES ($1, $2, 'Sales Order', 'taxes', 1, 'On Net Total', '2104 - PPN', 'PPN 11% Inklusif', \
                 11, 11000, 111000, TRUE)",
    )
    .bind(format!("SOT-INCL-{suffix}"))
    .bind(&so_incl)
    .execute(&pool)
    .await
    .unwrap();

    let mapped_si = map_document(
        &state,
        &principal_a,
        "make_sales_invoice_from_sales_order",
        &MapperRequest {
            company: company_a.clone(),
            source_name: so_incl.clone(),
        },
    )
    .await
    .unwrap();
    let si_name = mapped_si["target_name"].as_str().unwrap();
    assert_eq!(
        mapped_si["net_total"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::from(100_000)
    );
    assert_eq!(
        mapped_si["total_taxes_and_charges"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::from(11_000)
    );
    assert_eq!(
        mapped_si["grand_total"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::from(111_000)
    );
    let (si_net, si_total, si_tax) = fetch_target_totals(&pool, "doc_sales_invoice", si_name).await;
    assert_eq!(si_net, Decimal::from(100_000));
    assert_eq!(si_total, Decimal::from(111_000));
    assert_eq!(si_tax, Decimal::from(11_000));

    // 2. PO -> PI with On Net Total Add 11% + Deduct 2% where source tax_amount is stale (0)
    let po_tax = format!("PO-TAX-{suffix}");
    insert_source(
        &pool,
        "doc_purchase_order",
        "supplier",
        &po_tax,
        &company_a,
        "Pemasok Pajak",
        &[(
            "transaction_date",
            NaiveDate::from_ymd_opt(2026, 6, 2).unwrap(),
        )],
        Some("GUDANG-A"),
        None,
    )
    .await;
    insert_source_item(
        &pool,
        "doc_purchase_order_item",
        "Purchase Order",
        &format!("POI-TAX-{suffix}"),
        &po_tax,
        "ITEM-PO-TAX",
        1,
        Some(100_000),
    )
    .await;
    sqlx::query(
        "INSERT INTO doc_purchase_taxes_and_charges \
            (name, parent, parenttype, parentfield, idx, charge_type, account_head, description, \
             rate, tax_amount, total, add_deduct_tax, included_in_print_rate) \
         VALUES \
            ($1, $3, 'Purchase Order', 'taxes', 1, 'On Net Total', '1108 - PPN Masukan', 'PPN 11%', 11, 0, 0, 'Add', FALSE), \
            ($2, $3, 'Purchase Order', 'taxes', 2, 'On Net Total', '2105 - PPh 23', 'PPh 2%', 2, 0, 0, 'Deduct', FALSE)",
    )
    .bind(format!("POT-1-{suffix}"))
    .bind(format!("POT-2-{suffix}"))
    .bind(&po_tax)
    .execute(&pool)
    .await
    .unwrap();

    let mapped_pi = map_document(
        &state,
        &principal_a,
        "make_purchase_invoice_from_purchase_order",
        &MapperRequest {
            company: company_a.clone(),
            source_name: po_tax,
        },
    )
    .await
    .unwrap();
    assert_eq!(
        mapped_pi["net_total"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::from(100_000)
    );
    assert_eq!(
        mapped_pi["total_taxes_and_charges"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::from(9_000)
    );
    assert_eq!(
        mapped_pi["grand_total"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::from(109_000)
    );

    // 3. I5a: Cross-company discounted source returns NotFound (404), never Validation (422) oracle
    sqlx::query("UPDATE doc_sales_order SET discount_amount = 5000 WHERE name = $1")
        .bind(&so_incl)
        .execute(&pool)
        .await
        .unwrap();
    let cross_err = map_document(
        &state,
        &principal_b,
        "make_sales_invoice_from_sales_order",
        &MapperRequest {
            company: company_b,
            source_name: so_incl,
        },
    )
    .await
    .unwrap_err();
    assert!(
        matches!(cross_err, countimo_server::ServerError::NotFound(_)),
        "sumber lintas company berdiskon wajib 404 NotFound, bukan oracle 422: {cross_err:?}"
    );
}
