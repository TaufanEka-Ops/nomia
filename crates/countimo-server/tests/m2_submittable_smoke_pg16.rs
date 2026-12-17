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
use countimo_metadata::{DoctypeSpec, EntityKind, MetadataRegistry};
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

async fn setup_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(16)
        .connect(&db_url)
        .await
        .expect("connect ke PostgreSQL 16 (pastikan countimo-pg16 menyala)");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");
    pool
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

/// Minimal draft payload. Core-set DocTypes get the fields/items their engine
/// needs; everything else gets only `company` when the DocType has that field.
fn payload_for(spec: &DoctypeSpec, company: &str, item: &str, warehouse: &str) -> Value {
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
        _ => {}
    }
    Value::Object(payload)
}

async fn run_one(
    app: &axum::Router,
    principal: &AuthPrincipal,
    company: &str,
    item: &str,
    warehouse: &str,
    spec: &DoctypeSpec,
) -> Outcome {
    let base = Outcome {
        module: spec.module.clone(),
        slug: spec.slug.clone(),
        status: Status::Unsupported,
        detail: String::new(),
    };
    let payload = payload_for(spec, company, item, warehouse);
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
    let pool = setup_pool().await;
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
        outcomes.push(run_one(&app, &principal, &company, &item, &warehouse, spec).await);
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
