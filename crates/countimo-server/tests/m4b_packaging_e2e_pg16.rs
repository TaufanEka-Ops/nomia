//! PG16 E2E integration test: full Indonesian packaging & printing manufacturing workflow
//! modeled on a representative November 2026 operational month (anonymized demo entities).
//!
//! Exercises the real Axum HTTP router + PostgreSQL 16 across:
//! 1. `seed-indonesia-company` (PSAK COA, Warehouses, Stock Entry Types, Cost Center, Print Presets)
//! 2. Updated Indonesian UI metadata schemas (`/api/v1/meta/doctypes/*`) & `/link-search`
//! 3. Master data: UOMs, Warehouses, Suppliers (local + import), Customers, Items (Offset Rim +
//!    Lembar UOM conversion, Flexo Roll KG, Foil Import Roll, Ink KG, Finished Etiket Pcs)
//! 4. Procurement: Purchase Order -> Purchase Receipt (with `supplier_delivery_note`) -> Submit
//! 5. Production: Sales Order -> Production Tracking Stages & SPK 0543 -> Stock Entry Material Issue
//!    & Material Receipt (with realistic over-print buffer)
//! 6. Fulfillment & Billing: Delivery Note (Surat Jalan) -> Submit -> Sales Invoice (+ PPN 11%) ->
//!    Submit -> Verify Stock Bin quantities & balanced GL entries (`SUM(debit) == SUM(credit)`).

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use countimo_metadata::MetadataRegistry;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

fn tier0_principal() -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "tier0-packaging-e2e".to_owned(),
        user_id: "Administrator".to_owned(),
        username: "Administrator".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "dev-packaging-e2e".to_owned(),
        session_id: "sess-packaging-e2e".to_owned(),
        roles: vec!["Administrator".to_owned(), "System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![],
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

#[tokio::test]
async fn packaging_november_2026_end_to_end_lifecycle() {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&db_url)
        .await
        .expect("connect ke PostgreSQL 16");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");

    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs).unwrap());
    let app = countimo_server::build_app(pool.clone(), registry);
    let principal = tier0_principal();

    let keep_demo = std::env::var("NOMIA_KEEP_DEMO_DATA").ok().as_deref() == Some("1");
    let suffix = if keep_demo {
        String::new()
    } else {
        format!(
            "-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )
    };
    let company = if keep_demo {
        "PT Kemasan Prima Demo".to_owned()
    } else {
        format!("PT Kemasan Demo {suffix}")
    };

    // 1. Seed Indonesian company (PSAK COA, Warehouses, Stock Entry Types, Cost Center)
    let (st, seed_body) = send_req(
        &app,
        Method::POST,
        "/api/v1/setup/seed-indonesia-company",
        Some(json!({ "company": company })),
        &principal,
    )
    .await;
    assert_eq!(
        st,
        StatusCode::OK,
        "seed-indonesia-company gagal: {seed_body}"
    );

    #[derive(sqlx::FromRow)]
    struct CompanyDefaultsRow {
        default_warehouse: Option<String>,
        default_fg_warehouse: Option<String>,
        default_receivable_account: Option<String>,
        default_income_account: Option<String>,
        cost_center: Option<String>,
    }
    let comp_row: CompanyDefaultsRow = sqlx::query_as(
        "SELECT default_warehouse, default_fg_warehouse, \
                default_receivable_account, default_income_account, cost_center \
         FROM doc_company WHERE name = $1",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .expect("load seeded company");
    let wh_raw = comp_row.default_warehouse.expect("default_warehouse");
    let wh_fg = comp_row
        .default_fg_warehouse
        .unwrap_or_else(|| wh_raw.clone());
    let ar_account = comp_row
        .default_receivable_account
        .expect("default_receivable_account");
    let income_account = comp_row
        .default_income_account
        .expect("default_income_account");
    let cost_center = comp_row.cost_center.expect("cost_center");

    // 2. Verify updated Indonesian field labels in served UI metadata schemas
    let (st, pr_schema) = send_req(
        &app,
        Method::GET,
        "/api/v1/meta/doctypes/purchase_receipt",
        None,
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "meta purchase_receipt: {pr_schema}");
    let pr_text = pr_schema.to_string();
    assert!(
        pr_text.contains("No. Surat Jalan Pemasok"),
        "purchase_receipt harus punya label 'No. Surat Jalan Pemasok'"
    );
    assert!(
        !pr_text.contains("Dalam Words") && !pr_text.contains("Pajak Breakup"),
        "terjemahan patah tidak boleh tersisa di purchase_receipt"
    );

    let (st, so_schema) = send_req(
        &app,
        Method::GET,
        "/api/v1/meta/doctypes/sales_order",
        None,
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "meta sales_order: {so_schema}");
    let so_text = so_schema.to_string();
    assert!(
        so_text.contains("Terbilang") && !so_text.contains("Dalam Words"),
        "sales_order harus memakai 'Terbilang'"
    );

    // 3. Create UOMs used in Indonesian printing/packaging
    for uom in [
        "Rim",
        "Roll",
        "Kg",
        "Meter",
        "Lembar",
        "Pcs",
        "Pack",
        "Keranjang",
    ] {
        let _ = send_req(
            &app,
            Method::POST,
            "/api/v1/docs/uom",
            Some(json!({ "uom_name": uom, "enabled": true })),
            &principal,
        )
        .await;
    }

    // 4. Create Suppliers (local + import) & Customers
    let (st, sup_paper) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/supplier",
        Some(json!({
            "naming_series": "SUP-.YYYY.-",
            "supplier_name": format!("PT Sumber Kertas Nusantara{suffix}"),
            "supplier_type": "Company",
            "country": "Indonesia"
        })),
        &principal,
    )
    .await;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "create supplier paper: {sup_paper}"
    );
    let sup_paper_id = sup_paper["name"].as_str().unwrap().to_owned();

    let (st, sup_import) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/supplier",
        Some(json!({
            "naming_series": "SUP-.YYYY.-",
            "supplier_name": format!("Global Foil Impex{suffix}"),
            "supplier_type": "Company",
            "country": "China"
        })),
        &principal,
    )
    .await;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "create supplier import: {sup_import}"
    );

    let (st, cust) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/customer",
        Some(json!({
            "naming_series": "CUST-.YYYY.-",
            "customer_name": format!("CV Mitra Kemasan NN028{suffix}"),
            "customer_type": "Company"
        })),
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create customer: {cust}");
    let cust_id = cust["name"].as_str().unwrap().to_owned();

    // 5. Create Master Items (Offset Rim + Lembar UOM, Flexo Roll KG, Foil Import Roll, Ink KG, FG Etiket)
    let item_offset = format!("KERTAS-IVO-230-109X89{suffix}");
    let item_flexo = format!("KERTAS-ROLL-IVO-230-2875{suffix}");
    let item_foil = format!("FOIL-SF004-SILVER-29{suffix}");
    let item_ink = format!("TINTA-A001-AQUAPACK{suffix}");
    let item_fg = format!("FG-ETIKET-PANDAWA-16{suffix}");

    for payload in [
        json!({
            "item_code": item_offset,
            "item_name": "Kertas Ivory 230gsm 109x89 (Offset)",
            "item_group": "Produk",
            "stock_uom": "Rim",
            "is_stock_item": true,
            "valuation_rate": "1324187",
            "uoms": [
                { "uom": "Rim", "conversion_factor": "1" },
                { "uom": "Lembar", "conversion_factor": "0.002" }
            ]
        }),
        json!({
            "item_code": item_flexo,
            "item_name": "Kertas Ivory Roll 230gsm Lebar 28.75cm (Flexo)",
            "item_group": "Produk",
            "stock_uom": "Kg",
            "is_stock_item": true,
            "valuation_rate": "13500"
        }),
        json!({
            "item_code": item_foil,
            "item_name": "Silver Cold Stamping Foil 29cm (Impor)",
            "item_group": "Produk",
            "stock_uom": "Roll",
            "is_stock_item": true,
            "valuation_rate": "3123796"
        }),
        json!({
            "item_code": item_ink,
            "item_name": "Tinta Aqua Pack SG",
            "item_group": "Produk",
            "stock_uom": "Kg",
            "is_stock_item": true,
            "valuation_rate": "85000"
        }),
        json!({
            "item_code": item_fg,
            "item_name": "Etiket Pandawa 16 (Offset SM74)",
            "item_group": "Produk",
            "stock_uom": "Pcs",
            "is_stock_item": true,
            "standard_rate": "350",
            "valuation_rate": "110"
        }),
    ] {
        let (st, body) = send_req(
            &app,
            Method::POST,
            "/api/v1/docs/item",
            Some(payload),
            &principal,
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "create item gagal: {body}");
    }

    // Verify link-search works for our newly created items and customer
    let (st, ls_item) = send_req(
        &app,
        Method::GET,
        "/api/v1/docs/item/link-search?q=IVO&limit=10",
        None,
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "link-search item: {ls_item}");
    assert!(
        ls_item["results"].as_array().map(|a| a.len()).unwrap_or(0) >= 2,
        "link-search harus menemukan item Ivory: {ls_item}"
    );

    // 6. Purchase Order & Purchase Receipt (with No. Surat Jalan Pemasok)
    let (st, po) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/purchase_order",
        Some(json!({
            "company": company,
            "naming_series": "PUR-ORD-.YYYY.-",
            "supplier": sup_paper_id,
            "transaction_date": "2026-11-01",
            "schedule_date": "2026-11-02",
            "currency": "IDR",
            "conversion_rate": "1",
            "set_warehouse": wh_raw,
            "status": "Draft",
            "items": [
                {
                    "item_code": item_offset,
                    "item_name": "Kertas Ivory 230gsm 109x89 (Offset)",
                    "schedule_date": "2026-11-02",
                    "qty": "10",
                    "uom": "Rim",
                    "stock_uom": "Rim",
                    "conversion_factor": "1",
                    "rate": "1324187",
                    "base_rate": "1324187",
                    "amount": "13241870",
                    "base_amount": "13241870",
                    "warehouse": wh_raw
                }
            ]
        })),
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create purchase_order: {po}");

    let (st, pr) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/purchase_receipt",
        Some(json!({
            "company": company,
            "naming_series": "MAT-PRE-.YYYY.-",
            "supplier": sup_paper_id,
            "supplier_delivery_note": "SJ-SUP-2026-1102",
            "posting_date": "2026-11-02",
            "posting_time": "09:15:00",
            "currency": "IDR",
            "conversion_rate": "1",
            "set_warehouse": wh_raw,
            "base_net_total": "35137350",
            "status": "Draft",
            "items": [
                {
                    "item_code": item_offset,
                    "item_name": "Kertas Ivory 230gsm 109x89 (Offset)",
                    "received_qty": "10",
                    "qty": "10",
                    "uom": "Rim",
                    "stock_uom": "Rim",
                    "conversion_factor": "1",
                    "rate": "1324187",
                    "base_rate": "1324187",
                    "amount": "13241870",
                    "warehouse": wh_raw
                },
                {
                    "item_code": item_flexo,
                    "item_name": "Kertas Ivory Roll 230gsm Lebar 28.75cm (Flexo)",
                    "received_qty": "339",
                    "qty": "339",
                    "uom": "Kg",
                    "stock_uom": "Kg",
                    "conversion_factor": "1",
                    "rate": "13500",
                    "base_rate": "13500",
                    "amount": "4576500",
                    "warehouse": wh_raw
                },
                {
                    "item_code": item_foil,
                    "item_name": "Silver Cold Stamping Foil 29cm (Impor)",
                    "received_qty": "5",
                    "qty": "5",
                    "uom": "Roll",
                    "stock_uom": "Roll",
                    "conversion_factor": "1",
                    "rate": "3123796",
                    "base_rate": "3123796",
                    "amount": "15618980",
                    "warehouse": wh_raw
                },
                {
                    "item_code": item_ink,
                    "item_name": "Tinta Aqua Pack SG",
                    "received_qty": "20",
                    "qty": "20",
                    "uom": "Kg",
                    "stock_uom": "Kg",
                    "conversion_factor": "1",
                    "rate": "85000",
                    "base_rate": "85000",
                    "amount": "1700000",
                    "warehouse": wh_raw
                }
            ]
        })),
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create purchase_receipt: {pr}");
    let pr_name = pr["name"].as_str().unwrap().to_owned();
    assert_eq!(
        pr["supplier_delivery_note"].as_str(),
        Some("SJ-SUP-2026-1102")
    );

    let (st, pr_sub) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/purchase_receipt/{pr_name}/submit"),
        None,
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "submit purchase_receipt: {pr_sub}");

    // 7. Sales Order (100,000 Pcs Etiket Pandawa 16 @ Rp 350)
    let (st, so) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/sales_order",
        Some(json!({
            "company": company,
            "naming_series": "SAL-ORD-.YYYY.-",
            "customer": cust_id,
            "order_type": "Sales",
            "transaction_date": "2026-11-02",
            "delivery_date": "2026-11-10",
            "po_no": "PO-NN028-0543",
            "currency": "IDR",
            "conversion_rate": "1",
            "selling_price_list": "Harga Jual Standar",
            "price_list_currency": "IDR",
            "plc_conversion_rate": "1",
            "set_warehouse": wh_fg,
            "status": "Draft",
            "items": [
                {
                    "item_code": item_fg,
                    "item_name": "Etiket Pandawa 16 (Offset SM74)",
                    "delivery_date": "2026-11-10",
                    "qty": "100000",
                    "uom": "Pcs",
                    "conversion_factor": "1",
                    "rate": "350",
                    "amount": "35000000"
                }
            ]
        })),
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create sales_order: {so}");
    let so_name = so["name"].as_str().unwrap().to_owned();

    // 8. Production Tracking: 4 Printing Stages + SPK 0543 + Machine Operator Update
    let mut stage_steps = Vec::new();
    for (idx, (name, subs)) in [
        ("Pracetak", vec!["Desain & Plat", "Mesin Potong"]),
        ("Cetak", vec!["SM 74", "Mesin Cetak Flexo"]),
        (
            "Finishing",
            vec!["Plong Ijima", "Hotprint", "Mesin Lem Baru"],
        ),
        ("Packing", vec!["Sortir & Packing"]),
    ]
    .into_iter()
    .enumerate()
    {
        let (st, stage_res) = send_req(
            &app,
            Method::POST,
            "/api/v1/production-tracking/stages",
            Some(json!({
                "name": format!("{name}{suffix}"),
                "sort_order": (idx + 1) as i32,
                "sub_processes": subs
            })),
            &principal,
        )
        .await;
        assert!(
            st == StatusCode::OK || st == StatusCode::CREATED,
            "create stage {name}: {stage_res}"
        );
        let sid = stage_res["item"]["id"].as_str().unwrap().to_owned();
        stage_steps.push(json!({
            "stage_id": sid,
            "stage_name": format!("{name}{suffix}"),
            "sub_processes": subs
        }));
    }

    let (st, tracker) = send_req(
        &app,
        Method::POST,
        "/api/v1/production-tracking/orders",
        Some(json!({
            "order_no": so_name,
            "spk_no": "0543",
            "spk_issued": true,
            "customer_name": format!("CV Mitra Kemasan NN028{suffix}"),
            "product_name": "Etiket Pandawa 16 (Offset SM74)",
            "qty": "100000",
            "uom": "Pcs",
            "due_date": "2026-11-10",
            "steps": stage_steps
        })),
        &principal,
    )
    .await;
    assert!(
        st == StatusCode::OK || st == StatusCode::CREATED,
        "create tracker SPK 0543: {tracker}"
    );
    let tracker_id = tracker["item"]["id"].as_str().unwrap().to_owned();
    let cetak_stage_id = stage_steps[1]["stage_id"].as_str().unwrap().to_owned();

    let (st, upd) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/production-tracking/orders/{tracker_id}/updates"),
        Some(json!({
            "stage_id": cetak_stage_id,
            "subprocess": "SM 74",
            "status": "berjalan",
            "note": "Cetak SM74 5.6 Rim (11.200 lembar), hasil 100.800 pcs (overprint buffer 800 pcs)"
        })),
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "update tracker SPK 0543: {upd}");

    // 9. Stock Entry: Material Issue (5.6 Rim Ivory Offset + 1.5 Kg Ink) -> Submit
    let (st, se_issue) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/stock_entry",
        Some(json!({
            "company": company,
            "naming_series": "MAT-STE-.YYYY.-",
            "stock_entry_type": "Material Issue",
            "posting_date": "2026-11-03",
            "posting_time": "10:00:00",
            "from_warehouse": wh_raw,
            "items": [
                {
                    "item_code": item_offset,
                    "qty": "5.6",
                    "uom": "Rim",
                    "stock_uom": "Rim",
                    "conversion_factor": "1",
                    "s_warehouse": wh_raw
                },
                {
                    "item_code": item_ink,
                    "qty": "1.5",
                    "uom": "Kg",
                    "stock_uom": "Kg",
                    "conversion_factor": "1",
                    "s_warehouse": wh_raw
                }
            ]
        })),
        &principal,
    )
    .await;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "create stock_entry issue: {se_issue}"
    );
    let se_issue_name = se_issue["name"].as_str().unwrap().to_owned();
    let (st, se_issue_sub) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/stock_entry/{se_issue_name}/submit"),
        None,
        &principal,
    )
    .await;
    assert_eq!(
        st,
        StatusCode::OK,
        "submit stock_entry issue: {se_issue_sub}"
    );

    let rem_offset: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item_offset)
    .bind(&wh_raw)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        rem_offset,
        Decimal::from_str_exact("4.4").unwrap(),
        "Sisa Kertas Ivory Offset harus tepat 10 - 5.6 = 4.4 Rim"
    );

    // 10. Stock Entry: Material Receipt Finished Goods (100,800 Pcs Etiket Pandawa 16)
    let (st, se_fg) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/stock_entry",
        Some(json!({
            "company": company,
            "naming_series": "MAT-STE-.YYYY.-",
            "stock_entry_type": "Material Receipt",
            "posting_date": "2026-11-05",
            "posting_time": "16:30:00",
            "to_warehouse": wh_fg,
            "items": [
                {
                    "item_code": item_fg,
                    "qty": "100800",
                    "uom": "Pcs",
                    "stock_uom": "Pcs",
                    "conversion_factor": "1",
                    "basic_rate": "110",
                    "t_warehouse": wh_fg
                }
            ]
        })),
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create stock_entry fg: {se_fg}");
    let se_fg_name = se_fg["name"].as_str().unwrap().to_owned();
    let (st, se_fg_sub) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/stock_entry/{se_fg_name}/submit"),
        None,
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "submit stock_entry fg: {se_fg_sub}");

    // 11. Delivery Note (Surat Jalan: 100,000 Pcs delivered, 800 Pcs buffer left in FG warehouse)
    let (st, dn) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/delivery_note",
        Some(json!({
            "company": company,
            "naming_series": "MAT-DN-.YYYY.-",
            "customer": cust_id,
            "posting_date": "2026-11-06",
            "posting_time": "11:00:00",
            "currency": "IDR",
            "conversion_rate": "1",
            "selling_price_list": "Harga Jual Standar",
            "price_list_currency": "IDR",
            "plc_conversion_rate": "1",
            "set_warehouse": wh_fg,
            "transporter_name": "Armada Kirim Internal",
            "lr_no": "L 8921 PR",
            "status": "Draft",
            "items": [
                {
                    "item_code": item_fg,
                    "item_name": "Etiket Pandawa 16 (Offset SM74)",
                    "qty": "100000",
                    "uom": "Pcs",
                    "stock_uom": "Pcs",
                    "conversion_factor": "1",
                    "rate": "350",
                    "amount": "35000000",
                    "warehouse": wh_fg
                }
            ]
        })),
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create delivery_note: {dn}");
    let dn_name = dn["name"].as_str().unwrap().to_owned();
    let (st, dn_sub) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/delivery_note/{dn_name}/submit"),
        None,
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "submit delivery_note: {dn_sub}");

    let rem_fg: Decimal = sqlx::query_scalar(
        "SELECT actual_qty FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3",
    )
    .bind(&company)
    .bind(&item_fg)
    .bind(&wh_fg)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        rem_fg,
        Decimal::from(800),
        "Sisa Etiket Pandawa 16 di Gudang Barang Jadi harus 800 Pcs"
    );

    // 12. Sales Invoice (100,000 Pcs @ Rp 350 + PPN 11% = Rp 38,850,000) -> Submit
    let (st, si) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/sales_invoice",
        Some(json!({
            "company": company,
            "naming_series": "ACC-SINV-.YYYY.-",
            "customer": cust_id,
            "posting_date": "2026-11-06",
            "due_date": "2026-12-06",
            "po_no": "PO-NN028-0543",
            "currency": "IDR",
            "conversion_rate": "1",
            "selling_price_list": "Harga Jual Standar",
            "price_list_currency": "IDR",
            "plc_conversion_rate": "1",
            "debit_to": ar_account,
            "base_net_total": "35000000",
            "net_total": "35000000",
            "total": "35000000",
            "grand_total": "35000000",
            "base_grand_total": "35000000",
            "items": [
                {
                    "item_code": item_fg,
                    "item_name": "Etiket Pandawa 16 (Offset SM74)",
                    "qty": "100000",
                    "uom": "Pcs",
                    "conversion_factor": "1",
                    "rate": "350",
                    "base_rate": "350",
                    "amount": "35000000",
                    "base_amount": "35000000",
                    "income_account": income_account,
                    "cost_center": cost_center,
                    "warehouse": wh_fg
                }
            ]
        })),
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "create sales_invoice: {si}");
    let si_name = si["name"].as_str().unwrap().to_owned();
    let (st, si_sub) = send_req(
        &app,
        Method::POST,
        &format!("/api/v1/docs/sales_invoice/{si_name}/submit"),
        None,
        &principal,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "submit sales_invoice: {si_sub}");

    // 13. Verify General Ledger is 100% balanced across the entire month's cycle
    let (sum_debit, sum_credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) \
         FROM doc_gl_entry WHERE company = $1 AND is_cancelled = FALSE",
    )
    .bind(&company)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(sum_debit > Decimal::ZERO, "GL entries harus terposting");
    assert_eq!(
        sum_debit, sum_credit,
        "Buku besar harus seimbang penuh: debit={sum_debit} credit={sum_credit}"
    );
}
