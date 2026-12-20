//! PG16 integration: smoke coverage for the 61 Fase 2 Submittable DocTypes (Task P5).
//!
//! For every submittable DocType in the Fase 2 modules we attempt a minimal draft
//! create over the real HTTP router. If the draft is created we attempt submit and
//! then cancel. Each DocType ends with an honest status:
//!
//! * `ok`            – create -> submit -> cancel all succeeded,
//! * `needs_payload` – rejected for a missing/domain-specific required field or item,
//! * `needs_seed`    – accepted the draft but needs referenced master data/stock,
//! * `unsupported`   – the generic lifecycle endpoint has no engine for the DocType.
//!
//! The test also asserts the module breakdown that derives the list
//! (Setup 1, Accounts 27, Stock 15, Manufacturing 8, Buying 4, Selling 4, Indonesia 2)
//! and that the named core set really completes create -> submit -> cancel.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::NaiveDate;
use countimo_metadata::{DoctypeSpec, EntityKind, FieldType, MetadataRegistry};
use countimo_server::AppState;
use countimo_server::lifecycle::DocumentLifecycleEngine;
use countimo_server::setup_routes::seed_company;
use countimo_stock::{PurchaseReceiptVoucher, StockMovementLine, StockVoucherInput};
use countimo_types::{AiAccountPolicy, AuthPrincipal, Money, UserTier};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
use serde_json::{Map, Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

/// Fase 2 modules as stated in `docs/09-Matriks-Paritas-dan-Ketertelusuran.md`.
const PHASE2_MODULES: &[&str] = &[
    "Accounts",
    "Buying",
    "ERPNext Indonesia Localisation",
    "Manufacturing",
    "Selling",
    "Setup",
    "Stock",
];

/// Expected Submittable count per module (sums to 61).
const EXPECTED_PER_MODULE: &[(&str, usize)] = &[
    ("Accounts", 27),
    ("Buying", 4),
    ("ERPNext Indonesia Localisation", 2),
    ("Manufacturing", 8),
    ("Selling", 4),
    ("Setup", 1),
    ("Stock", 15),
];

/// DocTypes that must genuinely complete create -> submit -> cancel.
/// These are the stock vouchers the generic lifecycle endpoint is wired for and
/// whose master data we seed below.
const CORE_SET: &[&str] = &[
    "delivery_note",
    "purchase_receipt",
    "stock_entry",
    "stock_reconciliation",
    "landed_cost_voucher",
    "journal_entry",
    "payment_entry",
    "sales_invoice",
    "purchase_invoice",
    "period_closing_voucher",
    "pos_invoice",
    "work_order",
    "job_card",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Ok,
    NeedsPayload,
    NeedsSeed,
    Unsupported,
    /// A 5xx or otherwise unexpected failure: never allowed.
    Unexpected,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::NeedsPayload => "needs_payload",
            Self::NeedsSeed => "needs_seed",
            Self::Unsupported => "unsupported",
            Self::Unexpected => "unexpected",
        }
    }
}

#[derive(Debug)]
struct Outcome {
    module: String,
    slug: String,
    status: Status,
    detail: String,
}

fn replace_db_name(url: &str, new_db: &str) -> String {
    let (base, _) = url.rsplit_once('/').expect("url has database path");
    format!("{base}/{new_db}")
}

async fn setup_scratch_pool() -> (PgPool, PgPool, String) {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&db_url)
        .await
        .expect("connect ke database admin PostgreSQL 16");
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let scratch_db = format!("countimo_smoke_{suffix}");
    sqlx::query(&format!("CREATE DATABASE \"{scratch_db}\""))
        .execute(&admin_pool)
        .await
        .expect("create scratch database");
    let pool = PgPoolOptions::new()
        .max_connections(16)
        .connect(&replace_db_name(&db_url, &scratch_db))
        .await
        .expect("connect ke scratch database PostgreSQL 16");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    (pool, admin_pool, scratch_db)
}

fn tier0_principal(company: &str) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "tier0-p5".to_owned(),
        user_id: "Administrator".to_owned(),
        username: "Administrator".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "srv-p5".to_owned(),
        session_id: "srv-p5-session".to_owned(),
        roles: vec!["Administrator".to_owned(), "System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![company.to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

async fn send_req(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
    principal: &AuthPrincipal,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    let mut req = match body {
        Some(v) => builder.body(Body::from(v.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    req.extensions_mut().insert(principal.clone());
    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let json_val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json_val)
}

fn error_message(body: &Value) -> String {
    body.get("error")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| body.to_string())
}

/// Maps an HTTP failure to an allowed gap category. Anything not explicitly
/// recognised is `Unexpected`, so an authorization/routing/conflict bug can
/// never be silently relabelled as an allowed gap.
fn classify(status: StatusCode, message: &str) -> Status {
    if status.is_server_error() {
        return Status::Unexpected;
    }
    // Explicit required-field / validation messages.
    if message.contains("kolom wajib")
        || message.contains("belum diisi")
        || message.contains("wajib diisi")
        || message.contains("minimal satu item")
        || message.contains("harus memiliki")
    {
        return Status::NeedsPayload;
    }
    // Explicit "no engine wired for this DocType" messages.
    if message.contains("bukan dokumen stok")
        || message.contains("tidak didukung")
        || message.contains("baca-saja")
        || message.contains("Virtual")
    {
        return Status::Unsupported;
    }
    // Explicit missing-reference / stock-shortage phrases only.
    if message.contains("tidak mencukupi")
        || message.contains("tidak ditemukan")
        || message.contains("gudang tidak")
        || message.contains("warehouse tidak")
        || message.contains("akun tidak")
    {
        return Status::NeedsSeed;
    }
    Status::Unexpected
}

fn has_field(spec: &DoctypeSpec, name: &str) -> bool {
    spec.fields.iter().any(|f| f.fieldname == name)
}

/// Domain payloads for wired engine DocTypes plus a typed fallback that fills
/// remaining required scalar fields so create -> submit -> cancel can be tested
/// for every non-posting Submittable DocType.
#[allow(clippy::too_many_arguments)]
fn payload_for(
    spec: &DoctypeSpec,
    company: &str,
    item: &str,
    warehouse: &str,
    bom_no: &str,
    fg_item: &str,
    seed_work_order: &str,
    workstation: &str,
    seed_pr_item: &str,
) -> Value {
    let account = |base: &str| format!("{company} - {base}");
    let mut payload = Map::new();
    if has_field(spec, "company") {
        payload.insert("company".to_owned(), json!(company));
    }
    match spec.slug.as_str() {
        "purchase_receipt" => {
            payload.insert("supplier".to_owned(), json!("SUP-P5"));
            payload.insert("currency".to_owned(), json!("IDR"));
            payload.insert("conversion_rate".to_owned(), json!(1));
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert(
                "items".to_owned(),
                json!([{ "item_code": item, "qty": 2, "rate": 100, "warehouse": warehouse }]),
            );
        }
        "delivery_note" => {
            payload.insert("customer".to_owned(), json!("CUST-P5"));
            payload.insert("currency".to_owned(), json!("IDR"));
            payload.insert("conversion_rate".to_owned(), json!(1));
            payload.insert("selling_price_list".to_owned(), json!("Standard Selling"));
            payload.insert("plc_conversion_rate".to_owned(), json!(1));
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert(
                "items".to_owned(),
                json!([{ "item_code": item, "qty": 1, "rate": 100, "warehouse": warehouse }]),
            );
        }
        "stock_entry" => {
            payload.insert("stock_entry_type".to_owned(), json!("Material Receipt"));
            payload.insert("purpose".to_owned(), json!("Material Receipt"));
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert(
                "items".to_owned(),
                json!([{ "item_code": item, "qty": 3, "basic_rate": 100, "t_warehouse": warehouse }]),
            );
        }
        "stock_reconciliation" => {
            payload.insert("purpose".to_owned(), json!("Opening Stock"));
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert(
                "items".to_owned(),
                json!([{ "item_code": item, "qty": 5, "valuation_rate": 100, "warehouse": warehouse }]),
            );
        }
        "landed_cost_voucher" => {
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert("distribute_charges_based_on".to_owned(), json!("Amount"));
            payload.insert(
                "items".to_owned(),
                json!([{
                    "item_code": item,
                    "qty": 1,
                    "amount": 10,
                    "purchase_receipt_item": seed_pr_item
                }]),
            );
        }
        "sales_invoice" => {
            payload.insert("customer".to_owned(), json!("CUST-P5"));
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert("currency".to_owned(), json!("IDR"));
            payload.insert("conversion_rate".to_owned(), json!(1));
            payload.insert("selling_price_list".to_owned(), json!("Standard Selling"));
            payload.insert("plc_conversion_rate".to_owned(), json!(1));
            payload.insert("debit_to".to_owned(), json!(account("Piutang Usaha")));
            payload.insert("update_stock".to_owned(), json!(false));
            payload.insert(
                "items".to_owned(),
                json!([{
                    "item_code": item,
                    "item_name": "Item P5",
                    "uom": "Unit",
                    "conversion_factor": 1,
                    "qty": 1,
                    "rate": 100,
                    "amount": 100,
                    "income_account": account("Pendapatan Penjualan"),
                    "warehouse": warehouse
                }]),
            );
        }
        "purchase_invoice" => {
            payload.insert("supplier".to_owned(), json!("SUP-P5"));
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert("currency".to_owned(), json!("IDR"));
            payload.insert("conversion_rate".to_owned(), json!(1));
            payload.insert("credit_to".to_owned(), json!(account("Hutang Usaha")));
            payload.insert("update_stock".to_owned(), json!(false));
            payload.insert(
                "items".to_owned(),
                json!([{
                    "item_code": item,
                    "item_name": "Item P5",
                    "uom": "Unit",
                    "conversion_factor": 1,
                    "qty": 1,
                    "rate": 100,
                    "amount": 100,
                    "expense_account": account("Beban Operasional"),
                    "warehouse": warehouse
                }]),
            );
        }
        "journal_entry" => {
            payload.insert("voucher_type".to_owned(), json!("Journal Entry"));
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert("user_remark".to_owned(), json!("Smoke jurnal"));
            payload.insert(
                "accounts".to_owned(),
                json!([
                    {
                        "account": account("Beban Operasional"),
                        "debit_in_account_currency": 10,
                        "credit_in_account_currency": 0,
                        "exchange_rate": 1
                    },
                    {
                        "account": account("Kas"),
                        "debit_in_account_currency": 0,
                        "credit_in_account_currency": 10,
                        "exchange_rate": 1
                    }
                ]),
            );
        }
        "payment_entry" => {
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert("payment_type".to_owned(), json!("Receive"));
            payload.insert("paid_from".to_owned(), json!(account("Piutang Usaha")));
            payload.insert("paid_to".to_owned(), json!(account("Bank")));
            payload.insert("paid_amount".to_owned(), json!(50));
            payload.insert("received_amount".to_owned(), json!(50));
            payload.insert("source_exchange_rate".to_owned(), json!(1));
            payload.insert("target_exchange_rate".to_owned(), json!(1));
            payload.insert("paid_from_account_currency".to_owned(), json!("IDR"));
            payload.insert("paid_to_account_currency".to_owned(), json!("IDR"));
            payload.insert("base_paid_amount".to_owned(), json!(50));
            payload.insert("base_received_amount".to_owned(), json!(50));
            payload.insert("party_type".to_owned(), json!("Customer"));
            payload.insert("party".to_owned(), json!("CUST-P5"));
        }
        "period_closing_voucher" => {
            payload.insert("transaction_date".to_owned(), json!("2026-12-12"));
            payload.insert("fiscal_year".to_owned(), json!("2026"));
            payload.insert("period_start_date".to_owned(), json!("2026-12-01"));
            payload.insert("period_end_date".to_owned(), json!("2026-12-12"));
            payload.insert(
                "closing_account_head".to_owned(),
                json!(account("Laba Ditahan")),
            );
            payload.insert("remarks".to_owned(), json!("Tutup buku smoke"));
        }
        "pos_invoice" => {
            payload.insert("customer".to_owned(), json!("Pelanggan Umum"));
            payload.insert("customer_name".to_owned(), json!("Pelanggan Umum"));
            payload.insert("posting_date".to_owned(), json!("2026-12-12"));
            payload.insert("currency".to_owned(), json!("IDR"));
            payload.insert("conversion_rate".to_owned(), json!(1));
            payload.insert("selling_price_list".to_owned(), json!("Standard Selling"));
            payload.insert("plc_conversion_rate".to_owned(), json!(1));
            payload.insert("debit_to".to_owned(), json!(account("Piutang Usaha")));
            payload.insert("update_stock".to_owned(), json!(false));
            payload.insert(
                "items".to_owned(),
                json!([{
                    "item_code": item,
                    "item_name": "Item P5",
                    "uom": "Unit",
                    "conversion_factor": 1,
                    "qty": 1,
                    "rate": 100,
                    "amount": 100,
                    "stock_qty": 1,
                    "income_account": account("Pendapatan Penjualan"),
                    "warehouse": warehouse
                }]),
            );
            payload.insert(
                "payments".to_owned(),
                json!([{
                    "mode_of_payment": "Tunai",
                    "account": account("Kas"),
                    "amount": 100
                }]),
            );
        }
        "work_order" => {
            payload.insert("production_item".to_owned(), json!(fg_item));
            payload.insert("bom_no".to_owned(), json!(bom_no));
            payload.insert("qty".to_owned(), json!(1));
            payload.insert("produced_qty".to_owned(), json!(0));
            payload.insert("source_warehouse".to_owned(), json!(warehouse));
            payload.insert("wip_warehouse".to_owned(), json!(warehouse));
            payload.insert("fg_warehouse".to_owned(), json!(warehouse));
        }
        "job_card" => {
            payload.insert("work_order".to_owned(), json!(seed_work_order));
            payload.insert("operation".to_owned(), json!("Assembly"));
            payload.insert("workstation".to_owned(), json!(workstation));
            payload.insert("for_quantity".to_owned(), json!(1));
            payload.insert("total_completed_qty".to_owned(), json!(1));
            payload.insert("process_loss_qty".to_owned(), json!(0));
            payload.insert("total_time_in_mins".to_owned(), json!(30));
            payload.insert("hour_rate".to_owned(), json!(100));
        }
        "repost_item_valuation" => {
            payload.insert("based_on".to_owned(), json!("Transaction"));
            payload.insert("voucher_type".to_owned(), json!("Purchase Receipt"));
            payload.insert(
                "voucher_no".to_owned(),
                json!(format!("PR-SEED-{item}-{warehouse}")),
            );
            payload.insert("item_code".to_owned(), json!(item));
            payload.insert("warehouse".to_owned(), json!(warehouse));
        }
        _ => {}
    }
    for field in &spec.fields {
        if payload.contains_key(&field.fieldname)
            || !field.reqd
            || field.read_only
            || field.hidden
            || field.is_virtual
            || field.fieldtype.is_layout_only()
            || field.fieldtype.is_child_table()
            || field.fieldname == "naming_series"
            || field.default_value.is_some()
            || field.mandatory_depends_on.is_some()
        {
            continue;
        }
        let value = match field.fieldtype {
            FieldType::Date => json!("2026-12-12"),
            FieldType::Datetime => json!("2026-12-12T08:00:00Z"),
            FieldType::Time => json!("08:00:00"),
            FieldType::Check => json!(false),
            FieldType::Int => json!(1),
            FieldType::Currency | FieldType::Float | FieldType::Percent => json!(1),
            FieldType::Select => json!(
                field
                    .options
                    .select_options
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "Draft".to_owned())
            ),
            _ => json!("P5"),
        };
        payload.insert(field.fieldname.clone(), value);
    }
    Value::Object(payload)
}

#[allow(clippy::too_many_arguments)]
async fn run_one(
    app: &axum::Router,
    principal: &AuthPrincipal,
    company: &str,
    item: &str,
    warehouse: &str,
    bom_no: &str,
    fg_item: &str,
    seed_work_order: &str,
    workstation: &str,
    seed_pr_item: &str,
    spec: &DoctypeSpec,
) -> Outcome {
    let base = Outcome {
        module: spec.module.clone(),
        slug: spec.slug.clone(),
        status: Status::Unsupported,
        detail: String::new(),
    };
    let payload = payload_for(
        spec,
        company,
        item,
        warehouse,
        bom_no,
        fg_item,
        seed_work_order,
        workstation,
        seed_pr_item,
    );
    let (st, body) = send_req(
        app,
        Method::POST,
        &format!("/api/v1/docs/{}", spec.slug),
        Some(payload),
        principal,
    )
    .await;
    if !st.is_success() {
        let msg = error_message(&body);
        return Outcome {
            status: classify(st, &msg),
            detail: format!("create {st}: {msg}"),
            ..base
        };
    }
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .expect("created document must carry a name")
        .to_owned();

    let (st_submit, body_submit) = send_req(
        app,
        Method::POST,
        &format!("/api/v1/docs/{}/{name}/submit", spec.slug),
        None,
        principal,
    )
    .await;
    if !st_submit.is_success() {
        let msg = error_message(&body_submit);
        return Outcome {
            status: classify(st_submit, &msg),
            detail: format!("draft '{name}' dibuat; submit {st_submit}: {msg}"),
            ..base
        };
    }

    let (st_cancel, body_cancel) = send_req(
        app,
        Method::POST,
        &format!("/api/v1/docs/{}/{name}/cancel", spec.slug),
        None,
        principal,
    )
    .await;
    if !st_cancel.is_success() {
        let msg = error_message(&body_cancel);
        return Outcome {
            status: classify(st_cancel, &msg),
            detail: format!("'{name}' submitted; cancel {st_cancel}: {msg}"),
            ..base
        };
    }

    Outcome {
        status: Status::Ok,
        detail: format!("'{name}' created -> submitted -> cancelled"),
        ..base
    }
}

#[tokio::test]
async fn m2_phase2_submittables_smoke_create_submit_cancel() {
    let (pool, admin_pool, scratch_db) = setup_scratch_pool().await;
    let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir).expect("load specs"));
    let state = AppState::new(pool.clone(), Arc::clone(&registry));
    let app = countimo_server::build_app(pool.clone(), Arc::clone(&registry));
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let company = format!("PT P5 Smoke {suffix}");
    let principal = tier0_principal(&company);
    let item = format!("ITEM-P5-{suffix}");
    let warehouse = format!("WH-P5-{suffix}");
    seed_company(&state, &principal, &company)
        .await
        .expect("seed company");

    let bom_no = format!("BOM-P5-{suffix}");
    let fg_item = format!("FG-P5-{suffix}");
    let seed_work_order = format!("WO-SEED-P5-{suffix}");
    let workstation = format!("WS-P5-{suffix}");
    sqlx::query(
        "INSERT INTO doc_bom (name, company, item, quantity, is_active, docstatus) \
         VALUES ($1, $2, $3, 1, TRUE, 1)",
    )
    .bind(&bom_no)
    .bind(&company)
    .bind(&fg_item)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_bom_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, \
             source_warehouse, include_item_in_manufacturing) \
         VALUES ($1, $2, 'BOM', 'items', 1, $3, 1, 100, $4, TRUE)",
    )
    .bind(format!("{bom_no}-ITEM-1"))
    .bind(&bom_no)
    .bind(&item)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO doc_workstation (name, hour_rate, docstatus) VALUES ($1, 100, 0)")
        .bind(&workstation)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO doc_work_order \
            (name, company, production_item, bom_no, qty, produced_qty, source_warehouse, \
             wip_warehouse, fg_warehouse, status, docstatus) \
         VALUES ($1, $2, $3, $4, 5, 0, $5, $5, $5, 'Submitted', 1)",
    )
    .bind(&seed_work_order)
    .bind(&company)
    .bind(&fg_item)
    .bind(&bom_no)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();

    // Seed warehouse + Purchase Receipt row matching the seeded SLE for fetches.
    sqlx::query(
        "INSERT INTO doc_warehouse (name, warehouse_name, company, lft, rgt, is_group) \
         VALUES ($1, $1, $2, 0, 0, FALSE) ON CONFLICT (name) DO NOTHING",
    )
    .bind(&warehouse)
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();
    let seed_pr_name = format!("PR-SEED-{item}-{warehouse}");
    let seed_pr_item = format!("{seed_pr_name}-1");
    sqlx::query(
        "INSERT INTO doc_purchase_receipt \
            (name, company, supplier, posting_date, set_warehouse, docstatus) \
         VALUES ($1, $2, 'SUP-P5', '2026-12-12', $3, 1)",
    )
    .bind(&seed_pr_name)
    .bind(&company)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO doc_purchase_receipt_item \
            (name, parent, parenttype, parentfield, idx, item_code, qty, rate, warehouse) \
         VALUES ($1, $2, 'Purchase Receipt', 'items', 1, $3, 1, 100, $4)",
    )
    .bind(&seed_pr_item)
    .bind(&seed_pr_name)
    .bind(&item)
    .bind(&warehouse)
    .execute(&pool)
    .await
    .unwrap();

    // Seed stock so Delivery Note has something to deliver.
    let engine = DocumentLifecycleEngine::new(pool.clone());
    let mut seed_line = StockMovementLine::new(&item, Decimal::from(10));
    seed_line.target_warehouse = Some(warehouse.clone());
    seed_line.incoming_rate = Money::new(Decimal::from(100));
    engine
        .submit_stock(
            &principal,
            &company,
            &StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
                voucher_no: format!("PR-SEED-{suffix}"),
                posting_date: NaiveDate::from_ymd_opt(2026, 12, 12).unwrap(),
                lines: vec![seed_line],
            }),
        )
        .await
        .expect("seed stock for delivery note");

    // Seed one submitted P&L Journal Entry so Period Closing Voucher has a balance to close.
    let account = |base: &str| format!("{company} - {base}");
    let seed_je_payload = json!({
        "company": company,
        "voucher_type": "Journal Entry",
        "posting_date": "2026-12-12",
        "user_remark": "Seed laba rugi smoke",
        "accounts": [
            {
                "account": account("Beban Operasional"),
                "debit_in_account_currency": 50,
                "credit_in_account_currency": 0,
                "exchange_rate": 1
            },
            {
                "account": account("Kas"),
                "debit_in_account_currency": 0,
                "credit_in_account_currency": 50,
                "exchange_rate": 1
            }
        ]
    });
    let (st_seed, body_seed) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/journal_entry",
        Some(seed_je_payload),
        &principal,
    )
    .await;
    assert!(st_seed.is_success(), "seed JE create gagal: {body_seed}");
    let seed_je_name = body_seed["name"].as_str().unwrap().to_owned();
    let (st_seed_sub, body_seed_sub) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/journal_entry/{seed_je_name}/submit"),
        None,
        &principal,
    )
    .await;
    assert!(
        st_seed_sub.is_success(),
        "seed JE submit gagal: {body_seed_sub}"
    );

    // Derive the Submittable list from the generated specs.
    let mut submittables: Vec<&DoctypeSpec> = registry
        .doctypes()
        .filter(|d| {
            d.kind == EntityKind::Submittable && PHASE2_MODULES.contains(&d.module.as_str())
        })
        .collect();
    submittables.sort_by(|a, b| (&a.module, &a.slug).cmp(&(&b.module, &b.slug)));

    let mut per_module: BTreeMap<&str, usize> = BTreeMap::new();
    for spec in &submittables {
        *per_module.entry(spec.module.as_str()).or_default() += 1;
    }

    let mut outcomes = Vec::with_capacity(submittables.len());
    for spec in &submittables {
        outcomes.push(
            run_one(
                &app,
                &principal,
                &company,
                &item,
                &warehouse,
                &bom_no,
                &fg_item,
                &seed_work_order,
                &workstation,
                &seed_pr_item,
                spec,
            )
            .await,
        );
    }

    println!("\n=== P5 Submittable smoke status ===");
    for o in &outcomes {
        println!(
            "{:<12} {:<42} {:<14} {}",
            o.module,
            o.slug,
            format!("{:?}", o.status),
            o.detail
        );
    }
    let mut by_status: BTreeMap<&str, usize> = BTreeMap::new();
    for o in &outcomes {
        *by_status.entry(o.status.label()).or_default() += 1;
    }
    println!(
        "=== ringkasan: total {} | ok {} | needs_payload {} | needs_seed {} | unsupported {} ===",
        outcomes.len(),
        by_status.get("ok").copied().unwrap_or(0),
        by_status.get("needs_payload").copied().unwrap_or(0),
        by_status.get("needs_seed").copied().unwrap_or(0),
        by_status.get("unsupported").copied().unwrap_or(0),
    );

    // 1. The derived list is exactly the documented 61 with the documented breakdown.
    assert_eq!(submittables.len(), 61, "Fase 2 Submittable harus tepat 61");
    for (module, expected) in EXPECTED_PER_MODULE {
        assert_eq!(
            per_module.get(module).copied().unwrap_or(0),
            *expected,
            "jumlah Submittable untuk modul {module}"
        );
    }

    // 2. Every failure is in an allowed category; no 5xx / panic.
    for o in &outcomes {
        assert_ne!(
            o.status,
            Status::Unexpected,
            "{} gagal tak terduga: {}",
            o.slug,
            o.detail
        );
    }

    // 3. The named core set genuinely completes create -> submit -> cancel.
    for slug in CORE_SET {
        let outcome = outcomes
            .iter()
            .find(|o| o.slug == *slug)
            .unwrap_or_else(|| panic!("core set DocType '{slug}' tidak ada di daftar"));
        assert_eq!(
            outcome.status,
            Status::Ok,
            "core set '{slug}' harus create->submit->cancel: {}",
            outcome.detail
        );
    }

    // Scratch database holds every seeded document; drop it so the shared DB stays clean.
    drop(engine);
    drop(app);
    drop(state);
    pool.close().await;
    sqlx::query(&format!(
        "DROP DATABASE IF EXISTS \"{scratch_db}\" WITH (FORCE)"
    ))
    .execute(&admin_pool)
    .await
    .expect("drop scratch database");
}

#[cfg(test)]
mod classifier_tests {
    use super::*;

    #[test]
    fn unmatched_errors_are_unexpected_and_seed_matching_is_narrow() {
        // Authorization / conflict / routing bugs must never become an allowed gap.
        assert_eq!(
            classify(
                StatusCode::FORBIDDEN,
                "akses ditolak: peran tidak berwenang"
            ),
            Status::Unexpected
        );
        assert_eq!(
            classify(StatusCode::CONFLICT, "konflik data: dokumen sudah disubmit"),
            Status::Unexpected
        );
        assert_eq!(
            classify(StatusCode::INTERNAL_SERVER_ERROR, "kesalahan basis data"),
            Status::Unexpected
        );
        // A bare "gudang"/"stok"/"akun" mention is not enough for NeedsSeed.
        assert_eq!(
            classify(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validasi gagal: gudang tidak ditemukan"
            ),
            Status::NeedsSeed
        );
        assert_eq!(
            classify(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validasi gagal: gudang XYZ"
            ),
            Status::Unexpected
        );
        // Explicit required-field and stock-shortage messages still classify.
        assert_eq!(
            classify(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validasi gagal: kolom wajib 'X' (x) belum diisi"
            ),
            Status::NeedsPayload
        );
        assert_eq!(
            classify(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validasi gagal: stok tidak mencukupi"
            ),
            Status::NeedsSeed
        );
    }
}
