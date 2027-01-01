use std::path::PathBuf;

use axum::extract::{Path, Query, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use countimo_metadata::DocPermSpec;
use countimo_rbac::store::{
    AuditLogEntry, AuthAccountRecord, AuthorizationRuleRecord, CustomDocPermRecord,
    ModuleProfileRecord, RegistrationCodeRecord, StoredUserPermission,
};
use countimo_rbac::{AuthStore, PolicyGate, generate_registration_code};
use countimo_types::{AiAccountPolicy, AiMode, KillSwitchState, UserTier};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::AppState;
use crate::auth_routes::AuthenticatedUser;
use crate::error::ServerError;
use crate::network::{NetworkProbeResult, NetworkProfileRequest};

/// Extractor enforcing Tier 0 (`Admin Server`) + direct loopback + no proxy headers,
/// logging every denied governance attempt to `security_audit_log` (`TC-SEC-01`).
#[derive(Debug, Clone)]
pub struct Tier0Admin(pub AuthenticatedUser);

impl axum::extract::FromRequestParts<AppState> for Tier0Admin {
    type Rejection = ServerError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = AuthenticatedUser::from_request_parts(parts, state).await?;
        let uri_path = parts.uri.path().to_owned();

        if let Err(err) = PolicyGate::require_tier0(&auth.principal) {
            state
                .auth_service
                .write_audit(
                    "TIER0_GOVERNANCE_DENIED",
                    Some(&auth.principal),
                    None,
                    None,
                    Some("admin_endpoint"),
                    Some(&uri_path),
                    &auth.net,
                    false,
                    Some("akun non-Tier 0 mencoba mengakses endpoint Admin Server"),
                    json!({ "tier": auth.principal.tier, "roles": auth.principal.roles }),
                )
                .await;
            return Err(err.into());
        }

        if auth.net.has_proxy_headers || !auth.net.is_loopback {
            state
                .auth_service
                .write_audit(
                    "TIER0_NON_LOOPBACK_DENIED",
                    Some(&auth.principal),
                    None,
                    None,
                    Some("admin_endpoint"),
                    Some(&uri_path),
                    &auth.net,
                    false,
                    Some("akses Admin Server ditolak dari non-loopback atau membawa header proxy"),
                    json!({ "has_proxy_headers": auth.net.has_proxy_headers }),
                )
                .await;
            return Err(ServerError::Forbidden(
                "endpoint Admin Server (Tier 0) wajib diakses langsung dari loopback tanpa header proxy"
                    .to_owned(),
            ));
        }

        Ok(Self(auth))
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/admin/accounts",
            get(list_accounts).post(create_account),
        )
        .route("/api/v1/admin/accounts/{id}", put(update_account))
        .route("/api/v1/admin/accounts/{id}/revoke", post(revoke_account))
        .route(
            "/api/v1/admin/accounts/{id}/ai-policy",
            put(update_ai_policy),
        )
        .route("/api/v1/admin/rbac/roles", get(list_roles))
        .route("/api/v1/admin/rbac/role-profiles", get(list_role_profiles))
        .route("/api/v1/admin/rbac/tier-presets", get(list_tier_presets))
        .route(
            "/api/v1/admin/rbac/custom-docperms",
            get(list_custom_docperms).put(upsert_custom_docperm),
        )
        .route(
            "/api/v1/admin/rbac/user-permissions",
            get(list_user_permissions).post(upsert_user_permission),
        )
        .route(
            "/api/v1/admin/rbac/module-profiles",
            get(list_module_profiles).put(upsert_module_profile),
        )
        .route(
            "/api/v1/admin/rbac/authorization-rules",
            get(list_authorization_rules).post(upsert_authorization_rule),
        )
        .route(
            "/api/v1/admin/kill-switch",
            get(get_kill_switch).put(set_kill_switch),
        )
        .route("/api/v1/admin/audit-logs", get(list_audit_logs))
        .route("/api/v1/admin/flow-runs", get(list_flow_runs))
        .route("/api/v1/admin/backup", post(create_backup))
        .route("/api/v1/admin/restore", post(restore_backup))
        .route(
            "/api/v1/admin/registration-codes",
            get(list_registration_codes).post(create_registration_code),
        )
        .route(
            "/api/v1/admin/registration-codes/{id}/revoke",
            post(revoke_registration_code),
        )
        .route("/api/v1/admin/network/status", get(network_status))
        .route("/api/v1/admin/network/profile", post(save_network_profile))
        .route("/api/v1/admin/network/probe", post(probe_network))
}

#[derive(Debug, Serialize)]
struct SafeAccountView {
    auth_account_id: String,
    user_id: String,
    username: String,
    tier: UserTier,
    totp_enabled: bool,
    security_pin_enabled: bool,
    is_active: bool,
    roles: Vec<String>,
    module_profile: Option<String>,
    allowed_companies: Vec<String>,
    ai_policy: AiAccountPolicy,
    last_login_at: Option<String>,
    created_at: String,
}

impl From<AuthAccountRecord> for SafeAccountView {
    fn from(a: AuthAccountRecord) -> Self {
        Self {
            auth_account_id: a.auth_account_id,
            user_id: a.user_id,
            username: a.username,
            tier: a.tier,
            totp_enabled: a.totp_enabled,
            security_pin_enabled: a.security_pin_hash.is_some(),
            is_active: a.is_active,
            roles: a.roles,
            module_profile: a.module_profile,
            allowed_companies: a.allowed_companies,
            ai_policy: a.ai_policy,
            last_login_at: a.last_login_at.map(|d| d.to_rfc3339()),
            created_at: a.created_at.to_rfc3339(),
        }
    }
}

async fn list_accounts(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
) -> Result<Json<Vec<SafeAccountView>>, ServerError> {
    let accounts = state.auth_store.list_accounts().await?;
    Ok(Json(
        accounts.into_iter().map(SafeAccountView::from).collect(),
    ))
}

#[derive(Debug, Deserialize)]
struct CreateAccountRequest {
    username: String,
    #[serde(default)]
    user_id: Option<String>,
    password: String,
    tier: UserTier,
    #[serde(default)]
    roles: Option<Vec<String>>,
    #[serde(default)]
    module_profile: Option<String>,
    #[serde(default)]
    allowed_companies: Vec<String>,
    #[serde(default)]
    ai_policy: Option<AiAccountPolicy>,
}

fn default_preset_for_tier(tier: UserTier) -> (Vec<String>, AiAccountPolicy) {
    match tier {
        UserTier::Tier0AdminServer => (
            vec![
                "Administrator".into(),
                "System Manager".into(),
                "All".into(),
            ],
            AiAccountPolicy {
                ai_enabled: true,
                ai_mode: AiMode::FullWithConfirmation,
                max_transaction_amount_ai: Decimal::from(999_999_999_999i64),
                ..Default::default()
            },
        ),
        UserTier::Tier1AdminOps => (
            vec![
                "System Manager".into(),
                "Workspace Manager".into(),
                "All".into(),
                "Desk User".into(),
                "Flow User".into(),
                "Accounts Manager".into(),
                "Stock Manager".into(),
                "Sales Manager".into(),
                "Purchase Manager".into(),
                "Manufacturing Manager".into(),
                "Projects Manager".into(),
                "Pajak Admin".into(),
                "HR Manager".into(),
                "Quality Manager".into(),
            ],
            AiAccountPolicy {
                ai_enabled: true,
                ai_mode: AiMode::FullWithConfirmation,
                allowed_llm_providers: vec![
                    "openai_compatible".into(),
                    "gemini".into(),
                    "anthropic".into(),
                    "ollama".into(),
                ],
                max_transaction_amount_ai: Decimal::from(500_000_000i64),
                blocked_tools: vec!["eksekusi_kalkulasi_terbatas".into()],
                require_pin_above_amount: Some(Decimal::from(50_000_000i64)),
            },
        ),
        UserTier::Tier2Head => (
            vec![
                "All".into(),
                "Desk User".into(),
                "Employee".into(),
                "Flow User".into(),
                "Accounts Manager".into(),
            ],
            AiAccountPolicy {
                ai_enabled: true,
                ai_mode: AiMode::FullWithConfirmation,
                allowed_llm_providers: vec![
                    "openai_compatible".into(),
                    "gemini".into(),
                    "anthropic".into(),
                    "ollama".into(),
                ],
                max_transaction_amount_ai: Decimal::from(100_000_000i64),
                blocked_tools: vec!["eksekusi_kalkulasi_terbatas".into()],
                require_pin_above_amount: Some(Decimal::from(25_000_000i64)),
            },
        ),
        UserTier::Tier3Staff => (
            vec![
                "All".into(),
                "Desk User".into(),
                "Employee".into(),
                "Flow User".into(),
                "Sales User".into(),
                "Stock User".into(),
            ],
            AiAccountPolicy {
                ai_enabled: true,
                ai_mode: AiMode::DraftOnly,
                allowed_llm_providers: vec!["ollama".into(), "gemini".into()],
                max_transaction_amount_ai: Decimal::from(25_000_000i64),
                blocked_tools: vec![
                    "eksekusi_kalkulasi_terbatas".into(),
                    "jalankan_aksi_dokumen".into(),
                    "hapus_dokumen_draf".into(),
                ],
                require_pin_above_amount: Some(Decimal::from(10_000_000i64)),
            },
        ),
        UserTier::Tier4Auditor => (
            vec![
                "All".into(),
                "Desk User".into(),
                "Employee".into(),
                "Flow User".into(),
                "Auditor".into(),
            ],
            AiAccountPolicy {
                ai_enabled: true,
                ai_mode: AiMode::ReadOnly,
                allowed_llm_providers: vec!["ollama".into(), "gemini".into()],
                max_transaction_amount_ai: Decimal::ZERO,
                blocked_tools: vec![
                    "buat_dokumen_draf".into(),
                    "ubah_dokumen_draf".into(),
                    "hapus_dokumen_draf".into(),
                    "jalankan_aksi_dokumen".into(),
                    "eksekusi_kalkulasi_terbatas".into(),
                ],
                require_pin_above_amount: None,
            },
        ),
    }
}

async fn create_account(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Json(req): Json<CreateAccountRequest>,
) -> Result<(StatusCode, Json<SafeAccountView>), ServerError> {
    if req.tier.is_admin_server() {
        return Err(ServerError::Conflict(
            "hanya boleh ada satu akun Admin Server (Tier 0) melalui bootstrap".to_owned(),
        ));
    }
    let password_hash = state.auth_service.hash_password(&req.password).await?;
    let (default_roles, default_policy) = default_preset_for_tier(req.tier);
    let now = Utc::now();
    let acc_id = Uuid::new_v4().to_string();
    let user_id = req.user_id.unwrap_or_else(|| req.username.clone());

    let record = AuthAccountRecord {
        auth_account_id: acc_id.clone(),
        user_id,
        username: req.username,
        password_hash,
        security_pin_hash: None,
        tier: req.tier,
        totp_secret_enc: None,
        totp_enabled: false,
        recovery_code_hashes: Vec::new(),
        failed_attempts: 0,
        locked_until: None,
        is_active: true,
        roles: req.roles.unwrap_or(default_roles),
        module_profile: req.module_profile,
        allowed_companies: req.allowed_companies,
        ai_policy: req.ai_policy.unwrap_or(default_policy),
        last_login_at: None,
        created_at: now,
        updated_at: now,
    };

    state.auth_store.create_account(record.clone()).await?;
    state
        .auth_service
        .write_audit(
            "ADMIN_CREATE_ACCOUNT",
            Some(&admin.principal),
            None,
            None,
            Some("sys_auth_account"),
            Some(&acc_id),
            &admin.net,
            true,
            None,
            json!({ "username": record.username, "tier": record.tier }),
        )
        .await;

    Ok((StatusCode::CREATED, Json(SafeAccountView::from(record))))
}

#[derive(Debug, Deserialize)]
struct UpdateAccountRequest {
    #[serde(default)]
    tier: Option<UserTier>,
    #[serde(default)]
    is_active: Option<bool>,
    #[serde(default)]
    roles: Option<Vec<String>>,
    #[serde(default)]
    module_profile: Option<Option<String>>,
    #[serde(default)]
    allowed_companies: Option<Vec<String>>,
}

async fn update_account(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Path(id): Path<String>,
    Json(req): Json<UpdateAccountRequest>,
) -> Result<Json<SafeAccountView>, ServerError> {
    let mut acc = state
        .auth_store
        .get_account_by_id(&id)
        .await?
        .ok_or_else(|| ServerError::NotFound("akun tidak ditemukan".to_owned()))?;

    if let Some(new_tier) = req.tier {
        if new_tier.is_admin_server() && !acc.tier.is_admin_server() {
            return Err(ServerError::Conflict(
                "tidak dapat mempromosikan akun ke Tier 0".to_owned(),
            ));
        }
        acc.tier = new_tier;
    }
    if let Some(active) = req.is_active {
        acc.is_active = active;
        if !active {
            state.session_gate.revoke_account(&id);
        } else {
            state.session_gate.restore_account(&id);
        }
    }
    if let Some(roles) = req.roles {
        acc.roles = roles;
    }
    if let Some(mp) = req.module_profile {
        acc.module_profile = mp;
    }
    if let Some(companies) = req.allowed_companies {
        acc.allowed_companies = companies;
    }
    acc.updated_at = Utc::now();

    state.auth_store.update_account(acc.clone()).await?;
    let next_gen = state.auth_store.bump_account_token_generation(&id).await?;
    state.session_gate.set_account_generation(&id, next_gen);

    state
        .auth_service
        .write_audit(
            "ADMIN_UPDATE_ACCOUNT",
            Some(&admin.principal),
            None,
            None,
            Some("sys_auth_account"),
            Some(&id),
            &admin.net,
            true,
            None,
            json!({ "tier": acc.tier, "is_active": acc.is_active }),
        )
        .await;

    Ok(Json(SafeAccountView::from(acc)))
}

async fn require_security_pin_if_set(
    state: &AppState,
    admin: &AuthenticatedUser,
    headers: &HeaderMap,
) -> Result<(), ServerError> {
    let account = state
        .auth_store
        .get_account_by_id(&admin.principal.auth_account_id)
        .await?
        .ok_or_else(|| ServerError::NotFound("akun admin tidak ditemukan".to_owned()))?;
    let pin = headers
        .get("x-countimo-security-pin")
        .and_then(|v| v.to_str().ok());
    state
        .auth_service
        .verify_account_security_pin(&account, pin)
        .await?;
    Ok(())
}

async fn revoke_account(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ServerError> {
    require_security_pin_if_set(&state, &admin, &headers).await?;
    let now = Utc::now();
    state.session_gate.revoke_account(&id);
    let next_gen = state.auth_store.bump_account_token_generation(&id).await?;
    state.session_gate.set_account_generation(&id, next_gen);
    state
        .auth_store
        .revoke_all_account_sessions(&id, now)
        .await?;

    state
        .auth_service
        .write_audit(
            "ADMIN_REVOKE_ACCOUNT",
            Some(&admin.principal),
            None,
            None,
            Some("sys_auth_account"),
            Some(&id),
            &admin.net,
            true,
            Some("sesi perangkat dicabut seketika oleh Admin Server"),
            json!({}),
        )
        .await;

    Ok(Json(json!({ "revoked": true, "auth_account_id": id })))
}

async fn update_ai_policy(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Path(id): Path<String>,
    Json(policy): Json<AiAccountPolicy>,
) -> Result<Json<AiAccountPolicy>, ServerError> {
    let now = Utc::now();
    state
        .auth_store
        .update_ai_policy(&id, policy.clone(), now)
        .await?;
    let next_gen = state.auth_store.bump_account_token_generation(&id).await?;
    state.session_gate.set_account_generation(&id, next_gen);

    state
        .auth_service
        .write_audit(
            "ADMIN_UPDATE_AI_POLICY",
            Some(&admin.principal),
            None,
            None,
            Some("sys_ai_account_policy"),
            Some(&id),
            &admin.net,
            true,
            None,
            serde_json::to_value(&policy).unwrap_or_default(),
        )
        .await;

    Ok(Json(policy))
}

async fn list_roles(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
) -> Result<Json<Vec<Value>>, ServerError> {
    let rows = sqlx::query(
        "SELECT \"role_name\", \"desk_access\", \"tier_category\", \"default_tier\", \"is_active_desktop\", \"note_id\" FROM \"sys_rbac_role\" ORDER BY \"role_name\" ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "role_name": r.get::<String, _>("role_name"),
                    "desk_access": r.get::<bool, _>("desk_access"),
                    "tier_category": r.get::<String, _>("tier_category"),
                    "default_tier": r.get::<Option<i16>, _>("default_tier"),
                    "is_active_desktop": r.get::<bool, _>("is_active_desktop"),
                    "note_id": r.get::<String, _>("note_id"),
                })
            })
            .collect(),
    ))
}

async fn list_role_profiles(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
) -> Result<Json<Vec<Value>>, ServerError> {
    let rows = sqlx::query(
        "SELECT \"name\", \"label_id\", \"default_tier\", \"focus_modules\", \"roles\" FROM \"sys_rbac_role_profile\" ORDER BY \"name\" ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "name": r.get::<String, _>("name"),
                    "label_id": r.get::<String, _>("label_id"),
                    "default_tier": r.get::<i16, _>("default_tier"),
                    "focus_modules": r.get::<Value, _>("focus_modules"),
                    "roles": r.get::<Value, _>("roles"),
                })
            })
            .collect(),
    ))
}

async fn list_tier_presets(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
) -> Result<Json<Vec<Value>>, ServerError> {
    let rows = sqlx::query(
        "SELECT \"tier\", \"tier_key\", \"label_id\", \"default_roles\", \"default_ai_policy\" FROM \"sys_rbac_tier_preset\" ORDER BY \"tier\" ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "tier": r.get::<i16, _>("tier"),
                    "tier_key": r.get::<String, _>("tier_key"),
                    "label_id": r.get::<String, _>("label_id"),
                    "default_roles": r.get::<Value, _>("default_roles"),
                    "default_ai_policy": r.get::<Value, _>("default_ai_policy"),
                })
            })
            .collect(),
    ))
}

#[derive(Debug, Deserialize)]
struct DoctypeQuery {
    doctype: Option<String>,
}

async fn list_custom_docperms(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
    Query(q): Query<DoctypeQuery>,
) -> Result<Json<Vec<CustomDocPermRecord>>, ServerError> {
    let rows = state
        .auth_store
        .list_custom_docperms(q.doctype.as_deref())
        .await?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
struct UpsertCustomDocPermReq {
    #[serde(default)]
    id: Option<String>,
    parent: String,
    perm: DocPermSpec,
}

async fn upsert_custom_docperm(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Json(req): Json<UpsertCustomDocPermReq>,
) -> Result<Json<CustomDocPermRecord>, ServerError> {
    let rec = CustomDocPermRecord {
        id: req
            .id
            .unwrap_or_else(|| format!("cdp_{}", Uuid::new_v4().simple())),
        parent: req.parent,
        perm: req.perm,
    };
    state.auth_store.upsert_custom_docperm(rec.clone()).await?;
    state
        .auth_service
        .write_audit(
            "ADMIN_UPSERT_CUSTOM_DOCPERM",
            Some(&admin.principal),
            None,
            None,
            Some(&rec.parent),
            Some(&rec.id),
            &admin.net,
            true,
            None,
            json!({ "role": rec.perm.role, "permlevel": rec.perm.permlevel }),
        )
        .await;
    Ok(Json(rec))
}

#[derive(Debug, Deserialize)]
struct UserPermQuery {
    user_id: String,
}

async fn list_user_permissions(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
    Query(q): Query<UserPermQuery>,
) -> Result<Json<Vec<StoredUserPermission>>, ServerError> {
    let rows = state.auth_store.list_user_permissions(&q.user_id).await?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
struct UpsertUserPermissionReq {
    #[serde(default)]
    id: Option<String>,
    user_id: String,
    allow_doctype: String,
    for_value: String,
    #[serde(default)]
    applicable_for: Option<String>,
    #[serde(default)]
    hide_descendants: bool,
    #[serde(default)]
    is_default: bool,
}

async fn upsert_user_permission(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Json(req): Json<UpsertUserPermissionReq>,
) -> Result<(StatusCode, Json<StoredUserPermission>), ServerError> {
    let rec = StoredUserPermission {
        id: req.id.unwrap_or_else(|| Uuid::new_v4().to_string()),
        user_id: req.user_id,
        allow_doctype: req.allow_doctype,
        for_value: req.for_value,
        applicable_for: req.applicable_for,
        hide_descendants: req.hide_descendants,
        is_default: req.is_default,
    };
    state.auth_store.upsert_user_permission(rec.clone()).await?;
    state
        .auth_service
        .write_audit(
            "ADMIN_UPSERT_USER_PERMISSION",
            Some(&admin.principal),
            None,
            None,
            Some(&rec.allow_doctype),
            Some(&rec.for_value),
            &admin.net,
            true,
            None,
            json!({ "user_id": rec.user_id }),
        )
        .await;
    Ok((StatusCode::CREATED, Json(rec)))
}

async fn list_module_profiles(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
) -> Result<Json<Vec<ModuleProfileRecord>>, ServerError> {
    let rows = sqlx::query(
        "SELECT \"module_profile_name\", \"blocked_modules\" FROM \"sys_rbac_module_profile\" ORDER BY \"module_profile_name\" ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| ModuleProfileRecord {
                module_profile_name: r.get("module_profile_name"),
                blocked_modules: serde_json::from_value(r.get("blocked_modules"))
                    .unwrap_or_default(),
            })
            .collect(),
    ))
}

async fn upsert_module_profile(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Json(profile): Json<ModuleProfileRecord>,
) -> Result<Json<ModuleProfileRecord>, ServerError> {
    state
        .auth_store
        .upsert_module_profile(profile.clone())
        .await?;
    state
        .auth_service
        .write_audit(
            "ADMIN_UPSERT_MODULE_PROFILE",
            Some(&admin.principal),
            None,
            None,
            Some("sys_rbac_module_profile"),
            Some(&profile.module_profile_name),
            &admin.net,
            true,
            None,
            json!({ "blocked_modules": profile.blocked_modules }),
        )
        .await;
    Ok(Json(profile))
}

async fn list_authorization_rules(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
    Query(q): Query<DoctypeQuery>,
) -> Result<Json<Vec<AuthorizationRuleRecord>>, ServerError> {
    let rows = state
        .auth_store
        .list_authorization_rules(q.doctype.as_deref())
        .await?;
    Ok(Json(rows))
}

#[derive(Debug, Deserialize)]
struct UpsertAuthRuleReq {
    #[serde(default)]
    id: Option<String>,
    transaction: String,
    based_on: String,
    #[serde(default)]
    company: Option<String>,
    value: Decimal,
    #[serde(default)]
    system_role: Option<String>,
    #[serde(default)]
    system_user: Option<String>,
    #[serde(default)]
    approving_role: Option<String>,
    #[serde(default)]
    approving_user: Option<String>,
}

async fn upsert_authorization_rule(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Json(req): Json<UpsertAuthRuleReq>,
) -> Result<(StatusCode, Json<AuthorizationRuleRecord>), ServerError> {
    let rec = AuthorizationRuleRecord {
        id: req.id.unwrap_or_else(|| Uuid::new_v4().to_string()),
        transaction: req.transaction,
        based_on: req.based_on,
        company: req.company,
        value: req.value,
        system_role: req.system_role,
        system_user: req.system_user,
        approving_role: req.approving_role,
        approving_user: req.approving_user,
    };
    state
        .auth_store
        .upsert_authorization_rule(rec.clone())
        .await?;
    state
        .auth_service
        .write_audit(
            "ADMIN_UPSERT_AUTHORIZATION_RULE",
            Some(&admin.principal),
            None,
            None,
            Some(&rec.transaction),
            Some(&rec.id),
            &admin.net,
            true,
            None,
            json!({ "based_on": rec.based_on, "value": rec.value.to_string() }),
        )
        .await;
    Ok((StatusCode::CREATED, Json(rec)))
}

async fn get_kill_switch(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
) -> Result<Json<KillSwitchState>, ServerError> {
    let ks = state.auth_store.get_kill_switch().await?;
    Ok(Json(ks))
}

#[derive(Debug, Deserialize)]
struct SetKillSwitchReq {
    global_disabled: bool,
    #[serde(default)]
    disabled_accounts: Vec<String>,
    #[serde(default)]
    reason: Option<String>,
}

async fn set_kill_switch(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    headers: HeaderMap,
    Json(req): Json<SetKillSwitchReq>,
) -> Result<Json<KillSwitchState>, ServerError> {
    require_security_pin_if_set(&state, &admin, &headers).await?;
    let next = KillSwitchState {
        global_disabled: req.global_disabled,
        disabled_accounts: req.disabled_accounts,
        reason: req.reason,
        updated_at: Some(Utc::now()),
        updated_by: Some(admin.principal.username.clone()),
    };
    state.auth_store.set_kill_switch(next.clone()).await?;
    state.session_gate.set_kill_switch(next.clone());

    state
        .auth_service
        .write_audit(
            "ADMIN_SET_KILL_SWITCH",
            Some(&admin.principal),
            None,
            None,
            Some("sys_kill_switch"),
            Some("1"),
            &admin.net,
            true,
            next.reason.as_deref(),
            serde_json::to_value(&next).unwrap_or_default(),
        )
        .await;

    Ok(Json(next))
}

#[derive(Debug, Deserialize)]
struct AuditLogQuery {
    limit: Option<usize>,
}

async fn list_audit_logs(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
    Query(q): Query<AuditLogQuery>,
) -> Result<Json<Vec<AuditLogEntry>>, ServerError> {
    let logs = state
        .auth_store
        .list_audit_logs(q.limit.unwrap_or(100))
        .await?;
    Ok(Json(logs))
}

async fn list_flow_runs(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Query(q): Query<AuditLogQuery>,
) -> Result<Json<Vec<Value>>, ServerError> {
    let table_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.tables WHERE table_schema = 'public' AND table_name = 'doc_flow_run')",
    )
    .fetch_one(&state.pool)
    .await?;

    let items = if table_exists {
        let limit = q.limit.unwrap_or(50).min(200) as i64;
        let rows = sqlx::query(
            "SELECT \"name\", \"session\", \"source\", \"reference_doctype\", \"reference_name\", \"status\", \"iterations\", \"owner\", \"creation\" FROM \"doc_flow_run\" ORDER BY \"creation\" DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(&state.pool)
        .await?;
        rows.into_iter()
            .map(|r| {
                json!({
                    "name": r.try_get::<String, _>("name").ok(),
                    "session": r.try_get::<Option<String>, _>("session").ok().flatten(),
                    "source": r.try_get::<Option<String>, _>("source").ok().flatten(),
                    "reference_doctype": r.try_get::<Option<String>, _>("reference_doctype").ok().flatten(),
                    "reference_name": r.try_get::<Option<String>, _>("reference_name").ok().flatten(),
                    "status": r.try_get::<Option<String>, _>("status").ok().flatten(),
                    "iterations": r.try_get::<Option<i32>, _>("iterations").ok().flatten(),
                    "owner": r.try_get::<Option<String>, _>("owner").ok().flatten(),
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    state
        .auth_service
        .write_audit(
            "ADMIN_VIEW_FLOW_RUNS",
            Some(&admin.principal),
            None,
            None,
            Some("Flow Run"),
            None,
            &admin.net,
            true,
            None,
            json!({ "count": items.len() }),
        )
        .await;

    Ok(Json(items))
}

#[derive(Debug, Deserialize)]
struct CreateBackupRequest {
    #[serde(default)]
    out_dir: Option<String>,
}

async fn create_backup(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Json(req): Json<CreateBackupRequest>,
) -> Result<Json<crate::backup::BackupArtifact>, ServerError> {
    let cfg = crate::runtime_config::RuntimeConfig::load()?;
    let base_dir = cfg.backup_dir.clone();
    std::fs::create_dir_all(&base_dir)
        .map_err(|e| ServerError::Internal(format!("gagal menyiapkan direktori backup: {e}")))?;
    let out_dir = match req
        .out_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => {
            let requested = PathBuf::from(raw);
            if requested.is_absolute()
                || requested
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                return Err(ServerError::Forbidden(
                    "path out_dir harus berupa subdirektori relatif di dalam direktori backup resmi"
                        .to_owned(),
                ));
            }
            let joined = base_dir.join(requested);
            std::fs::create_dir_all(&joined).map_err(|_| {
                ServerError::Validation("direktori tujuan backup tidak valid".to_owned())
            })?;
            crate::backup::resolve_path_within_dir(&base_dir, &joined)?
        }
        None => base_dir,
    };
    let db_url = cfg.database_url;
    let artifact = state
        .backup_manager
        .create_backup(&db_url, &out_dir)
        .await?;

    let _ = sqlx::query(
        "INSERT INTO \"sys_backup_history\" (\"backup_id\", \"file_path\", \"sha256_hex\", \"size_bytes\", \"backend_kind\", \"created_by\") VALUES ($1::uuid, $2, $3, $4, $5, $6)",
    )
    .bind(&artifact.backup_id)
    .bind(&artifact.file_path)
    .bind(&artifact.sha256_hex)
    .bind(artifact.size_bytes as i64)
    .bind(&artifact.backend_kind)
    .bind(&admin.principal.username)
    .execute(&state.pool)
    .await;

    state
        .auth_service
        .write_audit(
            "ADMIN_BACKUP_CREATED",
            Some(&admin.principal),
            None,
            None,
            Some("sys_backup_history"),
            Some(&artifact.backup_id),
            &admin.net,
            true,
            None,
            json!({ "sha256_hex": artifact.sha256_hex, "backend": artifact.backend_kind }),
        )
        .await;

    Ok(Json(artifact))
}

#[derive(Debug, Deserialize)]
struct RestoreBackupRequest {
    file_path: String,
    expected_sha256_hex: String,
}

async fn restore_backup(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    headers: HeaderMap,
    Json(req): Json<RestoreBackupRequest>,
) -> Result<Json<Value>, ServerError> {
    require_security_pin_if_set(&state, &admin, &headers).await?;
    let cfg = crate::runtime_config::RuntimeConfig::load()?;
    let db_url = cfg.database_url;
    let path = crate::backup::resolve_path_within_dir(
        &cfg.backup_dir,
        std::path::Path::new(&req.file_path),
    )?;
    state
        .backup_manager
        .restore_backup(&db_url, &path, &req.expected_sha256_hex)
        .await?;

    state
        .auth_service
        .write_audit(
            "ADMIN_BACKUP_RESTORED",
            Some(&admin.principal),
            None,
            None,
            Some("sys_backup_history"),
            Some(&req.file_path),
            &admin.net,
            true,
            None,
            json!({ "sha256_hex": req.expected_sha256_hex }),
        )
        .await;

    Ok(Json(json!({ "restored": true, "sha256_verified": true })))
}

async fn network_status(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
) -> Result<Json<Value>, ServerError> {
    let detection = state.network_wizard.detect_tunnels().await;
    let saved = sqlx::query(
        "SELECT \"profile_id\", \"mode\", \"bind_host\", \"bind_port\", \"tunnel_provider\", \"public_hostname\", \"tls_enabled\", \"config_json\" FROM \"sys_network_profile\" ORDER BY \"updated_at\" DESC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await?
    .map(|r| {
        json!({
            "profile_id": r.get::<String, _>("profile_id"),
            "mode": r.get::<String, _>("mode"),
            "bind_host": r.get::<String, _>("bind_host"),
            "bind_port": r.get::<i32, _>("bind_port"),
            "tunnel_provider": r.get::<Option<String>, _>("tunnel_provider"),
            "public_hostname": r.get::<Option<String>, _>("public_hostname"),
            "tls_enabled": r.get::<bool, _>("tls_enabled"),
            "config_json": r.get::<Value, _>("config_json"),
        })
    });

    Ok(Json(json!({
        "tunnels": detection,
        "active_profile": saved,
    })))
}

async fn save_network_profile(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Json(req): Json<NetworkProfileRequest>,
) -> Result<Json<crate::network::NetworkProfileConfig>, ServerError> {
    let cfg = state.network_wizard.generate_profile(req)?;
    let mode_json =
        serde_json::to_value(&cfg.mode).unwrap_or_else(|_| Value::String("local_only".into()));
    let mode_str = mode_json.as_str().unwrap_or("local_only");

    sqlx::query(
        "INSERT INTO \"sys_network_profile\" (\"profile_id\", \"mode\", \"bind_host\", \"bind_port\", \"tunnel_provider\", \"public_hostname\", \"tls_enabled\", \"config_json\", \"updated_at\")
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())
         ON CONFLICT (\"profile_id\") DO UPDATE SET
           \"mode\" = EXCLUDED.\"mode\", \"bind_host\" = EXCLUDED.\"bind_host\", \"bind_port\" = EXCLUDED.\"bind_port\",
           \"tunnel_provider\" = EXCLUDED.\"tunnel_provider\", \"public_hostname\" = EXCLUDED.\"public_hostname\",
           \"tls_enabled\" = EXCLUDED.\"tls_enabled\", \"config_json\" = EXCLUDED.\"config_json\", \"updated_at\" = NOW()",
    )
    .bind(&cfg.profile_id)
    .bind(mode_str)
    .bind(&cfg.bind_host)
    .bind(cfg.bind_port as i32)
    .bind(&cfg.tunnel_provider)
    .bind(&cfg.public_hostname)
    .bind(cfg.tls_enabled)
    .bind(&cfg.config_json)
    .execute(&state.pool)
    .await?;

    state
        .auth_service
        .write_audit(
            "ADMIN_NETWORK_PROFILE",
            Some(&admin.principal),
            None,
            None,
            Some("sys_network_profile"),
            Some(&cfg.profile_id),
            &admin.net,
            true,
            None,
            cfg.config_json.clone(),
        )
        .await;

    Ok(Json(cfg))
}

#[derive(Debug, Deserialize)]
struct ProbeNetworkReq {
    host: String,
    port: u16,
}

#[derive(Debug, Deserialize)]
struct CreateRegistrationCodeReq {
    #[serde(default)]
    label: String,
    #[serde(default = "default_reg_tier")]
    default_tier: UserTier,
    #[serde(default)]
    allowed_companies: Vec<String>,
    #[serde(default = "default_max_uses")]
    max_uses: u32,
    #[serde(default)]
    expires_in_hours: Option<i64>,
}

fn default_reg_tier() -> UserTier {
    UserTier::Tier3Staff
}

fn default_max_uses() -> u32 {
    5
}

async fn list_registration_codes(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
) -> Result<Json<Vec<RegistrationCodeRecord>>, ServerError> {
    let items = state.auth_store.list_registration_codes().await?;
    Ok(Json(items))
}

async fn create_registration_code(
    State(state): State<AppState>,
    Tier0Admin(admin): Tier0Admin,
    Json(req): Json<CreateRegistrationCodeReq>,
) -> Result<(StatusCode, Json<RegistrationCodeRecord>), ServerError> {
    if req.default_tier.is_admin_server() {
        return Err(ServerError::Validation(
            "kode registrasi tidak boleh dipakai untuk membuat akun Admin Server (Tier 0)"
                .to_owned(),
        ));
    }
    let max_uses = req.max_uses.clamp(1, 500);
    let now = Utc::now();
    let expires_at = req
        .expires_in_hours
        .filter(|h| *h > 0)
        .map(|h| now + chrono::Duration::hours(h));
    let (roles, _) = default_preset_for_tier(req.default_tier);
    let rec = RegistrationCodeRecord {
        code_id: Uuid::new_v4().to_string(),
        code: generate_registration_code(),
        label: req.label.trim().to_owned(),
        default_tier: req.default_tier,
        roles,
        allowed_companies: req.allowed_companies,
        max_uses,
        used_count: 0,
        is_active: true,
        expires_at,
        created_by: Some(admin.principal.auth_account_id.clone()),
        created_at: now,
    };
    state
        .auth_store
        .create_registration_code(rec.clone())
        .await?;
    Ok((StatusCode::CREATED, Json(rec)))
}

async fn revoke_registration_code(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
    Path(code_id): Path<String>,
) -> Result<Json<Value>, ServerError> {
    let ok = state.auth_store.revoke_registration_code(&code_id).await?;
    if !ok {
        return Err(ServerError::NotFound(
            "kode registrasi tidak ditemukan".to_owned(),
        ));
    }
    Ok(Json(json!({ "ok": true, "code_id": code_id })))
}

async fn probe_network(
    State(state): State<AppState>,
    Tier0Admin(_admin): Tier0Admin,
    Json(req): Json<ProbeNetworkReq>,
) -> Json<NetworkProbeResult> {
    Json(
        state
            .network_wizard
            .probe_endpoint(&req.host, req.port)
            .await,
    )
}
