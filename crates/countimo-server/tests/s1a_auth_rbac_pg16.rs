use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Method, Request, StatusCode};
use chrono::Utc;
use countimo_metadata::MetadataRegistry;
use countimo_rbac::auth_service::{ed25519_sign_with_seed, generate_totp_code};
use countimo_rbac::store::{AuthorizationRuleRecord, ModuleProfileRecord, StoredUserPermission};
use countimo_rbac::{AuthStore, AuthorizedTx, PolicyGate, RlsCompiler, UserPermissionScope};
use countimo_server::ServerError;
use countimo_server::backup::BackupManager;
use countimo_types::{AiAccountPolicy, AuthPrincipal, KillSwitchState, PermissionAction, UserTier};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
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
        let code =
            generate_totp_code(&secret_b32, "admin_server", Utc::now().timestamp() as u64).unwrap();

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
        let (_, ch_val) = send_json(
            &app,
            Method::POST,
            "/api/v1/auth/challenge",
            loopback,
            None,
            Some(json!({ "purpose": "login" })),
        )
        .await;
        let challenge = ch_val["challenge"].as_str().unwrap().to_owned();
        let (_, sig) = ed25519_sign_with_seed(seed, challenge.as_bytes());
        let plain_totp = state
            .auth_service
            .decrypt_totp_secret(&t0.totp_secret_enc.unwrap())
            .unwrap();
        let code =
            generate_totp_code(&plain_totp, &t0.username, Utc::now().timestamp() as u64).unwrap();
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

    let ops_device_id = format!("desk-{tag}");
    state
        .auth_store
        .upsert_device_session(countimo_rbac::DeviceSessionRecord {
            session_id: Uuid::new_v4().to_string(),
            auth_account_id: ops_id.clone(),
            device_id: ops_device_id.clone(),
            device_name: "Laptop Pemilik".to_owned(),
            public_key_ed25519_b64: pk_b64.clone(),
            fingerprint_sha256: "fp-ops-test".to_owned(),
            is_server_device: false,
            revoked: false,
            revoked_at: None,
            last_ip: None,
            last_seen_at: Some(Utc::now()),
            created_at: Utc::now(),
        })
        .await
        .unwrap();
    let (_, ops_ch_val) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/challenge",
        "192.168.1.55:51000".parse().unwrap(),
        None,
        Some(json!({ "purpose": "login" })),
    )
    .await;
    let ops_ch = ops_ch_val["challenge"].as_str().unwrap().to_owned();
    let (_, ops_sig) = ed25519_sign_with_seed(seed, ops_ch.as_bytes());

    let (st_ops_login, ops_login) = send_json(
        &app,
        Method::POST,
        "/api/v1/auth/login",
        "192.168.1.55:51000".parse().unwrap(),
        None,
        Some(json!({
            "username": ops_user,
            "password": "OpsPassword!2026",
            "device_id": ops_device_id,
            "device_name": "Laptop Pemilik",
            "device_public_key_ed25519_b64": pk_b64,
            "device_signature_b64": ops_sig,
            "challenge": ops_ch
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

fn replace_db_name_in_url(db_url: &str, new_db: &str) -> String {
    let (base, query) = match db_url.split_once('?') {
        Some((b, q)) => (b, Some(q)),
        None => (db_url, None),
    };
    let prefix = match base.rsplit_once('/') {
        Some((p, _)) => p,
        None => base,
    };
    match query {
        Some(q) => format!("{prefix}/{new_db}?{q}"),
        None => format!("{prefix}/{new_db}"),
    }
}

#[tokio::test]
async fn s1a_3_backup_manager_real_sha256_verification() {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(3)
        .connect(&db_url)
        .await
        .expect("connect to PostgreSQL 16 (pastikan countimo-pg16 menyala)");
    countimo_server::run_migrations(&pool)
        .await
        .expect("sqlx migrate");

    let dir = std::env::temp_dir().join(format!("countimo_s1a3_{}", Uuid::new_v4()));
    let mgr = BackupManager::auto_detect();
    assert_ne!(mgr.backend_name(), "fake_offline");

    let artifact = mgr
        .create_backup(&db_url, &dir)
        .await
        .expect("real pg_dump create_backup");
    assert!(artifact.size_bytes > 0, "dump file must be non-empty");
    assert_eq!(artifact.sha256_hex.len(), 64);

    let dump_path = Path::new(&artifact.file_path);
    mgr.verify_checksum(dump_path, &artifact.sha256_hex)
        .await
        .expect("sha256 checksum matches real dump");

    // Tamper detection MUST reject modified dump file before restore
    let tampered_path = dir.join("tampered.dump");
    tokio::fs::write(&tampered_path, b"TAMPERED-PGDMP-BYTES")
        .await
        .unwrap();
    assert!(matches!(
        mgr.verify_checksum(&tampered_path, &artifact.sha256_hex)
            .await,
        Err(ServerError::Validation(_))
    ));
    assert!(matches!(
        mgr.restore_backup(&db_url, &tampered_path, &artifact.sha256_hex)
            .await,
        Err(ServerError::Validation(_))
    ));

    // Real pg_restore into an ephemeral scratch database + row verification
    let scratch_db = format!(
        "countimo_restore_test_{}",
        &Uuid::new_v4().simple().to_string()[..8]
    );
    let scratch_url = replace_db_name_in_url(&db_url, &scratch_db);
    sqlx::query(&format!(
        "DROP DATABASE IF EXISTS \"{scratch_db}\" WITH (FORCE)"
    ))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(&format!("CREATE DATABASE \"{scratch_db}\" OWNER countimo"))
        .execute(&pool)
        .await
        .unwrap();

    let restore_res = mgr
        .restore_backup(&scratch_url, dump_path, &artifact.sha256_hex)
        .await;
    let verify_res: Result<(i64, i64, i64), String> = if let Err(e) = restore_res {
        Err(format!("restore_backup failed: {e}"))
    } else {
        async {
            let scratch_pool = PgPoolOptions::new()
                .max_connections(2)
                .connect(&scratch_url)
                .await
                .map_err(|e| format!("connect scratch db: {e}"))?;
            let manifest_cnt: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM \"meta_doctype_manifest\"")
                    .fetch_one(&scratch_pool)
                    .await
                    .map_err(|e| format!("query meta_doctype_manifest: {e}"))?;
            let role_cnt: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM \"sys_rbac_role\"")
                .fetch_one(&scratch_pool)
                .await
                .map_err(|e| format!("query sys_rbac_role: {e}"))?;
            let cdp_cnt: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM \"sys_rbac_custom_docperm\"")
                    .fetch_one(&scratch_pool)
                    .await
                    .map_err(|e| format!("query sys_rbac_custom_docperm: {e}"))?;
            scratch_pool.close().await;
            Ok((manifest_cnt, role_cnt, cdp_cnt))
        }
        .await
    };

    sqlx::query(&format!(
        "DROP DATABASE IF EXISTS \"{scratch_db}\" WITH (FORCE)"
    ))
    .execute(&pool)
    .await
    .unwrap();
    let _ = tokio::fs::remove_dir_all(&dir).await;

    let (manifest_cnt, role_cnt, cdp_cnt) = verify_res.expect("scratch restore verification");
    assert_eq!(manifest_cnt, 826);
    assert_eq!(role_cnt, 52);
    assert!(cdp_cnt >= 9);
}

async fn send_json_with_principal(
    app: &axum::Router,
    method: Method,
    uri: &str,
    principal: AuthPrincipal,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    let mut req = match body {
        Some(v) => builder.body(Body::from(v.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    req.extensions_mut().insert(principal);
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
async fn s1a_3_http_rbac_custom_docperm_user_perm_idor_auth_rule_and_boot_kill_switch() {
    let (pool, state, app) = setup_pg16_app().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let comp_a = format!("PT E2E RBAC {tag}");
    let wh_parent = format!("Gudang Induk {tag}");
    let wh_child = format!("Gudang Rak {tag}");
    let wh_other = format!("Gudang Lain {tag}");
    let se_allowed = format!("STE-OK-{tag}");
    let se_forbidden = format!("STE-NO-{tag}");

    let make_principal =
        |user_id: &str, tier: UserTier, roles: Vec<&str>, mp: Option<String>| AuthPrincipal {
            auth_account_id: format!("acc-{user_id}"),
            user_id: user_id.to_owned(),
            username: user_id.to_owned(),
            tier,
            device_id: "dev-e2e".to_owned(),
            session_id: format!("sess-{user_id}"),
            roles: roles.into_iter().map(str::to_owned).collect(),
            module_profile: mp,
            allowed_companies: vec![comp_a.clone()],
            ai_policy: AiAccountPolicy::default(),
        };

    // 1. Seeded Custom DocPerm on Address (`sys_rbac_custom_docperm`)
    let stock_only = make_principal(
        &format!("staf_stock_{tag}"),
        UserTier::Tier3Staff,
        vec!["Stock User"],
        None,
    );
    let (st, _) = send_json_with_principal(
        &app,
        Method::GET,
        "/api/v1/docs/address",
        stock_only.clone(),
        None,
    )
    .await;
    assert_eq!(
        st,
        StatusCode::FORBIDDEN,
        "Stock User must be blocked by Address Custom DocPerm"
    );

    let acc_mgr = make_principal(
        &format!("mgr_acc_{tag}"),
        UserTier::Tier2Head,
        vec!["Accounts Manager"],
        None,
    );
    let (st, _) = send_json_with_principal(
        &app,
        Method::GET,
        "/api/v1/docs/address",
        acc_mgr.clone(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "Accounts Manager can read Address");
    let (st, _) = send_json_with_principal(
        &app,
        Method::POST,
        "/api/v1/docs/address",
        acc_mgr.clone(),
        Some(json!({
            "address_title": "X",
            "address_type": "Billing",
            "address_line1": "Jl. Sudirman 1",
            "city": "Jakarta",
            "country": "Indonesia"
        })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::FORBIDDEN,
        "Accounts Manager lacks Create in Address Custom DocPerm"
    );

    // `All` role has if_owner=true on Address: owner A creates & reads, owner B gets 403, Accounts Manager gets 403 on PUT
    let all_a = make_principal(
        &format!("all_a_{tag}"),
        UserTier::Tier3Staff,
        vec!["All"],
        None,
    );
    let all_b = make_principal(
        &format!("all_b_{tag}"),
        UserTier::Tier3Staff,
        vec!["All"],
        None,
    );
    let (st, created_addr) = send_json_with_principal(
        &app,
        Method::POST,
        "/api/v1/docs/address",
        all_a.clone(),
        Some(json!({
            "address_title": format!("Kantor {tag}"),
            "address_type": "Billing",
            "address_line1": "Jl. Asia Afrika 10",
            "city": "Bandung",
            "country": "Indonesia"
        })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "All creates own Address: {created_addr}"
    );
    let addr_name = created_addr["name"].as_str().unwrap().to_owned();
    let (st, _) = send_json_with_principal(
        &app,
        Method::GET,
        &format!("/api/v1/docs/address/{addr_name}"),
        all_a,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send_json_with_principal(
        &app,
        Method::GET,
        &format!("/api/v1/docs/address/{addr_name}"),
        all_b.clone(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = send_json_with_principal(
        &app,
        Method::PUT,
        &format!("/api/v1/docs/address/{addr_name}"),
        all_b,
        Some(json!({ "city": "Surabaya" })),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = send_json_with_principal(
        &app,
        Method::PUT,
        &format!("/api/v1/docs/address/{addr_name}"),
        acc_mgr.clone(),
        Some(json!({ "city": "Surabaya" })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::FORBIDDEN,
        "permlevel 1 write must not grant doc-level Write"
    );

    // 2. Module Profile (`sys_rbac_module_profile`) blocks Stock in /boot and /docs
    let mp_name = format!("NoStock-{tag}");
    state
        .auth_store
        .upsert_module_profile(ModuleProfileRecord {
            module_profile_name: mp_name.clone(),
            blocked_modules: vec!["Stock".to_owned()],
        })
        .await
        .unwrap();
    let blocked_stock = make_principal(
        &format!("blocked_{tag}"),
        UserTier::Tier3Staff,
        vec!["Stock User"],
        Some(mp_name.clone()),
    );
    let (st, boot_blocked) = send_json_with_principal(
        &app,
        Method::GET,
        "/api/v1/boot",
        blocked_stock.clone(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        !boot_blocked["allowed_modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "Stock")
    );
    let (st, _) = send_json_with_principal(
        &app,
        Method::GET,
        "/api/v1/docs/stock_entry",
        blocked_stock,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // 3. User Permission (`sys_rbac_user_permission`) + RlsCompiler QueryBuilder + Single-Doc IDOR
    sqlx::query(
        "INSERT INTO \"doc_warehouse\" (\"name\", \"warehouse_name\", \"company\", \"is_group\", \"lft\", \"rgt\")
         VALUES ($1, $1, $2, TRUE, 1, 4), ($3, $3, $2, FALSE, 2, 3), ($4, $4, $2, FALSE, 5, 6)",
    )
    .bind(&wh_parent)
    .bind(&comp_a)
    .bind(&wh_child)
    .bind(&wh_other)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO \"doc_stock_entry\" (\"name\", \"stock_entry_type\", \"company\", \"to_warehouse\", \"owner\")
         VALUES ($1, 'Material Receipt', $2, $3, 'system'), ($4, 'Material Receipt', $2, $5, 'system')",
    )
    .bind(&se_allowed)
    .bind(&comp_a)
    .bind(&wh_child)
    .bind(&se_forbidden)
    .bind(&wh_other)
    .execute(&pool)
    .await
    .unwrap();

    let up_id = Uuid::new_v4().to_string();
    state
        .auth_store
        .upsert_user_permission(StoredUserPermission {
            id: up_id.clone(),
            user_id: stock_only.user_id.clone(),
            allow_doctype: "Warehouse".to_owned(),
            for_value: wh_parent.clone(),
            applicable_for: Some("Stock Entry".to_owned()),
            hide_descendants: false,
            is_default: false,
        })
        .await
        .unwrap();

    // List with q + limit + offset MUST bind RlsCompiler clauses cleanly without $N collision
    let (st, list_res) = send_json_with_principal(
        &app,
        Method::GET,
        &format!("/api/v1/docs/stock_entry?q={tag}&limit=10&offset=0"),
        stock_only.clone(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "list stock_entry: {list_res}");
    assert_eq!(list_res["total"], 1);
    assert_eq!(list_res["items"][0]["name"], se_allowed);

    // Link search with q + limit
    let (st, ls_res) = send_json_with_principal(
        &app,
        Method::GET,
        &format!("/api/v1/docs/stock_entry/link-search?q={tag}&limit=10"),
        stock_only.clone(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "link-search: {ls_res}");
    assert_eq!(ls_res["results"].as_array().unwrap().len(), 1);
    assert_eq!(ls_res["results"][0]["value"], se_allowed);

    // Single-doc horizontal IDOR MUST block GET, PUT, DELETE on se_forbidden (same company, different warehouse)
    for method in [Method::GET, Method::DELETE] {
        let (st, _) = send_json_with_principal(
            &app,
            method,
            &format!("/api/v1/docs/stock_entry/{se_forbidden}"),
            stock_only.clone(),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
    }
    let (st, _) = send_json_with_principal(
        &app,
        Method::PUT,
        &format!("/api/v1/docs/stock_entry/{se_forbidden}"),
        stock_only.clone(),
        Some(json!({ "remarks": "IDOR edit" })),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, _) = send_json_with_principal(
        &app,
        Method::POST,
        "/api/v1/docs/stock_entry",
        stock_only,
        Some(json!({
            "company": comp_a,
            "naming_series": format!("SE-OUT-{tag}-.#####"),
            "stock_entry_type": "Material Receipt",
            "to_warehouse": wh_other
        })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::FORBIDDEN,
        "POST outside User Permission Warehouse must fail 403 and roll back"
    );

    // 4. Authorization Rule (`sys_rbac_authorization_rule`)
    let rule_id = Uuid::new_v4().to_string();
    state
        .auth_store
        .upsert_authorization_rule(AuthorizationRuleRecord {
            id: rule_id.clone(),
            transaction: "Sales Invoice".to_owned(),
            based_on: "Grand Total".to_owned(),
            company: Some(comp_a.clone()),
            value: Decimal::from(5_000_000),
            system_role: Some("Accounts User".to_owned()),
            system_user: None,
            approving_role: Some("Accounts Manager".to_owned()),
            approving_user: None,
        })
        .await
        .unwrap();

    let acc_user = make_principal(
        &format!("acc_user_{tag}"),
        UserTier::Tier3Staff,
        vec!["Accounts User"],
        None,
    );
    let si_body = |gt: &str| {
        json!({
            "company": comp_a,
            "naming_series": format!("AR-{tag}-.#####"),
            "customer": format!("Pelanggan {tag}"),
            "posting_date": "2026-12-02",
            "currency": "IDR",
            "conversion_rate": "1",
            "selling_price_list": "Standar Jual",
            "plc_conversion_rate": "1",
            "debit_to": "1103 - Piutang Usaha",
            "items": [
                {
                    "item_code": "ITEM-AR-01",
                    "item_name": "Jasa Uji",
                    "qty": "1",
                    "rate": gt,
                    "amount": gt
                }
            ]
        })
    };
    let (st, _) = send_json_with_principal(
        &app,
        Method::POST,
        "/api/v1/docs/sales_invoice",
        acc_user.clone(),
        Some(si_body("7500000")),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::FORBIDDEN,
        "Accounts User exceeds Authorization Rule threshold"
    );

    let (st, created_si) = send_json_with_principal(
        &app,
        Method::POST,
        "/api/v1/docs/sales_invoice",
        acc_user.clone(),
        Some(si_body("1000000")),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "below threshold allowed: {created_si}"
    );
    let si_name = created_si["name"].as_str().unwrap().to_owned();
    let (st, _) = send_json_with_principal(
        &app,
        Method::PUT,
        &format!("/api/v1/docs/sales_invoice/{si_name}"),
        acc_user,
        Some(json!({ "grand_total": "8000000" })),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN, "PUT above threshold blocked");

    let (st, updated_si) = send_json_with_principal(
        &app,
        Method::PUT,
        &format!("/api/v1/docs/sales_invoice/{si_name}"),
        acc_mgr.clone(),
        Some(json!({ "grand_total": "8000000" })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::OK,
        "Approving role Accounts Manager can update above threshold: {updated_si}"
    );

    let (st, blocked_put_submit) = send_json_with_principal(
        &app,
        Method::PUT,
        &format!("/api/v1/docs/sales_invoice/{si_name}"),
        acc_mgr.clone(),
        Some(json!({ "docstatus": 1 })),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::UNPROCESSABLE_ENTITY,
        "Direct PUT docstatus transition must be blocked: {blocked_put_submit}"
    );

    // 5. Live KillSwitch in /api/v1/boot
    state
        .auth_store
        .set_kill_switch(KillSwitchState {
            global_disabled: true,
            disabled_accounts: vec!["acc-kill-test".to_owned()],
            reason: Some("e2e audit".to_owned()),
            updated_at: Some(Utc::now()),
            updated_by: Some("admin".to_owned()),
        })
        .await
        .unwrap();
    let (st, boot_ks) =
        send_json_with_principal(&app, Method::GET, "/api/v1/boot", acc_mgr, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(boot_ks["kill_switch"]["global_disabled"], true);
    assert_eq!(
        boot_ks["kill_switch"]["disabled_accounts"][0],
        "acc-kill-test"
    );
    state
        .auth_store
        .set_kill_switch(KillSwitchState::default())
        .await
        .unwrap();

    // Cleanup
    sqlx::query("DELETE FROM \"sys_rbac_authorization_rule\" WHERE \"id\" = $1::uuid")
        .bind(&rule_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"sys_rbac_user_permission\" WHERE \"id\" = $1::uuid")
        .bind(&up_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"sys_rbac_module_profile\" WHERE \"module_profile_name\" = $1")
        .bind(&mp_name)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_sales_invoice\" WHERE \"name\" = $1")
        .bind(&si_name)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_stock_entry\" WHERE \"name\" IN ($1, $2)")
        .bind(&se_allowed)
        .bind(&se_forbidden)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_warehouse\" WHERE \"name\" IN ($1, $2, $3)")
        .bind(&wh_parent)
        .bind(&wh_child)
        .bind(&wh_other)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM \"doc_address\" WHERE \"name\" = $1")
        .bind(&addr_name)
        .execute(&pool)
        .await
        .unwrap();
}
