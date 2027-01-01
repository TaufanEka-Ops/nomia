use std::net::SocketAddr;

use axum::extract::{ConnectInfo, FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use countimo_rbac::auth_service::validate_ed25519_pubkey_and_fingerprint;
use countimo_rbac::store::DeviceSessionRecord;
use countimo_rbac::{
    AuthChallengeResponse, AuthStore, BootstrapRequest, BootstrapResponse, LoginRequest,
    LoginResponse, RegisterWithCodeRequest, RequestContext, TotpEnrollment,
};
use countimo_types::{AuthPrincipal, DevicePublicKeyInfo};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::error::ServerError;

/// Extracts socket loopback status while explicitly rejecting requests carrying proxy headers.
#[derive(Debug, Clone)]
pub struct ClientNetContext(pub RequestContext);

pub fn has_untrusted_proxy_headers(headers: &HeaderMap) -> bool {
    headers.contains_key("x-forwarded-for")
        || headers.contains_key("forwarded")
        || headers.contains_key("cf-connecting-ip")
        || headers.contains_key("x-real-ip")
}

impl<S: Send + Sync> FromRequestParts<S> for ClientNetContext {
    type Rejection = ServerError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let has_proxy = has_untrusted_proxy_headers(&parts.headers);
        let ctx = match parts.extensions.get::<ConnectInfo<SocketAddr>>() {
            Some(ConnectInfo(addr)) => RequestContext::from_socket(addr.ip(), has_proxy),
            None => RequestContext {
                remote_ip: None,
                is_loopback: false,
                has_proxy_headers: has_proxy,
            },
        };
        Ok(Self(ctx))
    }
}

/// Authenticated principal extracted from `Authorization: Bearer <jwt>` + live `SessionGate`.
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub principal: AuthPrincipal,
    pub net: RequestContext,
}

impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = ServerError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let net = ClientNetContext::from_request_parts(parts, state).await?.0;
        let auth_hdr = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                ServerError::Unauthorized("header Authorization Bearer diperlukan".to_owned())
            })?;
        let token = auth_hdr
            .strip_prefix("Bearer ")
            .or_else(|| auth_hdr.strip_prefix("bearer "))
            .ok_or_else(|| {
                ServerError::Unauthorized("skema Authorization harus Bearer".to_owned())
            })?;

        let principal = state.auth_service.verify_access_token(token)?;
        Ok(Self { principal, net })
    }
}

/// Principal extractor for `/api/v1/*` operational endpoints (`boot`, `meta`, `trees`, `docs`):
/// accepts test-injected `Extension<AuthPrincipal>` or verifies `Authorization: Bearer <jwt>`
/// via `AuthService` + `SessionGate`. Rejects unauthenticated callers with `401`.
#[derive(Debug, Clone)]
pub struct ApiV1Principal(pub AuthPrincipal);

impl FromRequestParts<AppState> for ApiV1Principal {
    type Rejection = ServerError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if let Some(principal) = parts.extensions.get::<AuthPrincipal>() {
            return Ok(Self(principal.clone()));
        }
        let user = AuthenticatedUser::from_request_parts(parts, state).await?;
        Ok(Self(user.principal))
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/bootstrap/status", get(bootstrap_status))
        .route(
            "/api/v1/auth/bootstrap/totp-enroll",
            post(bootstrap_totp_enroll),
        )
        .route("/api/v1/auth/bootstrap", post(bootstrap))
        .route("/api/v1/auth/challenge", post(issue_auth_challenge))
        .route("/api/v1/auth/register", post(register_with_code))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/totp/enroll", post(totp_enroll))
        .route("/api/v1/auth/totp/verify", post(totp_verify))
        .route("/api/v1/auth/totp/disable", post(totp_disable))
        .route("/api/v1/auth/security-pin", post(set_security_pin))
        .route("/api/v1/auth/refresh", post(refresh))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/me", get(me))
        .route("/api/v1/auth/devices/register", post(register_device))
}

async fn bootstrap_status(
    State(state): State<AppState>,
    net: ClientNetContext,
) -> Result<Json<Value>, ServerError> {
    let boot = state.auth_store.get_bootstrap_state().await?;
    let tier0_count = state.auth_store.count_tier0_accounts().await?;
    Ok(Json(json!({
        "locked": boot.is_locked || tier0_count > 0,
        "tier0_exists": tier0_count > 0,
        "setup_token_issued": boot.setup_token_hash_hex.is_some(),
        "is_loopback": net.0.is_loopback,
        "has_proxy_headers": net.0.has_proxy_headers,
    })))
}

#[derive(Debug, Deserialize)]
struct BootstrapTotpEnrollReq {
    username: String,
}

async fn bootstrap_totp_enroll(
    State(state): State<AppState>,
    net: ClientNetContext,
    Json(req): Json<BootstrapTotpEnrollReq>,
) -> Result<Json<TotpEnrollment>, ServerError> {
    if net.0.has_proxy_headers || !net.0.is_loopback {
        return Err(ServerError::Forbidden(
            "persiapan TOTP bootstrap hanya diizinkan dari loopback lokal".to_owned(),
        ));
    }
    let boot = state.auth_store.get_bootstrap_state().await?;
    let tier0_count = state.auth_store.count_tier0_accounts().await?;
    if boot.is_locked || tier0_count > 0 {
        return Err(ServerError::Conflict(
            "bootstrap Admin Server (Tier 0) sudah terkunci permanen".to_owned(),
        ));
    }
    let enrollment = state.auth_service.generate_totp_enrollment(&req.username)?;
    Ok(Json(enrollment))
}

async fn bootstrap(
    State(state): State<AppState>,
    net: ClientNetContext,
    Json(req): Json<BootstrapRequest>,
) -> Result<(StatusCode, Json<BootstrapResponse>), ServerError> {
    let resp = state.auth_service.bootstrap_tier0(req, net.0).await?;
    Ok((StatusCode::CREATED, Json(resp)))
}

async fn register_with_code(
    State(state): State<AppState>,
    net: ClientNetContext,
    Json(req): Json<RegisterWithCodeRequest>,
) -> Result<(StatusCode, Json<LoginResponse>), ServerError> {
    let resp = state.auth_service.register_with_code(req, net.0).await?;
    Ok((StatusCode::CREATED, Json(resp)))
}

async fn login(
    State(state): State<AppState>,
    net: ClientNetContext,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ServerError> {
    let resp = state.auth_service.login(req, net.0).await?;
    Ok(Json(resp))
}

#[derive(Debug, Deserialize)]
struct AuthChallengeRequest {
    #[serde(default = "default_challenge_purpose")]
    purpose: String,
}

fn default_challenge_purpose() -> String {
    "login".to_owned()
}

async fn issue_auth_challenge(
    State(state): State<AppState>,
    Json(req): Json<AuthChallengeRequest>,
) -> Result<Json<AuthChallengeResponse>, ServerError> {
    let resp = state.auth_service.issue_auth_challenge(&req.purpose)?;
    Ok(Json(resp))
}

async fn totp_enroll(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> Result<Json<TotpEnrollment>, ServerError> {
    let enrollment = state
        .auth_service
        .issue_pending_totp_enrollment(&auth.principal.auth_account_id, &auth.principal.username)?;
    Ok(Json(enrollment))
}

#[derive(Debug, Deserialize)]
struct TotpVerifyRequest {
    #[serde(default)]
    #[allow(dead_code)]
    secret_base32: Option<String>,
    code: String,
    #[serde(default)]
    current_totp_code: Option<String>,
}

async fn totp_verify(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<TotpVerifyRequest>,
) -> Result<Json<Value>, ServerError> {
    let mut account = state
        .auth_store
        .get_account_by_id(&auth.principal.auth_account_id)
        .await?
        .ok_or_else(|| ServerError::NotFound("akun tidak ditemukan".to_owned()))?;
    if account.totp_enabled {
        let Some(ref current_enc) = account.totp_secret_enc else {
            return Err(ServerError::Unauthorized(
                "2FA TOTP aktif tetapi rahasia lama tidak tersedia".to_owned(),
            ));
        };
        let current_secret = state.auth_service.decrypt_totp_secret(current_enc)?;
        let current_code = req.current_totp_code.as_deref().unwrap_or("");
        if !state
            .auth_service
            .verify_totp_code(&current_secret, &account.username, current_code)
        {
            return Err(ServerError::Unauthorized(
                "kode 2FA TOTP saat ini diperlukan untuk mengganti perangkat autentikator"
                    .to_owned(),
            ));
        }
    }
    let pending_secret = state
        .auth_service
        .get_pending_totp_secret(&auth.principal.auth_account_id)?;
    if !state
        .auth_service
        .verify_totp_code(&pending_secret, &auth.principal.username, &req.code)
    {
        return Err(ServerError::Unauthorized(
            "kode verifikasi TOTP tidak cocok".to_owned(),
        ));
    }
    state
        .auth_service
        .clear_pending_totp_secret(&auth.principal.auth_account_id);
    let (plain_codes, hashed_codes) = state.auth_service.generate_recovery_codes();
    account.totp_secret_enc = Some(state.auth_service.encrypt_totp_secret(&pending_secret)?);
    account.totp_enabled = true;
    account.recovery_code_hashes = hashed_codes;
    account.updated_at = Utc::now();
    state.auth_store.update_account(account).await?;

    state
        .auth_service
        .write_audit(
            "TOTP_ENABLED",
            Some(&auth.principal),
            None,
            None,
            Some("sys_auth_account"),
            Some(&auth.principal.auth_account_id),
            &auth.net,
            true,
            None,
            json!({}),
        )
        .await;

    Ok(Json(json!({
        "totp_enabled": true,
        "recovery_codes": plain_codes,
    })))
}

#[derive(Debug, Deserialize)]
struct SetSecurityPinRequest {
    new_pin: String,
    #[serde(default)]
    current_pin: Option<String>,
}

async fn set_security_pin(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<SetSecurityPinRequest>,
) -> Result<Json<Value>, ServerError> {
    let mut account = state
        .auth_store
        .get_account_by_id(&auth.principal.auth_account_id)
        .await?
        .ok_or_else(|| ServerError::NotFound("akun tidak ditemukan".to_owned()))?;
    if account.security_pin_hash.is_some() {
        state
            .auth_service
            .verify_account_security_pin(&account, req.current_pin.as_deref())
            .await?;
    }
    account.security_pin_hash = Some(state.auth_service.hash_security_pin(&req.new_pin).await?);
    account.updated_at = Utc::now();
    state.auth_store.update_account(account).await?;

    state
        .auth_service
        .write_audit(
            "SECURITY_PIN_UPDATED",
            Some(&auth.principal),
            None,
            None,
            Some("sys_auth_account"),
            Some(&auth.principal.auth_account_id),
            &auth.net,
            true,
            None,
            json!({}),
        )
        .await;

    Ok(Json(json!({ "security_pin_enabled": true })))
}

#[derive(Debug, Deserialize)]
struct TotpDisableRequest {
    #[serde(default)]
    totp_code: Option<String>,
    #[serde(default)]
    recovery_code: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    password: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    security_pin: Option<String>,
}

async fn totp_disable(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<TotpDisableRequest>,
) -> Result<Json<Value>, ServerError> {
    let mut account = state
        .auth_store
        .get_account_by_id(&auth.principal.auth_account_id)
        .await?
        .ok_or_else(|| ServerError::NotFound("akun tidak ditemukan".to_owned()))?;

    let mut verified = false;
    if let (Some(secret_enc), Some(code)) =
        (account.totp_secret_enc.as_deref(), req.totp_code.as_deref())
    {
        let decrypted = state.auth_service.decrypt_totp_secret(secret_enc)?;
        if state
            .auth_service
            .verify_totp_code(&decrypted, &account.username, code)
        {
            verified = true;
        }
    }
    if !verified && let Some(ref rec_code) = req.recovery_code {
        let candidate_hash =
            countimo_rbac::auth_service::sha256_hex(rec_code.trim().to_uppercase().as_bytes());
        if let Some(pos) = account
            .recovery_code_hashes
            .iter()
            .position(|h| countimo_rbac::auth_service::constant_time_eq_str(&candidate_hash, h))
        {
            account.recovery_code_hashes.remove(pos);
            verified = true;
        }
    }

    if !verified {
        return Err(ServerError::Unauthorized(
            "kode 2FA TOTP atau recovery code wajib untuk menonaktifkan 2FA (password saja tidak diizinkan)"
                .to_owned(),
        ));
    }

    account.totp_enabled = false;
    account.totp_secret_enc = None;
    account.updated_at = Utc::now();
    state.auth_store.update_account(account).await?;

    state
        .auth_service
        .write_audit(
            "TOTP_DISABLED",
            Some(&auth.principal),
            None,
            None,
            Some("sys_auth_account"),
            Some(&auth.principal.auth_account_id),
            &auth.net,
            true,
            None,
            json!({}),
        )
        .await;

    Ok(Json(json!({ "totp_enabled": false })))
}

#[derive(Debug, Deserialize)]
struct RefreshRequest {
    refresh_token: String,
}

async fn refresh(
    State(state): State<AppState>,
    net: ClientNetContext,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<LoginResponse>, ServerError> {
    let resp = state
        .auth_service
        .refresh(&req.refresh_token, net.0)
        .await?;
    Ok(Json(resp))
}

async fn logout(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> Result<Json<Value>, ServerError> {
    state.auth_service.logout(&auth.principal, auth.net).await?;
    Ok(Json(json!({ "logged_out": true })))
}

async fn me(auth: AuthenticatedUser) -> Json<AuthPrincipal> {
    Json(auth.principal)
}

#[derive(Debug, Deserialize)]
struct RegisterDeviceRequest {
    device_id: String,
    device_name: String,
    public_key_ed25519_b64: String,
    #[serde(default)]
    is_server_device: bool,
    password: String,
    #[serde(default)]
    totp_code: Option<String>,
    #[serde(default)]
    security_pin: Option<String>,
}

async fn register_device(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<RegisterDeviceRequest>,
) -> Result<(StatusCode, Json<DevicePublicKeyInfo>), ServerError> {
    if req.is_server_device && (!auth.principal.tier.is_admin_server() || !auth.net.is_loopback) {
        return Err(ServerError::Forbidden(
            "hanya Admin Server (Tier 0) dari loopback yang dapat mendaftarkan Server Device Key"
                .to_owned(),
        ));
    }
    let account = state
        .auth_store
        .get_account_by_id(&auth.principal.auth_account_id)
        .await?
        .ok_or_else(|| ServerError::NotFound("akun tidak ditemukan".to_owned()))?;
    if !state
        .auth_service
        .verify_password(&req.password, &account.password_hash)
        .await?
    {
        return Err(ServerError::Unauthorized(
            "kata sandi diperlukan untuk mendaftarkan perangkat baru".to_owned(),
        ));
    }
    if account.totp_enabled {
        let secret_enc = account.totp_secret_enc.as_deref().ok_or_else(|| {
            ServerError::Unauthorized("2FA TOTP tidak tersedia untuk verifikasi".to_owned())
        })?;
        let decrypted = state.auth_service.decrypt_totp_secret(secret_enc)?;
        let code = req.totp_code.as_deref().unwrap_or("");
        if !state
            .auth_service
            .verify_totp_code(&decrypted, &account.username, code)
        {
            return Err(ServerError::Unauthorized(
                "kode 2FA TOTP wajib valid untuk mendaftarkan perangkat baru".to_owned(),
            ));
        }
    }
    if account.security_pin_hash.is_some() {
        state
            .auth_service
            .verify_account_security_pin(&account, req.security_pin.as_deref())
            .await?;
    }
    let fingerprint = validate_ed25519_pubkey_and_fingerprint(&req.public_key_ed25519_b64)?;
    let now = Utc::now();
    let rec = DeviceSessionRecord {
        session_id: Uuid::new_v4().to_string(),
        auth_account_id: auth.principal.auth_account_id.clone(),
        device_id: req.device_id,
        device_name: req.device_name,
        public_key_ed25519_b64: req.public_key_ed25519_b64,
        fingerprint_sha256: fingerprint,
        is_server_device: req.is_server_device,
        revoked: false,
        revoked_at: None,
        last_ip: auth.net.remote_ip.map(|ip| ip.to_string()),
        last_seen_at: Some(now),
        created_at: now,
    };
    let saved = state.auth_store.upsert_device_session(rec).await?;
    state
        .auth_service
        .write_audit(
            "DEVICE_REGISTERED",
            Some(&auth.principal),
            None,
            None,
            Some("sys_device_session"),
            Some(&saved.session_id),
            &auth.net,
            true,
            None,
            json!({ "device_id": saved.device_id, "is_server_device": saved.is_server_device }),
        )
        .await;
    Ok((StatusCode::CREATED, Json(DevicePublicKeyInfo::from(&saved))))
}
