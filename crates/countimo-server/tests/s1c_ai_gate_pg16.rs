use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, Utc};
use countimo_agent_core::{
    Ed25519KeyPair, MemorySecretStore, SecretStore, canonical_payload_hash_hex,
};
use countimo_metadata::MetadataRegistry;
use countimo_rbac::auth_service::generate_totp_code;
use countimo_rbac::{AuthService, InMemoryAuthStore, SessionGate, SystemClock};
use countimo_server::ai_gate::AiGateRuntime;
use countimo_server::{AppState, run_migrations};
use countimo_types::{
    AiAccountPolicy, AiMode, AuthPrincipal, PreparedChallenge, SignedConfirmationApproval, UserTier,
};
use http_body_util::BodyExt;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_ai_gate_pg16() -> (PgPool, axum::Router, Arc<AiGateRuntime>) {
    let (pool, app, runtime, _) = setup_ai_gate_pg16_with_gate().await;
    (pool, app, runtime)
}

async fn setup_ai_gate_pg16_with_gate()
-> (PgPool, axum::Router, Arc<AiGateRuntime>, Arc<SessionGate>) {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev".to_owned()
    });
    let pool = PgPoolOptions::new()
        .max_connections(16)
        .connect(&db_url)
        .await
        .expect("connect to PostgreSQL 16 (countimo-pg16)");

    run_migrations(&pool).await.expect("run migrations");

    // Reset kill-switch cleanly (`0002_sys_auth_rbac.sql` defines `disabled_accounts` as JSONB)
    sqlx::query(
        r#"INSERT INTO "sys_kill_switch" ("id", "global_disabled", "disabled_accounts", "reason")
           VALUES (1, FALSE, '[]'::jsonb, NULL)
           ON CONFLICT ("id") DO UPDATE SET "global_disabled" = FALSE, "disabled_accounts" = '[]'::jsonb, "reason" = NULL"#,
    )
    .execute(&pool)
    .await
    .unwrap();

    let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let registry = Arc::new(MetadataRegistry::load_from_dir(&specs_dir).expect("load specs/"));
    let runtime = Arc::new(AiGateRuntime::new(Ed25519KeyPair::generate(
        "test-server-ed25519",
    )));
    let state = AppState::new(pool.clone(), registry).with_ai_runtime(Arc::clone(&runtime));
    let gate = Arc::clone(&state.session_gate);
    let app = countimo_server::build_app_with_state(state);

    (pool, app, runtime, gate)
}

async fn enroll_device(
    pool: &PgPool,
    account_id: Uuid,
    device_id: Uuid,
    device_secrets: &MemorySecretStore,
) {
    let pk_b64 = device_secrets
        .get_or_create_device_public_key_b64()
        .unwrap();
    let username = format!("ai_test_{}", account_id.simple());
    sqlx::query(
        r#"INSERT INTO "sys_auth_account" (
            "auth_account_id", "user_id", "username", "password_hash", "tier"
        ) VALUES ($1::uuid, $2, $2, '$argon2id$v=19$m=19456,t=2,p=1$dGVzdA$dGVzdA', 3)
        ON CONFLICT ("auth_account_id") DO NOTHING"#,
    )
    .bind(account_id.to_string())
    .bind(&username)
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT INTO "sys_device_session" (
            "session_id", "auth_account_id", "device_id", "device_name", "public_key_ed25519_b64",
            "fingerprint_sha256", "is_server_device", "revoked"
        ) VALUES ($1::uuid, $2::uuid, $3, 'Desktop Uji', $4, 'fp-test', FALSE, FALSE)
        ON CONFLICT ("auth_account_id", "device_id") DO UPDATE SET
            "public_key_ed25519_b64" = EXCLUDED."public_key_ed25519_b64",
            "revoked" = FALSE"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(account_id.to_string())
    .bind(device_id.to_string())
    .bind(pk_b64)
    .execute(pool)
    .await
    .unwrap();
}

fn issue_jwt(runtime: &AiGateRuntime, principal: &AuthPrincipal) -> String {
    let claims = json!({
        "principal": principal,
        "exp": (Utc::now() + Duration::minutes(15)).timestamp(),
    });
    runtime.server_keypair.sign_jwt(&claims).unwrap()
}

async fn send_authed(
    app: &axum::Router,
    method: Method,
    uri: &str,
    jwt: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {jwt}"));
    let mut req = match body {
        Some(v) => builder.body(Body::from(v.to_string())).unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    req.extensions_mut()
        .insert(axum::extract::ConnectInfo::<std::net::SocketAddr>(
            "127.0.0.1:50000".parse().unwrap(),
        ));
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let json_val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json_val)
}

fn make_principal(
    account_id: Uuid,
    device_id: Uuid,
    tier: UserTier,
    ai_mode: AiMode,
    companies: Vec<&str>,
    max_amount: Decimal,
) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: account_id.to_string(),
        user_id: format!("usr-{}", account_id.simple()),
        username: format!("user_{:?}", tier),
        tier,
        device_id: device_id.to_string(),
        session_id: Uuid::new_v4().to_string(),
        roles: match tier {
            UserTier::Tier0AdminServer => vec!["Administrator".to_owned()],
            UserTier::Tier1AdminOps => vec!["System Manager".to_owned()],
            UserTier::Tier2Head => vec!["Sales Manager".to_owned(), "Accounts Manager".to_owned()],
            UserTier::Tier3Staff => vec![
                "Sales User".to_owned(),
                "Stock User".to_owned(),
                "Accounts User".to_owned(),
            ],
            UserTier::Tier4Auditor => vec!["Auditor".to_owned()],
        },
        module_profile: None,
        allowed_companies: companies.into_iter().map(str::to_owned).collect(),
        ai_policy: AiAccountPolicy {
            ai_enabled: ai_mode != AiMode::Disabled,
            ai_mode,
            allowed_llm_providers: vec!["open_ai_compat".to_owned()],
            max_transaction_amount_ai: max_amount,
            blocked_tools: Vec::new(),
            require_pin_above_amount: Some(Decimal::new(5_000_000, 0)),
        },
    }
}

#[tokio::test]
async fn tc_sec_02_ai_gate_enforces_branch_company_rls_zero_leakage() {
    let (pool, app, runtime) = setup_ai_gate_pg16().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let company_a = format!("PT Cabang A {tag}");
    let company_b = format!("PT Cabang B {tag}");

    // Seed one draft Sales Invoice in Cabang A and one in Cabang B
    for (idx, comp) in [(1, &company_a), (2, &company_b)] {
        sqlx::query(
            r#"INSERT INTO "doc_sales_invoice" ("name", "company", "customer", "posting_date", "currency", "docstatus")
               VALUES ($1, $2, $3, '2026-12-02', 'IDR', 0)"#,
        )
        .bind(format!("SI-RLS-{tag}-{idx}"))
        .bind(comp)
        .bind(format!("Pelanggan {idx}"))
        .execute(&pool)
        .await
        .unwrap();
    }

    let acct = Uuid::new_v4();
    let dev = Uuid::new_v4();
    let principal = make_principal(
        acct,
        dev,
        UserTier::Tier3Staff,
        AiMode::DraftOnly,
        vec![&company_a],
        Decimal::new(10_000_000, 0),
    );
    let jwt = issue_jwt(&runtime, &principal);

    // Reading Sales Invoice via AI must return ONLY Cabang A
    let (st, res) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/read",
        &jwt,
        Some(json!({
            "tool_name": "baca_rekaman",
            "arguments": { "doctype": "sales_invoice", "limit": 50 }
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "read response: {res}");
    let items = res["items"].as_array().unwrap();
    assert!(!items.is_empty(), "expected Cabang A Sales Invoice row");
    assert!(
        items.iter().any(|r| r["name"] == format!("SI-RLS-{tag}-1")),
        "expected seeded Cabang A invoice SI-RLS-{tag}-1 in {items:?}"
    );
    assert!(items.iter().all(|r| r["company"] == company_a));
    assert!(!items.iter().any(|r| r["company"] == company_b));

    // Attempting to prepare draft for Cabang B must be blocked (403)
    let (st_forbid, forbid_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &jwt,
        Some(json!({
            "session_id": "s-rls",
            "tool_name": "buat_dokumen_draf",
            "arguments": {
                "doctype": "sales_invoice",
                "records": [{ "company": company_b, "customer": "X", "posting_date": "2026-12-02", "currency": "IDR", "grand_total": "100000" }]
            }
        })),
    )
    .await;
    assert_eq!(
        st_forbid,
        StatusCode::FORBIDDEN,
        "expected cross-company 403, got: {forbid_val}"
    );
    assert!(
        forbid_val["error"]
            .as_str()
            .is_some_and(|s| s.contains("RLS")),
        "expected cross-company RLS rejection, got: {forbid_val}"
    );
}

#[tokio::test]
async fn tc_ai_01_02_dual_ed25519_toctou_replay_expiry_and_kill_switch() {
    let (pool, app, runtime) = setup_ai_gate_pg16().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let company = format!("PT Maju {tag}");

    // 1. Auditor (Tier 4, ReadOnly) cannot prepare mutations (TC-AI-02)
    let auditor_jwt = issue_jwt(
        &runtime,
        &make_principal(
            Uuid::new_v4(),
            Uuid::new_v4(),
            UserTier::Tier4Auditor,
            AiMode::ReadOnly,
            vec![&company],
            Decimal::ZERO,
        ),
    );
    let (st_auditor, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &auditor_jwt,
        Some(json!({
            "session_id": "s-aud",
            "tool_name": "buat_dokumen_draf",
            "arguments": { "doctype": "sales_invoice", "records": [{ "company": company, "customer": "A" }] }
        })),
    )
    .await;
    assert_eq!(st_auditor, StatusCode::FORBIDDEN);

    // 2. Staff (Tier 3, DraftOnly) blocked on Submit and Delete (TC-AI-01 / TC-AI-02)
    let staff_acct = Uuid::new_v4();
    let staff_dev = Uuid::new_v4();
    let staff_secrets = MemorySecretStore::new();
    enroll_device(&pool, staff_acct, staff_dev, &staff_secrets).await;
    let staff_principal = make_principal(
        staff_acct,
        staff_dev,
        UserTier::Tier3Staff,
        AiMode::DraftOnly,
        vec![&company],
        Decimal::new(10_000_000, 0),
    );
    let staff_jwt = issue_jwt(&runtime, &staff_principal);

    for blocked_tool in [
        "jalankan_aksi_dokumen",
        "hapus_dokumen_draf",
        "ui.jalankan_submit",
    ] {
        let (st_blk, blk_val) = send_authed(
            &app,
            Method::POST,
            "/api/v1/ai/tools/prepare",
            &staff_jwt,
            Some(json!({
                "session_id": "s-staff",
                "tool_name": blocked_tool,
                "arguments": { "doctype": "sales_invoice", "names": ["SI-1"], "action": "submit" }
            })),
        )
        .await;
        assert_eq!(
            st_blk,
            StatusCode::FORBIDDEN,
            "{blocked_tool} harus ditolak untuk DraftOnly: {blk_val}"
        );
        assert!(
            blk_val["error"]
                .as_str()
                .is_some_and(|s| s.contains("draft_only")),
            "expected DraftOnly rejection for {blocked_tool}, got: {blk_val}"
        );
    }

    // 3. Exceeding max_transaction_amount_ai is rejected
    let (st_limit, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &staff_jwt,
        Some(json!({
            "session_id": "s-staff",
            "tool_name": "buat_dokumen_draf",
            "arguments": {
                "doctype": "sales_invoice",
                "records": [{
                    "company": company,
                    "customer": "Pelanggan Besar",
                    "posting_date": "2026-12-02",
                    "currency": "IDR",
                    "grand_total": "99000000"
                }]
            }
        })),
    )
    .await;
    assert_eq!(st_limit, StatusCode::FORBIDDEN);

    // 4. Valid two-phase prepare -> Device Ed25519 sign -> execute (with taint flag)
    let draft_args = json!({
        "doctype": "sales_invoice",
        "records": [{
            "company": company,
            "naming_series": format!("AI-{tag}-.#####"),
            "customer": "Toko Berkah",
            "posting_date": "2026-12-02",
            "currency": "IDR",
            "grand_total": "1500000"
        }]
    });
    let (st_prep, prep_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &staff_jwt,
        Some(json!({
            "session_id": "s-staff",
            "tool_name": "buat_dokumen_draf",
            "arguments": draft_args,
            "tainted_by_untrusted_data": true,
            "taint_sources": ["lampiran:nota.pdf"]
        })),
    )
    .await;
    assert_eq!(st_prep, StatusCode::OK, "prepare failed: {prep_val}");
    let challenge: PreparedChallenge = serde_json::from_value(prep_val).unwrap();
    assert!(challenge.preview.untrusted_taint);

    // 4a. TOCTOU attack (modifying arguments after prepare) must fail
    let tampered_args = json!({
        "doctype": "sales_invoice",
        "records": [{
            "company": company,
            "naming_series": format!("AI-{tag}-.#####"),
            "customer": "Penyerang",
            "posting_date": "2026-12-02",
            "currency": "IDR",
            "grand_total": "1500000"
        }]
    });
    let sig_b64 = staff_secrets
        .sign_challenge(
            &challenge.challenge_id,
            &challenge.canonical_payload_hash_hex,
        )
        .unwrap();
    let approval = SignedConfirmationApproval {
        challenge_id: challenge.challenge_id.clone(),
        canonical_payload_hash_hex: challenge.canonical_payload_hash_hex.clone(),
        device_id: staff_dev.to_string(),
        device_signature_b64: sig_b64.clone(),
        pin_or_totp_code: None,
        approved_at: Utc::now(),
    };

    let (st_toctou, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &staff_jwt,
        Some(json!({
            "approval": approval,
            "arguments": tampered_args,
            "server_signature_b64": challenge.server_signature_b64,
        })),
    )
    .await;
    assert_eq!(st_toctou, StatusCode::FORBIDDEN);

    // 4b. Legitimate execute succeeds and creates doc_sales_invoice + audit logs
    let (st_exec, exec_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &staff_jwt,
        Some(json!({
            "approval": approval,
            "arguments": draft_args,
            "server_signature_b64": challenge.server_signature_b64,
        })),
    )
    .await;
    assert_eq!(st_exec, StatusCode::OK, "execute failed: {exec_val}");
    assert_eq!(exec_val["ok"], json!(true));
    assert_eq!(exec_val["result"]["docstatus"], json!(0));

    // 4c. Replay with same challenge_id must be rejected (409 Conflict)
    let (st_replay, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &staff_jwt,
        Some(json!({
            "approval": approval,
            "arguments": draft_args,
            "server_signature_b64": challenge.server_signature_b64,
        })),
    )
    .await;
    assert_eq!(st_replay, StatusCode::CONFLICT);

    // 5. Expired challenge (>120s) rejected
    let exp_id = Uuid::new_v4();
    let exp_payload = json!({ "tool_name": "buat_dokumen_draf", "arguments": draft_args });
    let exp_hash = canonical_payload_hash_hex(&exp_payload);
    sqlx::query(
        r#"INSERT INTO "sys_ai_confirmation_challenge" (
            "challenge_id", "auth_account_id", "tool_name", "payload_hash_hex",
            "canonical_payload", "tainted_by_untrusted_data", "expires_at"
        ) VALUES ($1::uuid, $2::uuid, 'buat_dokumen_draf', $3, $4, FALSE, NOW() - INTERVAL '5 seconds')"#,
    )
    .bind(exp_id.to_string())
    .bind(staff_acct.to_string())
    .bind(&exp_hash)
    .bind(&exp_payload)
    .execute(&pool)
    .await
    .unwrap();

    let exp_sig = staff_secrets
        .sign_challenge(&exp_id.to_string(), &exp_hash)
        .unwrap();
    let exp_server_sig = runtime
        .server_keypair
        .sign_challenge(&exp_id.to_string(), &exp_hash);
    let (st_exp, exp_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &staff_jwt,
        Some(json!({
            "approval": SignedConfirmationApproval {
                challenge_id: exp_id.to_string(),
                canonical_payload_hash_hex: exp_hash,
                device_id: staff_dev.to_string(),
                device_signature_b64: exp_sig,
                pin_or_totp_code: None,
                approved_at: Utc::now(),
            },
            "arguments": draft_args,
            "server_signature_b64": exp_server_sig,
        })),
    )
    .await;
    assert_eq!(
        st_exp,
        StatusCode::UNPROCESSABLE_ENTITY,
        "expired challenge response: {exp_val}"
    );
    assert!(
        exp_val["error"]
            .as_str()
            .is_some_and(|s| s.contains("kedaluwarsa")),
        "expected expiry error message, got: {exp_val}"
    );

    // 6. Kill-Switch: Tier 1 rejected (403); Tier 0 blocks staff immediately
    let tier1_jwt = issue_jwt(
        &runtime,
        &make_principal(
            Uuid::new_v4(),
            Uuid::new_v4(),
            UserTier::Tier1AdminOps,
            AiMode::FullWithConfirmation,
            vec![&company],
            Decimal::new(50_000_000, 0),
        ),
    );
    let (st_t1_ks, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/kill-switch",
        &tier1_jwt,
        Some(json!({ "global_disabled": true })),
    )
    .await;
    assert_eq!(st_t1_ks, StatusCode::FORBIDDEN);

    let tier0_jwt = issue_jwt(
        &runtime,
        &make_principal(
            Uuid::new_v4(),
            Uuid::new_v4(),
            UserTier::Tier0AdminServer,
            AiMode::FullWithConfirmation,
            vec![&company],
            Decimal::new(999_999_999, 0),
        ),
    );
    let (st_t0_ks, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/kill-switch",
        &tier0_jwt,
        Some(json!({
            "global_disabled": false,
            "disabled_accounts": [staff_acct.to_string()],
            "reason": "insiden uji"
        })),
    )
    .await;
    assert_eq!(st_t0_ks, StatusCode::OK);

    let (st_after_ks, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &staff_jwt,
        Some(json!({
            "session_id": "s-staff",
            "tool_name": "buat_dokumen_draf",
            "arguments": draft_args
        })),
    )
    .await;
    assert_eq!(st_after_ks, StatusCode::FORBIDDEN);

    // Verify audit entries exist in doc_flow_run
    let run_count: i64 = sqlx::query(r#"SELECT COUNT(*) FROM "doc_flow_run" WHERE "owner" = $1"#)
        .bind(&staff_principal.user_id)
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert!(run_count >= 1);
}

#[tokio::test]
async fn tc_ai_04_ten_concurrent_clients_sessions_reads_and_domain_metadata() {
    let (pool, app, runtime) = setup_ai_gate_pg16().await;
    let mut handles = Vec::new();

    for i in 0..10 {
        let app_c = app.clone();
        let pool_c = pool.clone();
        let rt_c = Arc::clone(&runtime);
        handles.push(tokio::spawn(async move {
            let acct = Uuid::new_v4();
            let dev = Uuid::new_v4();
            let secrets = MemorySecretStore::new();
            enroll_device(&pool_c, acct, dev, &secrets).await;
            let principal = make_principal(
                acct,
                dev,
                UserTier::Tier2Head,
                AiMode::FullWithConfirmation,
                vec!["PT Concurrency"],
                Decimal::new(10_000_000, 0),
            );
            let jwt = issue_jwt(&rt_c, &principal);

            let (st_sess, sess_val) = send_authed(
                &app_c,
                Method::POST,
                "/api/v1/ai/sessions",
                &jwt,
                Some(json!({ "title": format!("Sesi Klien {i}") })),
            )
            .await;
            assert_eq!(st_sess, StatusCode::OK, "session {i}: {sess_val}");

            let (st_domain, dom_val) = send_authed(
                &app_c,
                Method::POST,
                "/api/v1/ai/tools/read",
                &jwt,
                Some(json!({
                    "tool_name": "cari_aksi_domain",
                    "arguments": { "query": "sales" }
                })),
            )
            .await;
            assert_eq!(st_domain, StatusCode::OK);
            assert!(!dom_val["actions"].as_array().unwrap().is_empty());

            let (st_prep, prep_val) = send_authed(
                &app_c,
                Method::POST,
                "/api/v1/ai/tools/prepare",
                &jwt,
                Some(json!({
                    "session_id": sess_val["name"].as_str().unwrap(),
                    "tool_name": "buat_dokumen_draf",
                    "arguments": {
                        "doctype": "sales_invoice",
                        "records": [{
                            "company": "PT Concurrency",
                            "naming_series": format!("C{i}-.#####"),
                            "customer": format!("Cust {i}"),
                            "posting_date": "2026-12-02",
                            "currency": "IDR",
                            "grand_total": "250000"
                        }]
                    }
                })),
            )
            .await;
            assert_eq!(st_prep, StatusCode::OK);
            let challenge: PreparedChallenge = serde_json::from_value(prep_val).unwrap();
            let sig = secrets
                .sign_challenge(
                    &challenge.challenge_id,
                    &challenge.canonical_payload_hash_hex,
                )
                .unwrap();
            let (st_exec, _) = send_authed(
                &app_c,
                Method::POST,
                "/api/v1/ai/tools/execute",
                &jwt,
                Some(json!({
                    "approval": SignedConfirmationApproval {
                        challenge_id: challenge.challenge_id,
                        canonical_payload_hash_hex: challenge.canonical_payload_hash_hex,
                        device_id: dev.to_string(),
                        device_signature_b64: sig,
                        pin_or_totp_code: None,
                        approved_at: Utc::now(),
                    },
                    "arguments": {
                        "doctype": "sales_invoice",
                        "records": [{
                            "company": "PT Concurrency",
                            "naming_series": format!("C{i}-.#####"),
                            "customer": format!("Cust {i}"),
                            "posting_date": "2026-12-02",
                            "currency": "IDR",
                            "grand_total": "250000"
                        }]
                    },
                    "server_signature_b64": challenge.server_signature_b64,
                })),
            )
            .await;
            assert_eq!(st_exec, StatusCode::OK);
        }));
    }

    for h in handles {
        h.await.unwrap();
    }
}

#[tokio::test]
async fn tc_ai_remediation_totp_server_sig_rbac_rls_fetch_from_generation_and_non_facades() {
    let (pool, app, runtime, gate) = setup_ai_gate_pg16_with_gate().await;
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let company = format!("PT Remedi {tag}");
    let acct = Uuid::new_v4();
    let dev = Uuid::new_v4();
    let secrets = MemorySecretStore::new();
    enroll_device(&pool, acct, dev, &secrets).await;

    let mut principal = make_principal(
        acct,
        dev,
        UserTier::Tier3Staff,
        AiMode::FullWithConfirmation,
        vec![&company],
        Decimal::new(20_000_000, 0),
    );
    principal.username = format!("ai_test_{}", acct.simple());
    principal.user_id = principal.username.clone();

    // Configure real Argon2id password + TOTP secret on sys_auth_account
    let auth_svc = AuthService::new(Arc::new(InMemoryAuthStore::new()), Arc::new(SystemClock));
    let enrollment = auth_svc
        .generate_totp_enrollment(&principal.username)
        .unwrap();
    let pw_hash = auth_svc.hash_password("PinUjiAI#2026").await.unwrap();
    sqlx::query(
        r#"UPDATE "sys_auth_account"
           SET "password_hash" = $1, "totp_secret_enc" = $2, "totp_enabled" = TRUE
           WHERE "auth_account_id" = $3::uuid"#,
    )
    .bind(&pw_hash)
    .bind(&enrollment.secret_base32)
    .bind(acct.to_string())
    .execute(&pool)
    .await
    .unwrap();

    let jwt = issue_jwt(&runtime, &principal);

    // 1. FetchFromResolver + autoname in AI Gate buat_dokumen_draf (creates Customer then Sales Invoice with SPOOFED customer_name)
    let cust_prep = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &jwt,
        Some(json!({
            "session_id": "s-rem",
            "tool_name": "buat_dokumen_draf",
            "arguments": {
                "doctype": "customer",
                "records": [{ "customer_name": format!("PT Pelanggan Asli {tag}"), "customer_type": "Company" }]
            }
        })),
    )
    .await;
    assert_eq!(
        cust_prep.0,
        StatusCode::OK,
        "customer prepare: {}",
        cust_prep.1
    );
    let cust_chg: PreparedChallenge = serde_json::from_value(cust_prep.1).unwrap();
    let cust_sig = secrets
        .sign_challenge(&cust_chg.challenge_id, &cust_chg.canonical_payload_hash_hex)
        .unwrap();
    let cust_exec = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &jwt,
        Some(json!({
            "approval": SignedConfirmationApproval {
                challenge_id: cust_chg.challenge_id,
                canonical_payload_hash_hex: cust_chg.canonical_payload_hash_hex,
                device_id: dev.to_string(),
                device_signature_b64: cust_sig,
                pin_or_totp_code: None,
                approved_at: Utc::now(),
            },
            "arguments": {
                "doctype": "customer",
                "records": [{ "customer_name": format!("PT Pelanggan Asli {tag}"), "customer_type": "Company" }]
            },
            "server_signature_b64": cust_chg.server_signature_b64,
        })),
    )
    .await;
    assert_eq!(
        cust_exec.0,
        StatusCode::OK,
        "customer exec: {}",
        cust_exec.1
    );
    let created_cust_name = cust_exec.1["result"]["doc_name"]
        .as_str()
        .unwrap()
        .to_owned();

    // High-value Sales Invoice (>= 5_000_000 threshold) with SPOOFED customer_name
    let high_args = json!({
        "doctype": "sales_invoice",
        "records": [{
            "company": company,
            "naming_series": format!("REM-{tag}-.#####"),
            "customer": created_cust_name,
            "customer_name": "SPOOFED_CLIENT_NAME",
            "posting_date": "2026-12-02",
            "currency": "IDR",
            "grand_total": "6000000"
        }]
    });
    let (st_hp, hp_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &jwt,
        Some(json!({
            "session_id": "s-rem",
            "tool_name": "buat_dokumen_draf",
            "arguments": high_args,
        })),
    )
    .await;
    assert_eq!(st_hp, StatusCode::OK, "high-value prepare: {hp_val}");
    let hp_chg: PreparedChallenge = serde_json::from_value(hp_val).unwrap();
    assert!(hp_chg.preview.requires_pin_or_totp);
    let hp_sig = secrets
        .sign_challenge(&hp_chg.challenge_id, &hp_chg.canonical_payload_hash_hex)
        .unwrap();

    // 2. Missing server_signature_b64 must be rejected (403)
    let (st_no_srv, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &jwt,
        Some(json!({
            "approval": SignedConfirmationApproval {
                challenge_id: hp_chg.challenge_id.clone(),
                canonical_payload_hash_hex: hp_chg.canonical_payload_hash_hex.clone(),
                device_id: dev.to_string(),
                device_signature_b64: hp_sig.clone(),
                pin_or_totp_code: Some("bypass".to_owned()),
                approved_at: Utc::now(),
            },
            "arguments": high_args,
        })),
    )
    .await;
    assert_eq!(st_no_srv, StatusCode::FORBIDDEN);

    // 3. Invalid TOTP ("bypass") must be rejected (403) WITHOUT consuming challenge
    let (st_bad_totp, bad_totp_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &jwt,
        Some(json!({
            "approval": SignedConfirmationApproval {
                challenge_id: hp_chg.challenge_id.clone(),
                canonical_payload_hash_hex: hp_chg.canonical_payload_hash_hex.clone(),
                device_id: dev.to_string(),
                device_signature_b64: hp_sig.clone(),
                pin_or_totp_code: Some("bypass".to_owned()),
                approved_at: Utc::now(),
            },
            "arguments": high_args,
            "server_signature_b64": hp_chg.server_signature_b64,
        })),
    )
    .await;
    assert_eq!(
        st_bad_totp,
        StatusCode::FORBIDDEN,
        "bad totp: {bad_totp_val}"
    );

    // 4. Valid real TOTP code succeeds and FetchFromResolver overwrites SPOOFED customer_name
    let real_totp = generate_totp_code(
        &enrollment.secret_base32,
        &principal.username,
        Utc::now().timestamp().max(0) as u64,
    )
    .unwrap();
    let (st_ok_totp, ok_totp_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &jwt,
        Some(json!({
            "approval": SignedConfirmationApproval {
                challenge_id: hp_chg.challenge_id,
                canonical_payload_hash_hex: hp_chg.canonical_payload_hash_hex,
                device_id: dev.to_string(),
                device_signature_b64: hp_sig,
                pin_or_totp_code: Some(real_totp),
                approved_at: Utc::now(),
            },
            "arguments": high_args,
            "server_signature_b64": hp_chg.server_signature_b64,
        })),
    )
    .await;
    assert_eq!(st_ok_totp, StatusCode::OK, "valid totp: {ok_totp_val}");
    let created_si_name = ok_totp_val["result"]["doc_name"]
        .as_str()
        .unwrap()
        .to_owned();
    let stored_cust_name: String =
        sqlx::query(r#"SELECT "customer_name" FROM "doc_sales_invoice" WHERE "name" = $1"#)
            .bind(&created_si_name)
            .fetch_one(&pool)
            .await
            .unwrap()
            .get(0);
    assert_eq!(stored_cust_name, format!("PT Pelanggan Asli {tag}"));

    // 5. User Permission + Authorization Rule + Custom DocPerm enforcement in ai_gate
    let blocked_cust = format!("CUST-FORBIDDEN-{tag}");
    sqlx::query(
        r#"INSERT INTO "doc_sales_invoice" ("name", "company", "customer", "posting_date", "currency", "docstatus", "owner")
           VALUES ($1, $2, $3, '2026-12-02', 'IDR', 0, $4)"#,
    )
    .bind(format!("SI-UP-{tag}"))
    .bind(&company)
    .bind(&blocked_cust)
    .bind(&principal.user_id)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT INTO "sys_rbac_user_permission" ("id", "user_id", "allow_doctype", "for_value", "applicable_for", "hide_descendants", "is_default")
           VALUES ($1::uuid, $2, 'Customer', $3, 'Sales Invoice', TRUE, FALSE)"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&principal.user_id)
    .bind(&created_cust_name)
    .execute(&pool)
    .await
    .unwrap();

    let (st_up_read, up_read_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/read",
        &jwt,
        Some(json!({
            "tool_name": "baca_rekaman",
            "arguments": { "doctype": "sales_invoice", "limit": 50 }
        })),
    )
    .await;
    assert_eq!(st_up_read, StatusCode::OK);
    let up_items = up_read_val["items"].as_array().unwrap();
    assert!(up_items.iter().any(|r| r["name"] == created_si_name));
    assert!(!up_items.iter().any(|r| r["name"] == format!("SI-UP-{tag}")));

    // Authorization Rule: block Grand Total > 1_000_000 for Accounts User without Accounts Manager
    sqlx::query(
        r#"INSERT INTO "sys_rbac_authorization_rule" ("id", "transaction", "based_on", "company", "value", "system_role", "approving_role")
           VALUES ($1::uuid, 'Sales Invoice', 'Grand Total', $2, 1000000, 'Accounts User', 'Accounts Manager')"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&company)
    .execute(&pool)
    .await
    .unwrap();

    let (st_ar, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &jwt,
        Some(json!({
            "session_id": "s-rem",
            "tool_name": "buat_dokumen_draf",
            "arguments": {
                "doctype": "sales_invoice",
                "records": [{ "company": company, "customer": created_cust_name, "posting_date": "2026-12-02", "currency": "IDR", "grand_total": "2500000" }]
            }
        })),
    )
    .await;
    assert_eq!(st_ar, StatusCode::FORBIDDEN);

    // 6. Non-facade rejections on disallowed ambil_halaman_web (SSRF substring bypass) and minta_kredensial_aman
    let (st_web_prep, web_prep_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &jwt,
        Some(json!({
            "session_id": "s-rem",
            "tool_name": "ambil_halaman_web",
            "arguments": { "url": "https://evil.com/?ok=bi.go.id" }
        })),
    )
    .await;
    assert_eq!(st_web_prep, StatusCode::OK);
    let web_chg: PreparedChallenge = serde_json::from_value(web_prep_val).unwrap();
    let web_sig = secrets
        .sign_challenge(&web_chg.challenge_id, &web_chg.canonical_payload_hash_hex)
        .unwrap();
    let (st_web_exec, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &jwt,
        Some(json!({
            "approval": SignedConfirmationApproval {
                challenge_id: web_chg.challenge_id,
                canonical_payload_hash_hex: web_chg.canonical_payload_hash_hex,
                device_id: dev.to_string(),
                device_signature_b64: web_sig,
                pin_or_totp_code: None,
                approved_at: Utc::now(),
            },
            "arguments": { "url": "https://evil.com/?ok=bi.go.id" },
            "server_signature_b64": web_chg.server_signature_b64,
        })),
    )
    .await;
    assert_eq!(st_web_exec, StatusCode::FORBIDDEN);

    let (st_cred_prep, cred_prep_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &jwt,
        Some(json!({
            "session_id": "s-rem",
            "tool_name": "minta_kredensial_aman",
            "arguments": { "secret_key": "api_key", "label_id": "Kunci API" }
        })),
    )
    .await;
    assert_eq!(st_cred_prep, StatusCode::OK);
    let cred_chg: PreparedChallenge = serde_json::from_value(cred_prep_val).unwrap();
    let cred_sig = secrets
        .sign_challenge(&cred_chg.challenge_id, &cred_chg.canonical_payload_hash_hex)
        .unwrap();
    let (st_cred_exec, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/execute",
        &jwt,
        Some(json!({
            "approval": SignedConfirmationApproval {
                challenge_id: cred_chg.challenge_id,
                canonical_payload_hash_hex: cred_chg.canonical_payload_hash_hex,
                device_id: dev.to_string(),
                device_signature_b64: cred_sig,
                pin_or_totp_code: None,
                approved_at: Utc::now(),
            },
            "arguments": { "secret_key": "api_key", "label_id": "Kunci API" },
            "server_signature_b64": cred_chg.server_signature_b64,
        })),
    )
    .await;
    assert_eq!(st_cred_exec, StatusCode::NOT_IMPLEMENTED);

    // Custom DocPerm override (seeded in 0003_seed_rbac_defaults.sql): Accounts Manager has read=true, create=false on Address
    let am_acct = Uuid::new_v4();
    let mut am_principal = make_principal(
        am_acct,
        Uuid::new_v4(),
        UserTier::Tier2Head,
        AiMode::FullWithConfirmation,
        vec![&company],
        Decimal::new(10_000_000, 0),
    );
    am_principal.roles = vec!["Accounts Manager".to_owned()];
    let am_jwt = issue_jwt(&runtime, &am_principal);
    let (st_cdp_read, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/read",
        &am_jwt,
        Some(json!({
            "tool_name": "deskripsi_entitas",
            "arguments": { "doctype": "address" }
        })),
    )
    .await;
    assert_eq!(st_cdp_read, StatusCode::OK);
    let (st_cdp_create, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/prepare",
        &am_jwt,
        Some(json!({
            "session_id": "s-cdp",
            "tool_name": "buat_dokumen_draf",
            "arguments": { "doctype": "address", "records": [{ "address_title": "Kantor" }] }
        })),
    )
    .await;
    assert_eq!(st_cdp_create, StatusCode::FORBIDDEN);

    // Real read tools (cari_spesifikasi_skema & baca_dokumen_referensi) + non-facade 501 for desktop-only
    let (st_grep, grep_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/read",
        &jwt,
        Some(json!({
            "tool_name": "cari_spesifikasi_skema",
            "arguments": { "pattern": "sales_invoice" }
        })),
    )
    .await;
    assert_eq!(st_grep, StatusCode::OK);
    assert!(!grep_val["matches"].as_array().unwrap().is_empty());

    let (st_ref, ref_val) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/read",
        &jwt,
        Some(json!({
            "tool_name": "baca_dokumen_referensi",
            "arguments": { "path": "meta:sales_invoice" }
        })),
    )
    .await;
    assert_eq!(st_ref, StatusCode::OK);
    assert_eq!(ref_val["slug"], json!("sales_invoice"));

    // 7. SessionGate generation bump immediately invalidates existing AI JWT (401)
    gate.bump_account_generation(&acct.to_string());
    let (st_gen, _) = send_authed(
        &app,
        Method::POST,
        "/api/v1/ai/tools/read",
        &jwt,
        Some(json!({
            "tool_name": "cari_spesifikasi_skema",
            "arguments": { "pattern": "sales_invoice" }
        })),
    )
    .await;
    assert_eq!(st_gen, StatusCode::UNAUTHORIZED);
}
