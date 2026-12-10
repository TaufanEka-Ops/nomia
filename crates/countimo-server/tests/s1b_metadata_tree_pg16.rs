use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use countimo_metadata::MetadataRegistry;
use countimo_rbac::AuthStore;
use countimo_rbac::store::StoredUserPermission;
use countimo_types::{AiAccountPolicy, AuthPrincipal, UserTier};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> (PgPool, Arc<MetadataRegistry>, axum::Router) {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(16)
        .connect(&db_url)
        .await
        .expect("connect to PostgreSQL 16 (pastikan countimo-pg16 menyala)");

    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate!");

    let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir).expect("load specs/"));
    let app = countimo_server::build_app(pool.clone(), registry.clone());
    (pool, registry, app)
}

async fn send_req(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
    principal: Option<AuthPrincipal>,
    extra_headers: &[(&str, &str)],
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    for (k, v) in extra_headers {
        builder = builder.header(*k, *v);
    }
    let mut req = match body {
        Some(v) => builder.body(Body::from(v.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    if let Some(p) = principal {
        req.extensions_mut().insert(p);
    }
    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let json_val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, headers, json_val)
}

fn tier0_principal() -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "tier0-test".to_owned(),
        user_id: "Administrator".to_owned(),
        username: "Administrator".to_owned(),
        tier: UserTier::Tier0AdminServer,
        device_id: "srv-dev".to_owned(),
        session_id: "srv-sess".to_owned(),
        roles: vec!["Administrator".to_owned(), "System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![],
        ai_policy: AiAccountPolicy::default(),
    }
}

#[tokio::test]
async fn s1b2_migrations_create_760_physical_tables_826_manifest_and_rls() {
    let (pool, _, app) = setup_app().await;

    let doc_tables: i64 = sqlx::query(
        "SELECT COUNT(*) FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_name LIKE 'doc\\_%' ESCAPE '\\'",
    )
    .fetch_one(&pool)
    .await
    .unwrap()
    .get(0);
    assert_eq!(doc_tables, 760, "harus ada tepat 760 tabel fisik doc_*");

    let manifest_rows: i64 = sqlx::query("SELECT COUNT(*) FROM \"meta_doctype_manifest\"")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(manifest_rows, 826);

    for rls_tbl in [
        "doc_company",
        "doc_sales_invoice",
        "doc_communication",
        "doc_email_account",
    ] {
        let row = sqlx::query(
            "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = $1",
        )
        .bind(rls_tbl)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(
            row.get::<bool, _>("relrowsecurity"),
            "{rls_tbl} RLS enabled"
        );
        assert!(
            row.get::<bool, _>("relforcerowsecurity"),
            "{rls_tbl} FORCE RLS enabled"
        );
    }

    let (st, _, health) = send_req(&app, Method::GET, "/api/v0/health", None, None, &[]).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(health["doctypes"], 826);
    assert_eq!(health["physical_tables"], 760);
}

#[tokio::test]
async fn s1b2_boot_and_meta_doctype_support_etag_304_overlays_and_virtual_provider() {
    let (pool, _, app) = setup_app().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];

    let (st, _, boot_json) = send_req(
        &app,
        Method::GET,
        "/api/v1/boot",
        None,
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(boot_json["manifest"].as_array().unwrap().len(), 826);
    assert_eq!(boot_json["sidebars"].as_array().unwrap().len(), 24);
    assert_eq!(boot_json["workspaces"].as_array().unwrap().len(), 26);

    // ETag + 304 Not Modified
    let (st, headers, meta_json) = send_req(
        &app,
        Method::GET,
        "/api/v1/meta/doctypes/branch",
        None,
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(meta_json["slug"], "branch");
    let etag = headers
        .get(header::ETAG)
        .expect("ETag header")
        .to_str()
        .unwrap()
        .to_owned();

    let (st_304, _, _) = send_req(
        &app,
        Method::GET,
        "/api/v1/meta/doctypes/branch",
        None,
        Some(tier0_principal()),
        &[("if-none-match", &etag)],
    )
    .await;
    assert_eq!(st_304, StatusCode::NOT_MODIFIED);

    // Insert meta_custom_field overlay on Branch -> ETag must change and field appear
    let cf_name = format!("Branch-custom_code_{tag}");
    sqlx::query(
        r#"INSERT INTO "meta_custom_field" ("name", "dt", "fieldname", "fieldtype", "label_id", "options")
           VALUES ($1, 'Branch', $2, 'Data', 'Kode Cabang Kustom', '{}'::jsonb)"#,
    )
    .bind(&cf_name)
    .bind(format!("custom_code_{tag}"))
    .execute(&pool)
    .await
    .unwrap();

    let (st_after, headers_after, meta_after) = send_req(
        &app,
        Method::GET,
        "/api/v1/meta/doctypes/branch",
        None,
        Some(tier0_principal()),
        &[("if-none-match", &etag)],
    )
    .await;
    assert_eq!(st_after, StatusCode::OK);
    let new_etag = headers_after.get(header::ETAG).unwrap().to_str().unwrap();
    assert_ne!(new_etag, etag);
    assert!(
        meta_after
            .to_string()
            .contains(&format!("custom_code_{tag}"))
    );

    sqlx::query(r#"DELETE FROM "meta_custom_field" WHERE "name" = $1"#)
        .bind(&cf_name)
        .execute(&pool)
        .await
        .unwrap();

    // VirtualDocProvider
    let (st_v, _, rq_list) = send_req(
        &app,
        Method::GET,
        "/api/v1/docs/rq_worker",
        None,
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st_v, StatusCode::OK);
    assert!(!rq_list["items"].as_array().unwrap().is_empty());

    // Generic CRUD must never touch private sys_* auth tables
    let (st_priv, _, _) = send_req(
        &app,
        Method::GET,
        "/api/v1/docs/sys_auth_account",
        None,
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st_priv, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn s1b2_tree_engine_10_way_concurrent_insert_cycle_detection_and_rebuild() {
    let (pool, _, app) = setup_app().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let root_name = format!("Root-COA-{tag}");
    let company_name = format!("PT Pohon {tag}");

    let (st, _, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/trees/account/nodes",
        Some(json!({
            "name": root_name,
            "account_name": format!("Aset {tag}"),
            "company": company_name,
            "is_group": true,
            "root_type": "Asset"
        })),
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    // 10-way concurrent insert under root_name
    let mut handles = Vec::with_capacity(10);
    for i in 0..10 {
        let app_clone = app.clone();
        let root_clone = root_name.clone();
        let comp_clone = company_name.clone();
        let tag_clone = tag.to_owned();
        handles.push(tokio::spawn(async move {
            let child_name = format!("Child-{i:02}-{tag_clone}");
            send_req(
                &app_clone,
                Method::POST,
                "/api/v1/trees/account/nodes",
                Some(json!({
                    "name": child_name,
                    "account_name": format!("Kas {i:02} {tag_clone}"),
                    "company": comp_clone,
                    "parent_account": root_clone,
                    "is_group": false,
                    "root_type": "Asset"
                })),
                Some(tier0_principal()),
                &[],
            )
            .await
        }));
    }

    let mut child_names = Vec::with_capacity(10);
    for h in handles {
        let (cst, _, resp) = h.await.expect("join concurrent tree insert");
        assert_eq!(cst, StatusCode::CREATED, "concurrent insert failed: {resp}");
        child_names.push(resp["name"].as_str().unwrap().to_owned());
    }

    // Verify nested-set invariants on root + 10 children
    let root_row = sqlx::query("SELECT \"lft\", \"rgt\" FROM \"doc_account\" WHERE \"name\" = $1")
        .bind(&root_name)
        .fetch_one(&pool)
        .await
        .unwrap();
    let root_lft: i32 = root_row.get("lft");
    let root_rgt: i32 = root_row.get("rgt");
    assert_eq!(
        root_rgt - root_lft + 1,
        22,
        "root span must cover 11 nodes (22)"
    );

    let child_rows = sqlx::query(
        "SELECT \"name\", \"lft\", \"rgt\" FROM \"doc_account\" WHERE \"parent_account\" = $1",
    )
    .bind(&root_name)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(child_rows.len(), 10);
    let mut seen_coords = HashSet::new();
    for cr in &child_rows {
        let l: i32 = cr.get("lft");
        let r: i32 = cr.get("rgt");
        assert!(l > root_lft && r < root_rgt && r == l + 1);
        assert!(seen_coords.insert(l) && seen_coords.insert(r));
    }

    // Cycle detection: move root under one of its children -> must fail 422
    let (st_cycle, _, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/trees/account/move",
        Some(json!({
            "name": root_name,
            "new_parent": child_names[0],
        })),
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st_cycle, StatusCode::UNPROCESSABLE_ENTITY);

    // Cleanup
    sqlx::query("DELETE FROM \"doc_account\" WHERE \"company\" = $1")
        .bind(&company_name)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn s1b2_fetch_from_is_server_authoritative_and_resolves_intra_doc() {
    let (pool, _, app) = setup_app().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let real_customer_name = format!("PT Sumber Rejeki {tag}");

    let (st_c, _, created_cust) = send_req(
        &app,
        Method::POST,
        "/api/v1/docs/customer",
        Some(json!({
            "customer_name": real_customer_name,
            "customer_type": "Company"
        })),
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st_c, StatusCode::CREATED);
    let created_cust_name = created_cust["name"]
        .as_str()
        .expect("created customer name")
        .to_owned();
    assert!(
        created_cust_name.starts_with("CUST-") && !created_cust_name.contains("CUST-."),
        "expected clean CUST-YYYY-##### series name, got {created_cust_name}"
    );

    // 1a. Missing/RLS-denied link must NOT allow client-supplied SPOOFED value through on must_overwrite field
    let (st_missing, _, missing_prev) = send_req(
        &app,
        Method::POST,
        "/api/v1/meta/resolve-fetch",
        Some(json!({
            "doctype": "sales_invoice",
            "doc": {
                "customer": format!("Cust-Missing-{tag}"),
                "customer_name": "SPOOFED"
            }
        })),
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st_missing, StatusCode::OK);
    assert_eq!(missing_prev["doc"]["customer_name"], Value::Null);

    // 1b. UI preview /api/v1/meta/resolve-fetch overwrites SPOOFED with authoritative target value
    let (st_prev, _, prev) = send_req(
        &app,
        Method::POST,
        "/api/v1/meta/resolve-fetch",
        Some(json!({
            "doctype": "sales_invoice",
            "doc": {
                "customer": created_cust_name,
                "customer_name": "SPOOFED"
            }
        })),
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st_prev, StatusCode::OK);
    assert_eq!(prev["doc"]["customer_name"], real_customer_name);

    // 2. Intra-document rule without dots: Payment Schedule (`outstanding <- payment_amount`)
    let (st_ps, _, ps_prev) = send_req(
        &app,
        Method::POST,
        "/api/v1/meta/resolve-fetch",
        Some(json!({
            "doctype": "payment_schedule",
            "doc": {
                "payment_amount": "550000"
            }
        })),
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st_ps, StatusCode::OK);
    assert_eq!(ps_prev["doc"]["outstanding"], "550000");

    sqlx::query("DELETE FROM \"doc_customer\" WHERE \"name\" = $1")
        .bind(&created_cust_name)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn s1b2_tree_routes_enforce_rbac_and_user_permission_rls() {
    let (pool, registry, app) = setup_app().await;
    let state = countimo_server::AppState::new(pool.clone(), registry);
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let comp = format!("PT TreeRBAC {tag}");
    let wh_root = format!("WH-Root-{tag}");
    let wh_child = format!("WH-Child-{tag}");
    let wh_other = format!("WH-Other-{tag}");

    sqlx::query(
        "INSERT INTO \"doc_warehouse\" (\"name\", \"warehouse_name\", \"company\", \"parent_warehouse\", \"is_group\", \"lft\", \"rgt\")
         VALUES ($1, $1, $2, NULL, TRUE, 1, 4), ($3, $3, $2, $1, FALSE, 2, 3), ($4, $4, $2, NULL, FALSE, 5, 6)",
    )
    .bind(&wh_root)
    .bind(&comp)
    .bind(&wh_child)
    .bind(&wh_other)
    .execute(&pool)
    .await
    .unwrap();

    let auditor = AuthPrincipal {
        auth_account_id: format!("acc-aud-{tag}"),
        user_id: format!("aud_{tag}"),
        username: format!("aud_{tag}"),
        tier: UserTier::Tier4Auditor,
        device_id: "dev-aud".to_owned(),
        session_id: format!("sess-aud-{tag}"),
        roles: vec!["All".to_owned(), "Auditor".to_owned()],
        module_profile: None,
        allowed_companies: vec![comp.clone()],
        ai_policy: AiAccountPolicy::default(),
    };

    // Tier 4 Auditor CAN read /trees/account, MUST get 403 on /nodes, /move, /rebuild
    let (st_get, _, _) = send_req(
        &app,
        Method::GET,
        "/api/v1/trees/account",
        None,
        Some(auditor.clone()),
        &[],
    )
    .await;
    assert_eq!(st_get, StatusCode::OK);

    let (st_ins, _, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/trees/account/nodes",
        Some(json!({ "name": format!("Forbidden-{tag}"), "account_name": "X", "company": comp, "root_type": "Asset" })),
        Some(auditor.clone()),
        &[],
    )
    .await;
    assert_eq!(st_ins, StatusCode::FORBIDDEN);

    let (st_move, _, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/trees/warehouse/move",
        Some(json!({ "name": wh_child, "new_parent": wh_other })),
        Some(auditor.clone()),
        &[],
    )
    .await;
    assert_eq!(st_move, StatusCode::FORBIDDEN);

    let (st_reb_t4, _, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/trees/account/rebuild",
        None,
        Some(auditor),
        &[],
    )
    .await;
    assert_eq!(st_reb_t4, StatusCode::FORBIDDEN);

    // Tier 1 Admin Ops cannot run unscoped global rebuild (Tier 0 required)
    let tier1 = AuthPrincipal {
        auth_account_id: format!("acc-t1-{tag}"),
        user_id: format!("ops_{tag}"),
        username: format!("ops_{tag}"),
        tier: UserTier::Tier1AdminOps,
        device_id: "dev-t1".to_owned(),
        session_id: format!("sess-t1-{tag}"),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![comp.clone()],
        ai_policy: AiAccountPolicy::default(),
    };
    let (st_reb_t1, _, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/trees/account/rebuild",
        None,
        Some(tier1),
        &[],
    )
    .await;
    assert_eq!(st_reb_t1, StatusCode::FORBIDDEN);

    // Tier 0 CAN rebuild
    let (st_reb_t0, _, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/trees/account/rebuild",
        None,
        Some(tier0_principal()),
        &[],
    )
    .await;
    assert_eq!(st_reb_t0, StatusCode::OK);

    // User Permission subtree scoping on /trees/warehouse + /trees/warehouse/move
    let stock_mgr = AuthPrincipal {
        auth_account_id: format!("acc-sm-{tag}"),
        user_id: format!("sm_{tag}"),
        username: format!("sm_{tag}"),
        tier: UserTier::Tier2Head,
        device_id: "dev-sm".to_owned(),
        session_id: format!("sess-sm-{tag}"),
        roles: vec!["Stock Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec![comp.clone()],
        ai_policy: AiAccountPolicy::default(),
    };
    let up_id = Uuid::new_v4().to_string();
    state
        .auth_store
        .upsert_user_permission(StoredUserPermission {
            id: up_id.clone(),
            user_id: stock_mgr.user_id.clone(),
            allow_doctype: "Warehouse".to_owned(),
            for_value: wh_root.clone(),
            applicable_for: None,
            hide_descendants: false,
            is_default: false,
        })
        .await
        .unwrap();

    let (st_tree, _, tree_json) = send_req(
        &app,
        Method::GET,
        "/api/v1/trees/warehouse",
        None,
        Some(stock_mgr.clone()),
        &[],
    )
    .await;
    assert_eq!(st_tree, StatusCode::OK);
    let node_names: Vec<&str> = tree_json["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["name"].as_str())
        .collect();
    assert!(node_names.contains(&wh_root.as_str()));
    assert!(node_names.contains(&wh_child.as_str()));
    assert!(!node_names.contains(&wh_other.as_str()));

    let (st_move_out, _, _) = send_req(
        &app,
        Method::POST,
        "/api/v1/trees/warehouse/move",
        Some(json!({ "name": wh_other, "new_parent": wh_root })),
        Some(stock_mgr),
        &[],
    )
    .await;
    assert_eq!(st_move_out, StatusCode::FORBIDDEN);

    sqlx::query("DELETE FROM \"sys_rbac_user_permission\" WHERE \"id\" = $1::uuid")
        .bind(&up_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_warehouse\" WHERE \"company\" = $1")
        .bind(&comp)
        .execute(&pool)
        .await
        .unwrap();
}
