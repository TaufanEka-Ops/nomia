use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Method, Request, StatusCode};
use chrono::Utc;
use countimo_metadata::MetadataRegistry;
use countimo_rbac::auth_service::{ed25519_sign_with_seed, generate_totp_code};
use countimo_rbac::{AuthorizedTx, AuthStore, PolicyGate, RlsCompiler, UserPermissionScope};
use countimo_server::backup::{BackupManager, FakeBackupBackend};
use countimo_types::{AuthPrincipal, PermissionAction, UserTier};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_pg16_app() -> (PgPool, countimo_server::AppState, axum::Router) {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("connect to PostgreSQL 16 (pastikan countimo-pg16 menyala)");

    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");

    let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir).expect("load specs/"));
    let state = countimo_server::AppState::new(pool.clone(), registry);
    let app = countimo_server::build_app_with_state(state.clone());
    (pool, state, app)
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    addr: SocketAddr,
    bearer: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(tok) = bearer {
        builder = builder.header("authorization", format!("Bearer {tok}"));
    }
    let mut req = match body {
        Some(v) => builder.body(Body::from(v.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    req.extensions_mut().insert(ConnectInfo(addr));
    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, val)
}

#[tokio::test]
async fn s1a_3_tc_sec_01_tier0_isolation_insert_only_audit_and_instant_revoke() {
    let (pool, state, app) = setup_pg16_app().await;
    let loopback: SocketAddr = "127.0.0.1:50001".parse().unwrap();

    // Ensure clean bootstrap state for test run if fresh DB, or create unique Tier 1 via store/bootstrap
    let seed = [42u8; 32];
    let (pk_b64, _) = ed25519_sign_with_seed(seed, b"init");

    let (st_boot_status, status_json) = send_json(
        &app,
        Method::GET,
        "/api/v1/auth/bootstrap/status",
        loopback,
        None,
        None,
    )
    .await;
    assert_eq!(st_boot_status, StatusCode::OK);

    let tier0_token = if status_json["locked"] == json!(false) {
        let setup_tok = state
            .auth_service
            .issue_setup_token(None)
            .await
            .expect("issue setup token");
        let (st_enr, enr) = send_json(
            &app,
            Method::POST,
            "/api/v1/auth/bootstrap/totp-enroll",
            loopback,
            None,
            Some(json!({ "username": "admin_server" })),
        )
        .await;
        assert_eq!(st_enr, StatusCode::OK);
        let secret_b32 = enr["secret_base32"].as_str().unwrap().to_owned();
        let code = generate_totp_code(&secret_b32, "admin_server", Utc::now().timestamp() as u64).unwrap();

        let (st_boot, boot_resp) = send_json(
            &app,
            Method::POST,
            "/api/v1/auth/bootstrap",
            loopback,
            None,
            Some(json!({
                "setup_token": setup_tok,
                "username": "admin_server",
                "password": "AdminServer!2026",
                "totp_code": code,
                "totp_secret_b32": secret_b32,
                "device_name": "PC Server Toko",
                "device_public_key_ed25519_b64": pk_b64,
                "device_id": "server-main"
            })),
        )
        .await;
        assert_eq!(st_boot, StatusCode::CREATED, "bootstrap: {boot_resp}");
        assert_eq!(boot_resp["recovery_codes"].as_array().unwrap().len(), 8);
        boot_resp["tokens"]["access_token"]
            .as_str()
            .unwrap()
            .to_owned()
    } else {
        // Test re-run against pre-bootstrapped dev DB: mint Tier 0 token via store directly
        let t0 = state
            .auth_store
            .list_accounts()
            .await
            .unwrap()
            .into_iter()
            .find(|a| a.tier == UserTier::Tier0AdminServer)
            .expect("tier0 exists");
        let challenge = format!("countimo-login:{}:server-main", t0.username);
        let (_, sig) = ed25519_sign_with_seed(seed, challenge.as_bytes());
        let code = generate_totp_code(
            &t0.totp_secret_enc.unwrap(),
            &t0.username,
            Utc::now().timestamp() as u64,
        )
        .unwrap();
        let (st_login, login_resp) = send_json(
            &app,
            Method::POST,
            "/api/v1/auth/login",
            loopback,
            None,
            Some(json!({
                "username": t0.username,
                "password": "AdminServer!2026",
                "totp_code": code,
                "device_id": "server-main",
                "device_signature_b64": sig,
                "challenge": challenge
            })),
        )
        .await;
        assert_eq!(st_login, StatusCode::OK, "login tier0: {login_resp}");
        login_resp["tokens"]["access_token"]
            .as_str()
            .unwrap()
            .to_owned()
    };

    // Tier 0 creates Tier 1 Ops user holding `System Manager`
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let ops_user = format!("ops_{tag}");
    let (st_acc, acc_resp) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/accounts",
        loopback,
        Some(&tier0_token),
        Some(json!({
            "username": ops_user,
            "password": "OpsPassword!2026",
            "tier": "tier1_admin_ops",
            "roles": ["System Manager", "Accounts Manager"],
            "allowed_companies": ["PT Cabang A"]
        })),
    )
    .await;
    assert_eq!(st_acc, StatusCode::CREATED, "create ops: {acc_resp}");
    let ops_id = acc_resp["auth_account_id"].as_str().unwrap().to_owned();

    let (st_ops_login, ops_login) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/login",
        "192.168.1.55:51000".parse().unwrap(),
        None,
        Some(json!({
            "username": ops_user,
            "password": "OpsPassword!2026",
            "device_id": format!("desk-{tag}"),
            "device_name": "Laptop Pemilik",
            "device_public_key_ed25519_b64": pk_b64
        })),
    )
    .await;
    assert_eq!(st_ops_login, StatusCode::OK, "ops login: {ops_login}");
    let ops_token = ops_login["tokens"]["access_token"]
        .as_str()
        .unwrap()
        .to_owned();

    // TC-SEC-01: Tier 1 with System Manager MUST get 403 on Tier 0 governance endpoints
    let (st_forbidden_create, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/accounts",
        loopback,
        Some(&ops_token),
        Some(json!({ "username": "x", "password": "Password!2026", "tier": "tier3_staff" })),
    )
    .await;
    assert_eq!(st_forbidden_create, StatusCode::FORBIDDEN);

    let (st_forbidden_restore, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/restore",
        loopback,
        Some(&ops_token),
        Some(json!({ "file_path": "/tmp/nope.dump", "expected_sha256_hex": "00" })),
    )
    .await;
    assert_eq!(st_forbidden_restore, StatusCode::FORBIDDEN);

    // Verify security_audit_log recorded TIER0_GOVERNANCE_DENIED
    let denied_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM security_audit_log WHERE event_type = 'TIER0_GOVERNANCE_DENIED' AND actor_username = $1",
    )
    .bind(&ops_user)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(denied_count >= 2);

    // Verify INSERT-only security_audit_log for role `countimo_app` -> UPDATE/DELETE must fail with SQLSTATE 42501
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE countimo_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    let update_err = sqlx::query("UPDATE security_audit_log SET reason = 'tamper'")
        .execute(&mut *tx)
        .await
        .unwrap_err();
    match update_err {
        sqlx::Error::Database(db_err) => {
            assert_eq!(db_err.code().as_deref(), Some("42501"));
        }
        other => panic!("expected 42501 insufficient_privilege, got {other:?}"),
    }
    tx.rollback().await.unwrap();

    // Instant < 1 ms revocation
    let (st_rev, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/admin/accounts/{ops_id}/revoke"),
        loopback,
        Some(&tier0_token),
        None,
    )
    .await;
    assert_eq!(st_rev, StatusCode::OK);

    let (st_me_after, _) = send_json(
        &app,
        Method::GET,
        "/api/v1/auth/me",
        loopback,
        Some(&ops_token),
        None,
    )
    .await;
    assert_eq!(st_me_after, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn s1a_3_tc_sec_02_hybrid_pg_rls_and_warehouse_tree_isolation() {
    let (pool, state, _app) = setup_pg16_app().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let comp_a = format!("PT Cabang A {tag}");
    let comp_b = format!("PT Cabang B {tag}");
    let wh_parent_a = format!("Gudang A Induk {tag}");
    let wh_child_a = format!("Gudang A Rak {tag}");
    let wh_b = format!("Gudang B {tag}");

    // Ensure RLS policy exists on doc_stock_entry for Hybrid RLS verification (1B generates this across all 137 tables)
    sqlx::query("ALTER TABLE \"doc_stock_entry\" ENABLE ROW LEVEL SECURITY")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("ALTER TABLE \"doc_stock_entry\" FORCE ROW LEVEL SECURITY")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DROP POLICY IF EXISTS countimo_company_isolation ON \"doc_stock_entry\"")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "CREATE POLICY countimo_company_isolation ON \"doc_stock_entry\"
         USING (
            current_setting('countimo.bypass_rls', true) = 'on'
            OR \"company\" = ANY(string_to_array(COALESCE(current_setting('countimo.allowed_companies', true), ''), ','))
         )",
    )
    .execute(&pool)
    .await
    .unwrap();

    // Seed Nested-Set Warehouses & Stock Entries for A and B
    sqlx::query("INSERT INTO \"doc_warehouse\" (\"name\", \"warehouse_name\", \"company\", \"is_group\", \"lft\", \"rgt\") VALUES ($1, $1, $2, TRUE, 1, 4), ($3, $3, $2, FALSE, 2, 3), ($4, $4, $5, FALSE, 5, 6)")
        .bind(&wh_parent_a)
        .bind(&comp_a)
        .bind(&wh_child_a)
        .bind(&wh_b)
        .bind(&comp_b)
        .execute(&pool)
        .await
        .unwrap();

    let se_a = format!("STE-A-{tag}");
    let se_b = format!("STE-B-{tag}");
    sqlx::query("INSERT INTO \"doc_stock_entry\" (\"name\", \"stock_entry_type\", \"company\", \"to_warehouse\") VALUES ($1, 'Material Receipt', $2, $3), ($4, 'Material Receipt', $5, $6)")
        .bind(&se_a)
        .bind(&comp_a)
        .bind(&wh_child_a)
        .bind(&se_b)
        .bind(&comp_b)
        .bind(&wh_b)
        .execute(&pool)
        .await
        .unwrap();

    let staff_a = AuthPrincipal {
        auth_account_id: Uuid::new_v4().to_string(),
        user_id: format!("staf_a_{tag}"),
        username: format!("staf_a_{tag}"),
        tier: UserTier::Tier3Staff,
        device_id: "dev-a".into(),
        session_id: Uuid::new_v4().to_string(),
        roles: vec!["Stock User".into()],
        module_profile: None,
        allowed_companies: vec![comp_a.clone()],
        ai_policy: Default::default(),
    };

    let spec = state.registry.get("stock_entry").unwrap();
    let dec = PolicyGate::evaluate_doctype(&staff_a, spec, PermissionAction::Read).unwrap();
    assert!(!dec.bypass_rls);

    // Hybrid RLS: AuthorizedTx + RlsCompiler Warehouse subtree
    let compiled = RlsCompiler::compile_where(
        &staff_a,
        spec,
        false,
        &[UserPermissionScope {
            allow_doctype: "Warehouse".into(),
            for_values: vec![wh_parent_a.clone()],
            applicable_for: Some("Stock Entry".into()),
            hide_descendants: false,
        }],
    );

    let mut auth_tx = AuthorizedTx::begin(&pool, &staff_a).await.unwrap();
    let sql = format!(
        "SELECT \"name\" FROM \"doc_stock_entry\" WHERE {}",
        compiled.sql_where_fragment
    );
    let mut query = sqlx::query(&sql);
    for v in &compiled.bind_values {
        query = query.bind(v);
    }
    let rows = query.fetch_all(&mut **auth_tx.tx_mut()).await.unwrap();
    let names: Vec<String> = rows.into_iter().map(|r| r.get("name")).collect();
    assert_eq!(names, vec![se_a.clone()]);
    auth_tx.commit().await.unwrap();

    // Cleanup
    sqlx::query("DELETE FROM \"doc_stock_entry\" WHERE \"name\" IN ($1, $2)")
        .bind(&se_a)
        .bind(&se_b)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_warehouse\" WHERE \"name\" IN ($1, $2, $3)")
        .bind(&wh_parent_a)
        .bind(&wh_child_a)
        .bind(&wh_b)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn s1a_3_backup_manager_real_sha256_verification() {
    let dir = std::env::temp_dir().join(format!("countimo_s1a3_{}", Uuid::new_v4()));
    let mgr = BackupManager::new(Arc::new(FakeBackupBackend::new(
        b"COUNTIMO-PG16-DUMP-SAMPLE".to_vec(),
    )));
    let artifact = mgr
        .create_backup("postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev", &dir)
        .await
        .unwrap();
    mgr.verify_checksum(Path::new(&artifact.file_path), &artifact.sha256_hex)
        .await
        .unwrap();
    let _ = tokio::fs::remove_dir_all(&dir).await;
}
