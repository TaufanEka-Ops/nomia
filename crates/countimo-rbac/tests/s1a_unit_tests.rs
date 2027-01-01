use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64_STD;
use chrono::{Duration, TimeZone, Utc};
use countimo_metadata::{
    AreaNav, AutonameMode, AutonameRule, DocPermSpec, DoctypeSpec, EntityKind, FieldOptions,
    FieldSpec, FieldType,
};
use countimo_rbac::auth_service::ACCESS_TOKEN_TTL_SECONDS;
use countimo_rbac::store::{
    AuthAccountRecord, AuthorizationRuleRecord, CustomDocPermRecord, ModuleProfileRecord,
    RegistrationCodeRecord,
};
use countimo_rbac::{
    AuthService, AuthStore, BootstrapRequest, FixedClock, InMemoryAuthStore, LoginRequest,
    PolicyGate, RbacError, RegisterWithCodeRequest, RequestContext, RlsCompiler, SessionGate,
    SessionStatus, UserPermissionScope, generate_registration_code,
};
use countimo_types::{
    AiAccountPolicy, AiMode, AuthPrincipal, KillSwitchState, PermissionAction, UserTier,
};
use ed25519_dalek::{Signer, SigningKey};
use rand::RngCore;
use rand::rngs::OsRng;
use rust_decimal::Decimal;
use serde_json::{Map, json};
use totp_rs::{Algorithm as TotpAlgorithm, Secret, TOTP};

fn new_device_keypair() -> (SigningKey, String) {
    let mut seed = [0u8; 32];
    OsRng.fill_bytes(&mut seed);
    let sk = SigningKey::from_bytes(&seed);
    let pk_b64 = B64_STD.encode(sk.verifying_key().as_bytes());
    (sk, pk_b64)
}

fn sign_challenge(sk: &SigningKey, msg: &str) -> String {
    let sig = sk.sign(msg.as_bytes());
    B64_STD.encode(sig.to_bytes())
}

fn totp_code_at(secret_b32: &str, username: &str, ts: i64) -> String {
    let bytes = Secret::Encoded(secret_b32.to_owned()).to_bytes().unwrap();
    let totp = TOTP::new(
        TotpAlgorithm::SHA1,
        6,
        1,
        30,
        bytes,
        Some("Nomia".to_owned()),
        username.to_owned(),
    )
    .unwrap();
    totp.generate(ts as u64)
}

fn sample_doctype_spec(name: &str, module: &str) -> DoctypeSpec {
    DoctypeSpec {
        slug: name.to_lowercase().replace(' ', "_"),
        name: name.to_owned(),
        label_id: name.to_owned(),
        module: module.to_owned(),
        area_nav: AreaNav::Penjualan,
        kind: EntityKind::Submittable,
        autoname: AutonameRule {
            mode: AutonameMode::NamingSeries,
            pattern: None,
            field: None,
            series_options: vec![],
        },
        tree_parent_field: None,
        title_field: None,
        search_fields: vec![],
        summary_hint_id: String::new(),
        glossary_key: None,
        is_virtual_doctype: false,
        permissions: vec![
            DocPermSpec {
                role: "Stock User".to_owned(),
                permlevel: 0,
                if_owner: false,
                read: true,
                write: true,
                create: true,
                ..Default::default()
            },
            DocPermSpec {
                role: "Stock Manager".to_owned(),
                permlevel: 1,
                if_owner: false,
                read: true,
                write: true,
                submit: true,
                ..Default::default()
            },
        ],
        fields: vec![
            FieldSpec {
                fieldname: "company".to_owned(),
                fieldtype: FieldType::Link,
                label_id: "Perusahaan".to_owned(),
                glossary_key: None,
                hint_awam: None,
                show_inline_helper: false,
                options: FieldOptions {
                    link_target: Some("Company".to_owned()),
                    ..Default::default()
                },
                default_value: None,
                reqd: true,
                unique: false,
                read_only: false,
                hidden: false,
                allow_on_submit: false,
                in_list_view: true,
                in_standard_filter: false,
                is_virtual: false,
                is_custom_overlay: false,
                permlevel: 0,
                fetch_from: None,
                depends_on: None,
                mandatory_depends_on: None,
                read_only_depends_on: None,
            },
            FieldSpec {
                fieldname: "set_warehouse".to_owned(),
                fieldtype: FieldType::Link,
                label_id: "Gudang".to_owned(),
                glossary_key: None,
                hint_awam: None,
                show_inline_helper: false,
                options: FieldOptions {
                    link_target: Some("Warehouse".to_owned()),
                    ..Default::default()
                },
                default_value: None,
                reqd: false,
                unique: false,
                read_only: false,
                hidden: false,
                allow_on_submit: false,
                in_list_view: false,
                in_standard_filter: false,
                is_virtual: false,
                is_custom_overlay: false,
                permlevel: 0,
                fetch_from: None,
                depends_on: None,
                mandatory_depends_on: None,
                read_only_depends_on: None,
            },
            FieldSpec {
                fieldname: "valuation_rate".to_owned(),
                fieldtype: FieldType::Currency,
                label_id: "HPP".to_owned(),
                glossary_key: None,
                hint_awam: None,
                show_inline_helper: false,
                options: FieldOptions::default(),
                default_value: None,
                reqd: false,
                unique: false,
                read_only: false,
                hidden: false,
                allow_on_submit: false,
                in_list_view: false,
                in_standard_filter: false,
                is_virtual: false,
                is_custom_overlay: false,
                permlevel: 1,
                fetch_from: None,
                depends_on: None,
                mandatory_depends_on: None,
                read_only_depends_on: None,
            },
            FieldSpec {
                fieldname: "margin_secret".to_owned(),
                fieldtype: FieldType::Currency,
                label_id: "Margin Rahasia".to_owned(),
                glossary_key: None,
                hint_awam: None,
                show_inline_helper: false,
                options: FieldOptions::default(),
                default_value: None,
                reqd: false,
                unique: false,
                read_only: false,
                hidden: false,
                allow_on_submit: false,
                in_list_view: false,
                in_standard_filter: false,
                is_virtual: false,
                is_custom_overlay: false,
                permlevel: 2,
                fetch_from: None,
                depends_on: None,
                mandatory_depends_on: None,
                read_only_depends_on: None,
            },
        ],
    }
}

#[tokio::test]
async fn s1a_1_tier0_bootstrap_loopback_totp_recovery_and_lock_invariants() {
    let fixed_now = Utc.with_ymd_and_hms(2026, 12, 2, 12, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(fixed_now));
    let store = Arc::new(InMemoryAuthStore::new());
    let auth = AuthService::new(store.clone(), clock.clone());

    let setup_token = auth
        .issue_setup_token(None)
        .await
        .expect("issue setup token");
    let enrollment = auth.generate_totp_enrollment("admin_server").unwrap();
    let code = totp_code_at(
        &enrollment.secret_base32,
        "admin_server",
        fixed_now.timestamp(),
    );
    let (server_sk, server_pk_b64) = new_device_keypair();

    // 1. Non-loopback or proxy header MUST fail
    let non_loopback = RequestContext::from_socket("192.168.1.50".parse().unwrap(), false);
    let err = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token: setup_token.clone(),
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                security_pin: None,
                totp_code: Some(code.clone()),
                totp_secret_b32: Some(enrollment.secret_base32.clone()),
                device_name: "PC Server Kasir".into(),
                device_public_key_ed25519_b64: server_pk_b64.clone(),
                device_id: Some("srv-dev-1".into()),
            },
            non_loopback,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, RbacError::Forbidden(_)));

    let proxied_loopback = RequestContext::from_socket("127.0.0.1".parse().unwrap(), true);
    let err = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token: setup_token.clone(),
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                security_pin: None,
                totp_code: Some(code.clone()),
                totp_secret_b32: Some(enrollment.secret_base32.clone()),
                device_name: "PC Server Kasir".into(),
                device_public_key_ed25519_b64: server_pk_b64.clone(),
                device_id: Some("srv-dev-1".into()),
            },
            proxied_loopback,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, RbacError::Forbidden(_)));

    // 2. Wrong setup token fails
    let err = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token: "token-salah".into(),
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                security_pin: None,
                totp_code: Some(code.clone()),
                totp_secret_b32: Some(enrollment.secret_base32.clone()),
                device_name: "PC Server Kasir".into(),
                device_public_key_ed25519_b64: server_pk_b64.clone(),
                device_id: Some("srv-dev-1".into()),
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, RbacError::Unauthorized(_)));

    // 3. Valid loopback bootstrap succeeds, emits 8 recovery codes, and locks permanently
    let resp = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token: setup_token.clone(),
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                security_pin: None,
                totp_code: Some(code.clone()),
                totp_secret_b32: Some(enrollment.secret_base32.clone()),
                device_name: "PC Server Kasir".into(),
                device_public_key_ed25519_b64: server_pk_b64.clone(),
                device_id: Some("srv-dev-1".into()),
            },
            RequestContext::loopback(),
        )
        .await
        .expect("valid tier0 bootstrap");
    assert_eq!(resp.principal.tier, UserTier::Tier0AdminServer);
    assert_eq!(resp.recovery_codes.len(), 8);
    assert!(store.get_bootstrap_state().await.unwrap().is_locked);

    // 4. Second bootstrap attempt is permanently rejected
    let err2 = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token,
                username: "attacker".into(),
                password: "SangatKuat!2026".into(),
                security_pin: None,
                totp_code: Some(code),
                totp_secret_b32: Some(enrollment.secret_base32.clone()),
                device_name: "Evil".into(),
                device_public_key_ed25519_b64: server_pk_b64,
                device_id: None,
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap_err();
    assert!(matches!(err2, RbacError::Conflict(_)));

    // 5. Daily Tier 0 login requires loopback + no proxy + TOTP/recovery + Server Device Key signature
    let totp_now = totp_code_at(
        &enrollment.secret_base32,
        "admin_server",
        fixed_now.timestamp(),
    );

    // Missing device signature fails
    let ch_nosig = auth.issue_auth_challenge("login").unwrap().challenge;
    let err_nosig = auth
        .login(
            LoginRequest {
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                totp_code: Some(totp_now.clone()),
                recovery_code: None,
                device_id: "srv-dev-1".into(),
                device_signature_b64: None,
                challenge: Some(ch_nosig),
                device_name: None,
                device_public_key_ed25519_b64: None,
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap_err();
    assert!(matches!(err_nosig, RbacError::Unauthorized(_)));

    // Login using single-use recovery code succeeds once, fails on second use
    let rec_code = resp.recovery_codes[0].clone();
    let ch_rec1 = auth.issue_auth_challenge("login").unwrap().challenge;
    let sig_rec1 = sign_challenge(&server_sk, &ch_rec1);
    let login_ok = auth
        .login(
            LoginRequest {
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                totp_code: None,
                recovery_code: Some(rec_code.clone()),
                device_id: "srv-dev-1".into(),
                device_signature_b64: Some(sig_rec1.clone()),
                challenge: Some(ch_rec1.clone()),
                device_name: None,
                device_public_key_ed25519_b64: None,
            },
            RequestContext::loopback(),
        )
        .await
        .expect("login with recovery code");
    let verified = auth
        .verify_access_token(&login_ok.tokens.access_token)
        .expect("jwt verified");
    assert_eq!(verified.username, "admin_server");

    // Replaying the exact same challenge & signature MUST fail
    let replay_ch_err = auth
        .login(
            LoginRequest {
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                totp_code: Some(totp_now),
                recovery_code: None,
                device_id: "srv-dev-1".into(),
                device_signature_b64: Some(sig_rec1),
                challenge: Some(ch_rec1),
                device_name: None,
                device_public_key_ed25519_b64: None,
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap_err();
    assert!(matches!(replay_ch_err, RbacError::Unauthorized(_)));

    let ch_rec2 = auth.issue_auth_challenge("login").unwrap().challenge;
    let sig_rec2 = sign_challenge(&server_sk, &ch_rec2);
    let reuse_rec = auth
        .login(
            LoginRequest {
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                totp_code: None,
                recovery_code: Some(rec_code),
                device_id: "srv-dev-1".into(),
                device_signature_b64: Some(sig_rec2),
                challenge: Some(ch_rec2),
                device_name: None,
                device_public_key_ed25519_b64: None,
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap_err();
    assert!(matches!(reuse_rec, RbacError::Unauthorized(_)));
}

#[tokio::test]
async fn s1a_1_lockout_backoff_jwt_expiry_and_refresh_reuse_detection() {
    let fixed_now = Utc.with_ymd_and_hms(2026, 12, 2, 12, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(fixed_now));
    let store = Arc::new(InMemoryAuthStore::new());
    let gate = Arc::new(SessionGate::new());
    let mut seed = [7u8; 32];
    let sk = SigningKey::from_bytes(&seed);
    seed.fill(0);
    let auth = AuthService::with_dependencies(
        store.clone(),
        clock.clone(),
        gate.clone(),
        sk,
        Arc::new(countimo_rbac::Ed25519DeviceKeyVerifier),
    );

    let pw_hash = auth.hash_password("RahasiaStaf#2026").await.unwrap();
    let (dev_sk, dev_pk_b64) = new_device_keypair();
    let budi_acc_id = uuid::Uuid::new_v4().to_string();
    store
        .create_account(AuthAccountRecord {
            auth_account_id: budi_acc_id.clone(),
            user_id: "budi@umkm.id".into(),
            username: "budi".into(),
            password_hash: pw_hash,
            security_pin_hash: None,
            tier: UserTier::Tier3Staff,
            totp_secret_enc: None,
            totp_enabled: false,
            recovery_code_hashes: vec![],
            failed_attempts: 0,
            locked_until: None,
            is_active: true,
            roles: vec!["Sales User".into()],
            module_profile: None,
            allowed_companies: vec!["PT Demo".into()],
            ai_policy: AiAccountPolicy {
                ai_enabled: true,
                ai_mode: AiMode::DraftOnly,
                ..Default::default()
            },
            last_login_at: None,
            created_at: fixed_now,
            updated_at: fixed_now,
        })
        .await
        .unwrap();
    store
        .upsert_device_session(countimo_rbac::DeviceSessionRecord {
            session_id: uuid::Uuid::new_v4().to_string(),
            auth_account_id: budi_acc_id,
            device_id: "desktop-budi".into(),
            device_name: "Laptop Kasir".into(),
            public_key_ed25519_b64: dev_pk_b64.clone(),
            fingerprint_sha256: "fp-budi".into(),
            is_server_device: false,
            revoked: false,
            revoked_at: None,
            last_ip: None,
            last_seen_at: Some(fixed_now),
            created_at: fixed_now,
        })
        .await
        .unwrap();

    // 5 failed attempts trigger exponential backoff lockout (30s)
    for attempt in 1..=5 {
        let err = auth
            .login(
                LoginRequest {
                    username: "budi".into(),
                    password: "SalahPassword".into(),
                    totp_code: None,
                    recovery_code: None,
                    device_id: "desktop-budi".into(),
                    device_signature_b64: None,
                    challenge: None,
                    device_name: Some("Laptop Kasir".into()),
                    device_public_key_ed25519_b64: Some(dev_pk_b64.clone()),
                },
                RequestContext::from_socket("192.168.1.25".parse().unwrap(), false),
            )
            .await
            .unwrap_err();
        if attempt < 5 {
            assert!(matches!(err, RbacError::Unauthorized(_)));
        } else {
            assert!(matches!(err, RbacError::TooManyRequests(_)));
        }
    }

    // Even correct password is blocked while locked
    let locked_err = auth
        .login(
            LoginRequest {
                username: "budi".into(),
                password: "RahasiaStaf#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "desktop-budi".into(),
                device_signature_b64: None,
                challenge: None,
                device_name: Some("Laptop Kasir".into()),
                device_public_key_ed25519_b64: Some(dev_pk_b64.clone()),
            },
            RequestContext::from_socket("192.168.1.25".parse().unwrap(), false),
        )
        .await
        .unwrap_err();
    assert!(matches!(locked_err, RbacError::TooManyRequests(_)));

    // Advance clock past 30s backoff -> login succeeds with server-issued challenge + device signature
    clock.advance(Duration::seconds(31));
    let login_ch = auth.issue_auth_challenge("login").unwrap().challenge;
    let login_sig = sign_challenge(&dev_sk, &login_ch);
    let login1 = auth
        .login(
            LoginRequest {
                username: "budi".into(),
                password: "RahasiaStaf#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "desktop-budi".into(),
                device_signature_b64: Some(login_sig),
                challenge: Some(login_ch),
                device_name: Some("Laptop Kasir".into()),
                device_public_key_ed25519_b64: Some(dev_pk_b64),
            },
            RequestContext::from_socket("192.168.1.25".parse().unwrap(), false),
        )
        .await
        .expect("login after backoff expires");

    // Refresh token rotation
    let rotated = auth
        .refresh(
            &login1.tokens.refresh_token,
            RequestContext::from_socket("192.168.1.25".parse().unwrap(), false),
        )
        .await
        .expect("valid refresh rotation");
    assert_ne!(rotated.tokens.refresh_token, login1.tokens.refresh_token);

    // Replaying old refresh token triggers reuse detection & revokes entire session
    let replay_err = auth
        .refresh(
            &login1.tokens.refresh_token,
            RequestContext::from_socket("192.168.1.25".parse().unwrap(), false),
        )
        .await
        .unwrap_err();
    assert!(matches!(replay_err, RbacError::Unauthorized(_)));
    assert_eq!(
        gate.check(
            &rotated.principal.session_id,
            &rotated.principal.auth_account_id
        ),
        SessionStatus::Revoked
    );

    // New rotated refresh token is ALSO invalid now because family was revoked
    let family_dead = auth
        .refresh(
            &rotated.tokens.refresh_token,
            RequestContext::from_socket("192.168.1.25".parse().unwrap(), false),
        )
        .await
        .unwrap_err();
    assert!(matches!(family_dead, RbacError::Unauthorized(_)));

    let logs = store.list_audit_logs(20).await.unwrap();
    assert!(
        logs.iter()
            .any(|l| l.event_type == "REFRESH_REUSE_DETECTED")
    );

    // JWT expiry check (15 minutes TTL)
    clock.advance(Duration::seconds((ACCESS_TOKEN_TTL_SECONDS + 1) as i64));
    let expired = auth
        .verify_access_token(&rotated.tokens.access_token)
        .unwrap_err();
    assert!(matches!(expired, RbacError::Unauthorized(_)));
}

#[tokio::test]
async fn s1a_2_policy_gate_custom_docperm_override_module_profile_and_rls_compiler() {
    let store = Arc::new(InMemoryAuthStore::new());
    let address_spec = sample_doctype_spec("Address", "Contacts");
    let stock_entry_spec = sample_doctype_spec("Stock Entry", "Stock");

    // Seed Custom DocPerm on Address (Decision 2C full override)
    store
        .upsert_custom_docperm(CustomDocPermRecord {
            id: "cdp_address_accounts_mgr_0".into(),
            parent: "Address".into(),
            perm: DocPermSpec {
                role: "Accounts Manager".into(),
                permlevel: 0,
                if_owner: false,
                read: true,
                write: false,
                create: false,
                ..Default::default()
            },
        })
        .await
        .unwrap();
    store
        .upsert_custom_docperm(CustomDocPermRecord {
            id: "cdp_address_accounts_mgr_1".into(),
            parent: "Address".into(),
            perm: DocPermSpec {
                role: "Accounts Manager".into(),
                permlevel: 1,
                if_owner: false,
                read: true,
                write: true,
                export: true,
                ..Default::default()
            },
        })
        .await
        .unwrap();
    store
        .upsert_custom_docperm(CustomDocPermRecord {
            id: "cdp_address_all_0".into(),
            parent: "Address".into(),
            perm: DocPermSpec {
                role: "All".into(),
                permlevel: 0,
                if_owner: true,
                read: true,
                write: true,
                create: true,
                ..Default::default()
            },
        })
        .await
        .unwrap();

    store
        .upsert_module_profile(ModuleProfileRecord {
            module_profile_name: "Gudang Terbatas".into(),
            blocked_modules: vec!["Contacts".into()],
        })
        .await
        .unwrap();

    let tier1_sysmgr = AuthPrincipal {
        auth_account_id: "acc-t1".into(),
        user_id: "ops@umkm.id".into(),
        username: "ops".into(),
        tier: UserTier::Tier1AdminOps,
        device_id: "dev-1".into(),
        session_id: "sess-1".into(),
        roles: vec!["System Manager".into(), "Stock User".into()],
        module_profile: Some("Gudang Terbatas".into()),
        allowed_companies: vec!["PT Demo".into()],
        ai_policy: AiAccountPolicy {
            ai_enabled: true,
            ai_mode: AiMode::DraftOnly,
            max_transaction_amount_ai: Decimal::from(1_000_000),
            blocked_tools: vec!["eksekusi_kalkulasi_terbatas".into()],
            ..Default::default()
        },
    };

    // Tier 1 holding System Manager is STILL 403 on Tier 0 governance
    assert!(matches!(
        PolicyGate::require_tier0(&tier1_sysmgr),
        Err(RbacError::Forbidden(_))
    ));

    // Module Profile blocks Contacts module
    let custom_perms = store.list_custom_docperms(Some("Address")).await.unwrap();
    let mp = store.get_module_profile("Gudang Terbatas").await.unwrap();
    let blocked = PolicyGate::enforce_doctype(
        &tier1_sysmgr,
        &address_spec,
        PermissionAction::Read,
        &custom_perms,
        mp.as_ref(),
    )
    .unwrap_err();
    assert!(matches!(blocked, RbacError::Forbidden(_)));

    // Custom DocPerm full override on Address:
    // Stock User is in default DocPerm of `address_spec`, NOT in Custom DocPerm -> denied!
    let stock_only = AuthPrincipal {
        module_profile: None,
        roles: vec!["Stock User".into()],
        ..tier1_sysmgr.clone()
    };
    let dec = PolicyGate::evaluate_doctype_with_context(
        &stock_only,
        &address_spec,
        PermissionAction::Read,
        &custom_perms,
        None,
    )
    .unwrap();
    assert!(!dec.allowed);

    // `All` has if_owner=true only on Address
    let all_only = AuthPrincipal {
        roles: vec!["All".into()],
        ..stock_only.clone()
    };
    let dec_all = PolicyGate::evaluate_doctype_with_context(
        &all_only,
        &address_spec,
        PermissionAction::Read,
        &custom_perms,
        None,
    )
    .unwrap();
    assert!(dec_all.allowed);
    assert!(dec_all.if_owner_only);

    // Accounts Manager gets permlevel=1 read/write from Custom DocPerm
    let acc_mgr = AuthPrincipal {
        roles: vec!["Accounts Manager".into()],
        ..stock_only.clone()
    };
    let dec_mgr = PolicyGate::evaluate_doctype_with_context(
        &acc_mgr,
        &address_spec,
        PermissionAction::Read,
        &custom_perms,
        None,
    )
    .unwrap();
    assert!(dec_mgr.allowed);
    assert!(!dec_mgr.if_owner_only);
    assert_eq!(dec_mgr.max_readable_permlevel, 1);
    assert_eq!(dec_mgr.max_writable_permlevel, 1);

    // permlevel 1 write does NOT grant doc-level Write when permlevel 0 has write=false
    let dec_mgr_write = PolicyGate::evaluate_doctype_with_context(
        &acc_mgr,
        &address_spec,
        PermissionAction::Write,
        &custom_perms,
        None,
    )
    .unwrap();
    assert!(!dec_mgr_write.allowed);

    // permlevel redaction & write-blocking
    let mut doc = Map::new();
    doc.insert("company".into(), json!("PT Demo"));
    doc.insert("valuation_rate".into(), json!("15000"));
    doc.insert("margin_secret".into(), json!("50000"));
    RlsCompiler::redact_document_fields(&mut doc, &stock_entry_spec, 1);
    assert!(doc.contains_key("valuation_rate"));
    assert!(!doc.contains_key("margin_secret"));

    let mut bad_write = Map::new();
    bad_write.insert("valuation_rate".into(), json!("99999"));
    assert!(matches!(
        RlsCompiler::check_writable_fields(&bad_write, &stock_entry_spec, 0),
        Err(RbacError::Forbidden(_))
    ));

    // RlsCompiler: Nested-Set lft..rgt subtree expansion for Warehouse + applicable_for + if_owner
    let scopes = vec![
        UserPermissionScope {
            allow_doctype: "Warehouse".into(),
            for_values: vec!["Gudang Pusat".into()],
            applicable_for: Some("Stock Entry".into()),
            hide_descendants: false,
        },
        UserPermissionScope {
            allow_doctype: "Branch".into(),
            for_values: vec!["Cabang Bandung".into()],
            applicable_for: Some("Sales Invoice".into()),
            hide_descendants: true,
        },
    ];
    let compiled = RlsCompiler::compile_where(&stock_only, &stock_entry_spec, true, &scopes);
    assert!(compiled.sql_where_fragment.contains("\"owner\" = $1"));
    assert!(
        compiled
            .sql_where_fragment
            .contains("FROM \"doc_warehouse\" t INNER JOIN \"doc_warehouse\" p ON t.\"lft\" >= p.\"lft\" AND t.\"rgt\" <= p.\"rgt\"")
    );
    assert!(!compiled.sql_where_fragment.contains("Cabang Bandung"));
    assert_eq!(compiled.bind_values, vec!["ops@umkm.id", "Gudang Pusat"]);

    // Tier 0 super-user bypasses everything
    let tier0 = AuthPrincipal {
        tier: UserTier::Tier0AdminServer,
        roles: vec!["Administrator".into()],
        ..stock_only.clone()
    };
    let dec0 = PolicyGate::evaluate_doctype_with_context(
        &tier0,
        &address_spec,
        PermissionAction::Delete,
        &custom_perms,
        mp.as_ref(),
    )
    .unwrap();
    assert!(dec0.allowed);
    assert!(dec0.bypass_rls);
    assert_eq!(dec0.max_readable_permlevel, u32::MAX);
    assert!(
        RlsCompiler::compile_where(&tier0, &stock_entry_spec, true, &scopes)
            .sql_where_fragment
            .is_empty()
    );

    // AuthorizationRule & AiAccountPolicy
    let rules = vec![AuthorizationRuleRecord {
        id: uuid::Uuid::new_v4().to_string(),
        transaction: "Sales Invoice".into(),
        based_on: "Grand Total".into(),
        company: Some("PT Demo".into()),
        value: Decimal::from(5_000_000),
        system_role: Some("Stock User".into()),
        system_user: None,
        approving_role: Some("Accounts Manager".into()),
        approving_user: None,
    }];
    assert!(matches!(
        PolicyGate::check_authorization_rules(
            &stock_only,
            "Sales Invoice",
            Some("PT Demo"),
            Some(Decimal::from(7_500_000)),
            None,
            &rules
        ),
        Err(RbacError::Forbidden(_))
    ));
    assert!(
        PolicyGate::check_ai_policy(
            &tier1_sysmgr,
            "buat_dokumen_draf",
            true,
            true,
            Some(Decimal::from(500_000))
        )
        .is_err()
    );
    assert!(
        PolicyGate::check_ai_policy(
            &tier1_sysmgr,
            "buat_dokumen_draf",
            true,
            false,
            Some(Decimal::from(2_000_000))
        )
        .is_err()
    );
    assert!(
        PolicyGate::check_ai_policy(
            &tier1_sysmgr,
            "buat_dokumen_draf",
            true,
            false,
            Some(Decimal::from(500_000))
        )
        .is_ok()
    );

    // SessionGate kill switch check
    let gate = SessionGate::new();
    gate.set_kill_switch(KillSwitchState {
        global_disabled: false,
        disabled_accounts: vec!["acc-t1".into()],
        ..Default::default()
    });
    assert_eq!(gate.check("sess-1", "acc-t1"), SessionStatus::KillSwitched);
}

#[tokio::test]
async fn s1a_3_registration_code_atomic_signature_policy_and_rate_limit() {
    let store = Arc::new(InMemoryAuthStore::new());
    let now = Utc.with_ymd_and_hms(2026, 12, 23, 10, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(now));
    let gate = Arc::new(SessionGate::new());
    let auth = AuthService::with_key_hex_and_gate(store.clone(), clock.clone(), gate.clone(), None);

    let active_code = generate_registration_code();
    assert!(active_code.starts_with("CT-") && active_code.len() == 12);

    store
        .create_registration_code(RegistrationCodeRecord {
            code_id: "code-active".into(),
            code: active_code.clone(),
            label: "Kasir Cabang".into(),
            default_tier: UserTier::Tier3Staff,
            roles: vec!["All".into(), "Desk User".into()],
            allowed_companies: vec!["PT Demo".into()],
            max_uses: 2,
            used_count: 0,
            is_active: true,
            expires_at: Some(now + Duration::hours(2)),
            created_by: None,
            created_at: now,
        })
        .await
        .unwrap();

    store
        .create_registration_code(RegistrationCodeRecord {
            code_id: "code-revoked".into(),
            code: "CT-REVK-0001".into(),
            label: "Dicabut".into(),
            default_tier: UserTier::Tier3Staff,
            roles: vec!["All".into()],
            allowed_companies: vec![],
            max_uses: 5,
            used_count: 0,
            is_active: false,
            expires_at: None,
            created_by: None,
            created_at: now,
        })
        .await
        .unwrap();

    store
        .create_registration_code(RegistrationCodeRecord {
            code_id: "code-expired".into(),
            code: "CT-EXPD-0001".into(),
            label: "Kedaluwarsa".into(),
            default_tier: UserTier::Tier3Staff,
            roles: vec!["All".into()],
            allowed_companies: vec![],
            max_uses: 5,
            used_count: 0,
            is_active: true,
            expires_at: Some(now - Duration::minutes(1)),
            created_by: None,
            created_at: now - Duration::hours(1),
        })
        .await
        .unwrap();

    let (sk1, pk1) = new_device_keypair();
    let ctx_pc1 = RequestContext::from_socket("192.168.1.50".parse().unwrap(), false);
    let challenge1 = format!("countimo-register:{active_code}:pc-kasir-1");
    let sig1 = sign_challenge(&sk1, &challenge1);

    // 1. Short password rejected (< 8 chars)
    let short_pw = auth
        .register_with_code(
            RegisterWithCodeRequest {
                registration_code: active_code.clone(),
                username: "kasir1".into(),
                password: "short".into(),
                device_name: "PC Kasir 1".into(),
                device_id: "pc-kasir-1".into(),
                device_public_key_ed25519_b64: pk1.clone(),
                device_signature_b64: Some(sig1.clone()),
                challenge: Some(challenge1.clone()),
            },
            ctx_pc1.clone(),
        )
        .await
        .unwrap_err();
    assert!(matches!(short_pw, RbacError::Validation(_)));

    // 2. Missing Ed25519 signature rejected
    let missing_sig = auth
        .register_with_code(
            RegisterWithCodeRequest {
                registration_code: active_code.clone(),
                username: "kasir1".into(),
                password: "Password#2026".into(),
                device_name: "PC Kasir 1".into(),
                device_id: "pc-kasir-1".into(),
                device_public_key_ed25519_b64: pk1.clone(),
                device_signature_b64: None,
                challenge: Some(challenge1.clone()),
            },
            ctx_pc1.clone(),
        )
        .await
        .unwrap_err();
    assert!(matches!(missing_sig, RbacError::Unauthorized(_)));

    // 3. Valid registration succeeds, sets totp_enabled=false, consumes 1/2 quota
    let challenge1 = auth.issue_auth_challenge("register").unwrap().challenge;
    let sig1 = sign_challenge(&sk1, &challenge1);
    let reg1 = auth
        .register_with_code(
            RegisterWithCodeRequest {
                registration_code: active_code.to_lowercase(),
                username: "kasir1".into(),
                password: "Password#2026".into(),
                device_name: "PC Kasir 1".into(),
                device_id: "pc-kasir-1".into(),
                device_public_key_ed25519_b64: pk1.clone(),
                device_signature_b64: Some(sig1),
                challenge: Some(challenge1),
            },
            ctx_pc1.clone(),
        )
        .await
        .expect("register pc1 should succeed");
    assert_eq!(reg1.principal.tier, UserTier::Tier3Staff);
    let saved_code = store
        .get_registration_code_by_code(&active_code)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(saved_code.used_count, 1);

    // 4. Daily login with username + password + server-issued nonce signature (no TOTP) succeeds
    let login_ch = auth.issue_auth_challenge("login").unwrap().challenge;
    let login_sig = sign_challenge(&sk1, &login_ch);
    let login1 = auth
        .login(
            LoginRequest {
                username: "kasir1".into(),
                password: "Password#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "pc-kasir-1".into(),
                device_signature_b64: Some(login_sig),
                challenge: Some(login_ch),
                device_name: Some("PC Kasir 1".into()),
                device_public_key_ed25519_b64: Some(pk1),
            },
            ctx_pc1.clone(),
        )
        .await
        .expect("daily login without totp should succeed");
    assert_eq!(login1.principal.username, "kasir1");

    // 5. Duplicate username rejected WITHOUT consuming quota (stays 1/2)
    let (sk2, pk2) = new_device_keypair();
    let ch2 = auth.issue_auth_challenge("register").unwrap().challenge;
    let sig2 = sign_challenge(&sk2, &ch2);
    let dup_err = auth
        .register_with_code(
            RegisterWithCodeRequest {
                registration_code: active_code.clone(),
                username: "kasir1".into(),
                password: "Password#2026".into(),
                device_name: "PC Kasir 2".into(),
                device_id: "pc-kasir-2".into(),
                device_public_key_ed25519_b64: pk2.clone(),
                device_signature_b64: Some(sig2),
                challenge: Some(ch2),
            },
            ctx_pc1.clone(),
        )
        .await
        .unwrap_err();
    assert!(matches!(dup_err, RbacError::Conflict(_)));
    assert_eq!(
        store
            .get_registration_code_by_code(&active_code)
            .await
            .unwrap()
            .unwrap()
            .used_count,
        1
    );

    // 6. Second PC succeeds (2/2), third PC rejected (quota full)
    let ch2b = auth.issue_auth_challenge("register").unwrap().challenge;
    let sig2b = sign_challenge(&sk2, &ch2b);
    auth.register_with_code(
        RegisterWithCodeRequest {
            registration_code: active_code.clone(),
            username: "kasir2".into(),
            password: "Password#2026".into(),
            device_name: "PC Kasir 2".into(),
            device_id: "pc-kasir-2".into(),
            device_public_key_ed25519_b64: pk2,
            device_signature_b64: Some(sig2b),
            challenge: Some(ch2b),
        },
        ctx_pc1,
    )
    .await
    .expect("register pc2 should fill quota");

    let (sk3, pk3) = new_device_keypair();
    let ch3 = auth.issue_auth_challenge("register").unwrap().challenge;
    let sig3 = sign_challenge(&sk3, &ch3);
    let ctx_pc3 = RequestContext::from_socket("192.168.1.52".parse().unwrap(), false);
    let full_err = auth
        .register_with_code(
            RegisterWithCodeRequest {
                registration_code: active_code.clone(),
                username: "kasir3".into(),
                password: "Password#2026".into(),
                device_name: "PC Kasir 3".into(),
                device_id: "pc-kasir-3".into(),
                device_public_key_ed25519_b64: pk3.clone(),
                device_signature_b64: Some(sig3),
                challenge: Some(ch3),
            },
            ctx_pc3.clone(),
        )
        .await
        .unwrap_err();
    assert!(matches!(full_err, RbacError::Forbidden(_)));

    // 7. Revoked and expired codes rejected
    for bad_code in ["CT-REVK-0001", "CT-EXPD-0001"] {
        let ch_bad = auth.issue_auth_challenge("register").unwrap().challenge;
        let err = auth
            .register_with_code(
                RegisterWithCodeRequest {
                    registration_code: bad_code.into(),
                    username: "kasir3".into(),
                    password: "Password#2026".into(),
                    device_name: "PC Kasir 3".into(),
                    device_id: "pc-kasir-3".into(),
                    device_public_key_ed25519_b64: pk3.clone(),
                    device_signature_b64: Some(sign_challenge(&sk3, &ch_bad)),
                    challenge: Some(ch_bad),
                },
                ctx_pc3.clone(),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, RbacError::Forbidden(_)));
    }

    // 8. Rate-limit kicks in after 10 failed code attempts from the same IP (already had 3)
    let ctx_attacker = RequestContext::from_socket("10.0.0.99".parse().unwrap(), false);
    for idx in 0..10 {
        let bad = format!("CT-NOPE-00{idx:02}");
        let ch = auth.issue_auth_challenge("register").unwrap().challenge;
        let err = auth
            .register_with_code(
                RegisterWithCodeRequest {
                    registration_code: bad,
                    username: format!("att{idx}"),
                    password: "Password#2026".into(),
                    device_name: "Attacker".into(),
                    device_id: "att".into(),
                    device_public_key_ed25519_b64: pk3.clone(),
                    device_signature_b64: Some(sign_challenge(&sk3, &ch)),
                    challenge: Some(ch),
                },
                ctx_attacker.clone(),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, RbacError::Forbidden(_)));
    }
    let ch_lim = auth.issue_auth_challenge("register").unwrap().challenge;
    let throttled = auth
        .register_with_code(
            RegisterWithCodeRequest {
                registration_code: "CT-NOPE-9999".into(),
                username: "att_lim".into(),
                password: "Password#2026".into(),
                device_name: "Attacker".into(),
                device_id: "att".into(),
                device_public_key_ed25519_b64: pk3,
                device_signature_b64: Some(sign_challenge(&sk3, &ch_lim)),
                challenge: Some(ch_lim),
            },
            ctx_attacker,
        )
        .await
        .unwrap_err();
    assert!(matches!(throttled, RbacError::TooManyRequests(_)));

    // 9. Also verify revoking active client device blocks re-login
    let sess_id = reg1.principal.session_id.clone();
    store.revoke_device_session(&sess_id, now).await.unwrap();
    let rev_ch = auth.issue_auth_challenge("login").unwrap().challenge;
    let rev_err = auth
        .login(
            LoginRequest {
                username: "kasir1".into(),
                password: "Password#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "pc-kasir-1".into(),
                device_signature_b64: Some(sign_challenge(&sk1, &rev_ch)),
                challenge: Some(rev_ch),
                device_name: Some("PC Kasir 1".into()),
                device_public_key_ed25519_b64: None,
            },
            RequestContext::from_socket("192.168.1.50".parse().unwrap(), false),
        )
        .await
        .unwrap_err();
    assert!(matches!(rev_err, RbacError::Unauthorized(_)));
}

#[tokio::test]
async fn s1a_4_pin_bootstrap_login_without_totp_and_pin_verification() {
    let fixed_now = Utc.with_ymd_and_hms(2026, 12, 24, 9, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(fixed_now));
    let store = Arc::new(InMemoryAuthStore::new());
    let auth = AuthService::new(store.clone(), clock.clone());

    let setup_token = auth
        .issue_setup_token(None)
        .await
        .expect("issue setup token");
    let (server_sk, server_pk_b64) = new_device_keypair();

    // 1. Invalid PIN format (not 6 digits) is rejected
    let bad_pin = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token: setup_token.clone(),
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                security_pin: Some("12ab56".into()),
                totp_code: None,
                totp_secret_b32: None,
                device_name: "PC Server Utama".into(),
                device_public_key_ed25519_b64: server_pk_b64.clone(),
                device_id: Some("srv-pin-1".into()),
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap_err();
    assert!(matches!(bad_pin, RbacError::Validation(_)));

    // 2. Neither PIN nor TOTP is rejected
    let empty_sec = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token: setup_token.clone(),
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                security_pin: None,
                totp_code: None,
                totp_secret_b32: None,
                device_name: "PC Server Utama".into(),
                device_public_key_ed25519_b64: server_pk_b64.clone(),
                device_id: Some("srv-pin-1".into()),
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap_err();
    assert!(matches!(empty_sec, RbacError::Validation(_)));

    // 3. Valid 6-digit PIN bootstrap succeeds with totp_enabled = false
    let resp = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token,
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                security_pin: Some("482910".into()),
                totp_code: None,
                totp_secret_b32: None,
                device_name: "PC Server Utama".into(),
                device_public_key_ed25519_b64: server_pk_b64,
                device_id: Some("srv-pin-1".into()),
            },
            RequestContext::loopback(),
        )
        .await
        .expect("pin bootstrap");
    assert_eq!(resp.principal.tier, UserTier::Tier0AdminServer);
    assert_eq!(resp.recovery_codes.len(), 8);

    let acc = store
        .get_account_by_id(&resp.principal.auth_account_id)
        .await
        .unwrap()
        .unwrap();
    assert!(!acc.totp_enabled);
    assert!(acc.security_pin_hash.is_some());

    // 4. Daily login works with Username + Password + loopback + Server Device Key (no TOTP required)
    let challenge = auth.issue_auth_challenge("login").unwrap().challenge;
    let login_ok = auth
        .login(
            LoginRequest {
                username: "admin_server".into(),
                password: "SangatKuat!2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "srv-pin-1".into(),
                device_signature_b64: Some(sign_challenge(&server_sk, &challenge)),
                challenge: Some(challenge),
                device_name: None,
                device_public_key_ed25519_b64: None,
            },
            RequestContext::loopback(),
        )
        .await
        .expect("login without totp when pin bootstrap");
    assert_eq!(login_ok.principal.username, "admin_server");

    // 5. Sensitive action PIN verification rejects missing/wrong PIN, accepts right PIN, and resets failures
    assert!(matches!(
        auth.verify_account_security_pin(&acc, None)
            .await
            .unwrap_err(),
        RbacError::Unauthorized(_)
    ));
    assert!(matches!(
        auth.verify_account_security_pin(&acc, Some("000000"))
            .await
            .unwrap_err(),
        RbacError::Unauthorized(_)
    ));
    let acc_after_one_fail = store
        .get_account_by_id(&resp.principal.auth_account_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(acc_after_one_fail.failed_attempts, 1);

    auth.verify_account_security_pin(&acc_after_one_fail, Some("482910"))
        .await
        .expect("correct 6-digit pin");
    let acc_after_ok = store
        .get_account_by_id(&resp.principal.auth_account_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(acc_after_ok.failed_attempts, 0);
    assert!(acc_after_ok.locked_until.is_none());

    // 6. Repeated wrong PIN attempts trigger temporary lockout (TooManyRequests)
    for _ in 0..4 {
        let current = store
            .get_account_by_id(&resp.principal.auth_account_id)
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(
            auth.verify_account_security_pin(&current, Some("111111"))
                .await
                .unwrap_err(),
            RbacError::Unauthorized(_)
        ));
    }
    let current = store
        .get_account_by_id(&resp.principal.auth_account_id)
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(
        auth.verify_account_security_pin(&current, Some("111111"))
            .await
            .unwrap_err(),
        RbacError::TooManyRequests(_)
    ));
    let locked = store
        .get_account_by_id(&resp.principal.auth_account_id)
        .await
        .unwrap()
        .unwrap();
    assert!(locked.locked_until.is_some());
    assert!(matches!(
        auth.verify_account_security_pin(&locked, Some("482910"))
            .await
            .unwrap_err(),
        RbacError::TooManyRequests(_)
    ));
}

fn tier1_roles_after_0048() -> Vec<String> {
    [
        "System Manager",
        "Workspace Manager",
        "All",
        "Analytics",
        "Desk User",
        "Employee",
        "Flow User",
        "Prepared Report User",
        "Accounts Manager",
        "Stock Manager",
        "Sales Manager",
        "Purchase Manager",
        "Manufacturing Manager",
        "Projects Manager",
        "Pajak Admin",
        "HR Manager",
        "Quality Manager",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn principal_with_roles(tier: UserTier, roles: Vec<String>) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: format!("acc-{tier:?}"),
        user_id: "user@umkm.id".into(),
        username: "user".into(),
        tier,
        device_id: "dev-1".into(),
        session_id: "sess-1".into(),
        roles,
        module_profile: None,
        allowed_companies: vec!["PT Demo".into()],
        ai_policy: AiAccountPolicy::default(),
    }
}

#[test]
fn tier1_operational_preset_grants_asset_project_and_child_table_access() {
    let migration = include_str!("../../../migrations/0048_rbac_tier1_operational_roles.sql");
    for role in [
        "Accounts Manager",
        "Stock Manager",
        "Sales Manager",
        "Purchase Manager",
        "Manufacturing Manager",
        "Projects Manager",
        "Pajak Admin",
        "HR Manager",
        "Quality Manager",
    ] {
        assert!(
            migration.contains(role),
            "0048 migration missing role {role}"
        );
    }
    let asset: DoctypeSpec =
        serde_json::from_str(include_str!("../../../specs/doctypes/asset.json")).unwrap();
    let project: DoctypeSpec =
        serde_json::from_str(include_str!("../../../specs/doctypes/project.json")).unwrap();
    let journal_row: DoctypeSpec = serde_json::from_str(include_str!(
        "../../../specs/doctypes/journal_entry_account.json"
    ))
    .unwrap();
    assert_eq!(journal_row.kind, EntityKind::ChildTable);

    let tier1 = principal_with_roles(UserTier::Tier1AdminOps, tier1_roles_after_0048());
    for spec in [&asset, &project, &journal_row] {
        for action in [PermissionAction::Read, PermissionAction::Write] {
            let decision = PolicyGate::evaluate_doctype(&tier1, spec, action).unwrap();
            assert!(
                decision.allowed,
                "Tier 1 must be allowed {action:?} on {}",
                spec.name
            );
        }
    }
    let child_create =
        PolicyGate::evaluate_doctype(&tier1, &journal_row, PermissionAction::Create).unwrap();
    let child_delete =
        PolicyGate::evaluate_doctype(&tier1, &journal_row, PermissionAction::Delete).unwrap();
    assert!(child_create.allowed);
    assert!(child_delete.allowed);
}

#[test]
fn tier0_bypasses_and_tier1_is_forbidden_on_tier0_governance() {
    let spec: DoctypeSpec =
        serde_json::from_str(include_str!("../../../specs/doctypes/asset.json")).unwrap();
    let tier0 = principal_with_roles(
        UserTier::Tier0AdminServer,
        vec!["Administrator".into(), "System Manager".into()],
    );
    let tier1 = principal_with_roles(UserTier::Tier1AdminOps, tier1_roles_after_0048());

    assert!(PolicyGate::require_tier0(&tier0).is_ok());
    assert!(matches!(
        PolicyGate::require_tier0(&tier1),
        Err(RbacError::Forbidden(_))
    ));
    let dec0 = PolicyGate::evaluate_doctype(&tier0, &spec, PermissionAction::Delete).unwrap();
    assert!(dec0.allowed && dec0.bypass_rls);
}

#[test]
fn tier4_auditor_is_read_only_on_child_tables() {
    let journal_row: DoctypeSpec = serde_json::from_str(include_str!(
        "../../../specs/doctypes/journal_entry_account.json"
    ))
    .unwrap();
    let auditor = principal_with_roles(
        UserTier::Tier4Auditor,
        [
            "All",
            "Analytics",
            "Desk User",
            "Employee",
            "Flow User",
            "Prepared Report User",
            "Auditor",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    );

    let read =
        PolicyGate::evaluate_doctype(&auditor, &journal_row, PermissionAction::Read).unwrap();
    assert!(read.allowed, "Tier 4 auditor may read child table rows");
    for action in [
        PermissionAction::Write,
        PermissionAction::Create,
        PermissionAction::Delete,
    ] {
        let decision = PolicyGate::evaluate_doctype(&auditor, &journal_row, action).unwrap();
        assert!(
            !decision.allowed,
            "Tier 4 auditor must not be allowed {action:?} on child table"
        );
    }
}

#[test]
fn tax_doctypes_are_accessible_to_tier0_tier1_pajak_admin_and_accounts_manager() {
    let specs: Vec<DoctypeSpec> = [
        include_str!("../../../specs/doctypes/coretax_xml_exporter.json"),
        include_str!("../../../specs/doctypes/vat_output_metadata.json"),
        include_str!("../../../specs/doctypes/coretax_importer.json"),
        include_str!("../../../specs/doctypes/tax_invoice_number.json"),
        include_str!("../../../specs/doctypes/tax_withholding_category.json"),
        include_str!("../../../specs/doctypes/sales_taxes_and_charges_template.json"),
        include_str!("../../../specs/doctypes/purchase_taxes_and_charges_template.json"),
        include_str!("../../../specs/doctypes/item_tax_template.json"),
        include_str!("../../../specs/doctypes/tax_category.json"),
        include_str!("../../../specs/doctypes/indonesia_localisation_settings.json"),
    ]
    .into_iter()
    .map(|raw| serde_json::from_str(raw).expect("valid tax doctype spec"))
    .collect();
    assert_eq!(specs.len(), 10);

    let principals: Vec<(&str, AuthPrincipal)> = vec![
        (
            "Admin Server (Tier 0)",
            principal_with_roles(
                UserTier::Tier0AdminServer,
                vec!["Administrator".into(), "System Manager".into()],
            ),
        ),
        (
            "Admin Operasional (Tier 1)",
            principal_with_roles(UserTier::Tier1AdminOps, tier1_roles_after_0048()),
        ),
        (
            "Pajak Admin",
            principal_with_roles(
                UserTier::Tier2Head,
                vec!["All".into(), "Desk User".into(), "Pajak Admin".into()],
            ),
        ),
        (
            "Accounts Manager",
            principal_with_roles(
                UserTier::Tier2Head,
                vec!["All".into(), "Desk User".into(), "Accounts Manager".into()],
            ),
        ),
    ];

    for (label, principal) in &principals {
        for spec in &specs {
            for action in [
                PermissionAction::Read,
                PermissionAction::Write,
                PermissionAction::Create,
            ] {
                let decision = PolicyGate::evaluate_doctype(principal, spec, action).unwrap();
                assert!(
                    decision.allowed,
                    "{label} must be allowed {action:?} on tax DocType {}",
                    spec.name
                );
            }
        }
    }
}

#[tokio::test]
async fn phase1_auth_hardening_aead_totp_nonce_purpose_no_autoenroll_and_gate_hydration() {
    let fixed_now = Utc.with_ymd_and_hms(2026, 12, 31, 10, 0, 0).unwrap();
    let clock = Arc::new(FixedClock::new(fixed_now));
    let store = Arc::new(InMemoryAuthStore::new());
    let gate = Arc::new(SessionGate::new());
    let auth = AuthService::with_dependencies(
        store.clone(),
        clock.clone(),
        gate.clone(),
        SigningKey::from_bytes(&[11u8; 32]),
        Arc::new(countimo_rbac::Ed25519DeviceKeyVerifier),
    )
    .with_cipher(countimo_rbac::SecretCipher::from_bytes([0x55u8; 32]));

    // 1. Bootstrap encrypts TOTP secret at rest with v1: AEAD envelope
    let setup_token = auth.issue_setup_token(None).await.unwrap();
    let (srv_sk, srv_pk) = new_device_keypair();
    let enroll = auth.generate_totp_enrollment("admin_server").unwrap();
    let code = totp_code_at(&enroll.secret_base32, "admin_server", fixed_now.timestamp());
    let boot = auth
        .bootstrap_tier0(
            BootstrapRequest {
                setup_token,
                username: "admin_server".into(),
                password: "StrongPassword#2026".into(),
                security_pin: Some("123456".into()),
                totp_code: Some(code.clone()),
                totp_secret_b32: Some(enroll.secret_base32.clone()),
                device_name: "Server".into(),
                device_public_key_ed25519_b64: srv_pk,
                device_id: Some("srv-1".into()),
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap();
    let acc = store
        .get_account_by_id(&boot.principal.auth_account_id)
        .await
        .unwrap()
        .unwrap();
    let stored_totp = acc.totp_secret_enc.as_deref().unwrap();
    assert!(
        countimo_rbac::SecretCipher::is_encrypted(stored_totp),
        "TOTP secret must be stored encrypted with v1: prefix"
    );
    assert!(!stored_totp.contains(&enroll.secret_base32));

    // 2. Wrong-purpose nonce (register nonce used for login) MUST be rejected
    let reg_nonce = auth.issue_auth_challenge("register").unwrap().challenge;
    let wrong_purpose = auth
        .login(
            LoginRequest {
                username: "admin_server".into(),
                password: "StrongPassword#2026".into(),
                totp_code: Some(code.clone()),
                recovery_code: None,
                device_id: "srv-1".into(),
                device_signature_b64: Some(sign_challenge(&srv_sk, &reg_nonce)),
                challenge: Some(reg_nonce),
                device_name: None,
                device_public_key_ed25519_b64: None,
            },
            RequestContext::loopback(),
        )
        .await
        .unwrap_err();
    assert!(matches!(wrong_purpose, RbacError::Unauthorized(_)));

    // 3. Unknown device auto-enroll on /login MUST be rejected
    let (_unk_sk, unk_pk) = new_device_keypair();
    let staff_id = uuid::Uuid::new_v4().to_string();
    let staff_pw = auth.hash_password("StaffPassword#2026").await.unwrap();
    store
        .create_account(AuthAccountRecord {
            auth_account_id: staff_id.clone(),
            user_id: "staf@umkm.id".into(),
            username: "staf".into(),
            password_hash: staff_pw,
            security_pin_hash: None,
            tier: UserTier::Tier3Staff,
            totp_secret_enc: None,
            totp_enabled: false,
            recovery_code_hashes: vec![],
            failed_attempts: 0,
            locked_until: None,
            is_active: true,
            roles: vec!["Sales User".into()],
            module_profile: None,
            allowed_companies: vec!["PT Demo".into()],
            ai_policy: AiAccountPolicy::default(),
            last_login_at: None,
            created_at: fixed_now,
            updated_at: fixed_now,
        })
        .await
        .unwrap();
    let ch_unk = auth.issue_auth_challenge("login").unwrap().challenge;
    let err_unk = auth
        .login(
            LoginRequest {
                username: "staf".into(),
                password: "StaffPassword#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "rogue-laptop".into(),
                device_signature_b64: None,
                challenge: Some(ch_unk),
                device_name: Some("Rogue".into()),
                device_public_key_ed25519_b64: Some(unk_pk),
            },
            RequestContext::from_socket("192.168.1.99".parse().unwrap(), false),
        )
        .await
        .unwrap_err();
    assert!(matches!(err_unk, RbacError::Forbidden(_)));

    // 3b. Signed non-Tier-0 login binds new browsers/PCs smoothly (demo usability),
    //     while a revoked device stays blocked (401) and Tier 0 stays locked to its Server Device Key (403).
    let ch_first = auth.issue_auth_challenge("login").unwrap().challenge;
    let (first_pk, first_sig) =
        countimo_rbac::auth_service::ed25519_sign_with_seed([41u8; 32], ch_first.as_bytes());
    let first_login = auth
        .login(
            LoginRequest {
                username: "staf".into(),
                password: "StaffPassword#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "staff-pc-1".into(),
                device_signature_b64: Some(first_sig),
                challenge: Some(ch_first),
                device_name: Some("PC Kasir 1".into()),
                device_public_key_ed25519_b64: Some(first_pk),
            },
            RequestContext::from_socket("192.168.1.50".parse().unwrap(), false),
        )
        .await
        .expect("signed non-Tier-0 login should bind first device");
    let ch_second = auth.issue_auth_challenge("login").unwrap().challenge;
    let (second_pk, second_sig) =
        countimo_rbac::auth_service::ed25519_sign_with_seed([42u8; 32], ch_second.as_bytes());
    let second_login = auth
        .login(
            LoginRequest {
                username: "staf".into(),
                password: "StaffPassword#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "staff-pc-2".into(),
                device_signature_b64: Some(second_sig),
                challenge: Some(ch_second),
                device_name: Some("PC Kasir 2".into()),
                device_public_key_ed25519_b64: Some(second_pk),
            },
            RequestContext::from_socket("192.168.1.51".parse().unwrap(), false),
        )
        .await
        .expect("signed non-Tier-0 login from new browser/PC should bind cleanly");
    store
        .revoke_device_session(&first_login.principal.session_id, fixed_now)
        .await
        .unwrap();
    let ch_revoked = auth.issue_auth_challenge("login").unwrap().challenge;
    let (rev_pk, rev_sig) =
        countimo_rbac::auth_service::ed25519_sign_with_seed([41u8; 32], ch_revoked.as_bytes());
    let err_revoked = auth
        .login(
            LoginRequest {
                username: "staf".into(),
                password: "StaffPassword#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "staff-pc-1".into(),
                device_signature_b64: Some(rev_sig),
                challenge: Some(ch_revoked),
                device_name: Some("PC Kasir 1".into()),
                device_public_key_ed25519_b64: Some(rev_pk),
            },
            RequestContext::from_socket("192.168.1.50".parse().unwrap(), false),
        )
        .await
        .unwrap_err();
    assert!(matches!(err_revoked, RbacError::Unauthorized(_)));
    let ch_t0 = auth.issue_auth_challenge("login").unwrap().challenge;
    let (t0_pk, t0_sig) =
        countimo_rbac::auth_service::ed25519_sign_with_seed([43u8; 32], ch_t0.as_bytes());
    let err_t0 = auth
        .login(
            LoginRequest {
                username: "admin_server".into(),
                password: "StrongPassword#2026".into(),
                totp_code: None,
                recovery_code: None,
                device_id: "unregistered-laptop".into(),
                device_signature_b64: Some(t0_sig),
                challenge: Some(ch_t0),
                device_name: Some("Unregistered".into()),
                device_public_key_ed25519_b64: Some(t0_pk),
            },
            RequestContext::from_socket("192.168.1.99".parse().unwrap(), false),
        )
        .await
        .unwrap_err();
    assert!(matches!(err_t0, RbacError::Forbidden(_)));
    let _ = second_login;

    // 4. SessionGate hydration across simulated server restart preserves revoked sessions & generations
    let old_token = boot.tokens.access_token.clone();
    store
        .revoke_device_session(&boot.principal.session_id, fixed_now)
        .await
        .unwrap();
    store
        .bump_account_token_generation(&boot.principal.auth_account_id)
        .await
        .unwrap();
    let fresh_gate = Arc::new(SessionGate::new());
    let restarted_auth = AuthService::with_dependencies(
        store.clone(),
        clock,
        fresh_gate.clone(),
        SigningKey::from_bytes(&[11u8; 32]),
        Arc::new(countimo_rbac::Ed25519DeviceKeyVerifier),
    );
    restarted_auth.hydrate_session_gate().await.unwrap();
    assert!(matches!(
        restarted_auth.verify_access_token(&old_token).unwrap_err(),
        RbacError::Unauthorized(_)
    ));
}
