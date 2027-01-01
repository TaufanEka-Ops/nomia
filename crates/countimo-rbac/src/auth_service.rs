use std::collections::HashMap;
use std::net::IpAddr;
use std::path::Path;
use std::sync::{Arc, Mutex};

use argon2::password_hash::SaltString;
use argon2::{Algorithm, Argon2, Params, PasswordHash, PasswordHasher, PasswordVerifier, Version};
use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD as B64_STD, URL_SAFE_NO_PAD as B64_URL};
use chrono::{DateTime, Duration, Utc};
use countimo_types::{AiAccountPolicy, AiMode, AuthPrincipal, UserTier};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::RngCore;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use tokio::sync::Semaphore;
use totp_rs::{Algorithm as TotpAlgorithm, Secret, TOTP};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::RbacError;
use crate::crypto::{PURPOSE_TOTP, SecretCipher};
use crate::session_gate::{SessionGate, SessionStatus};
use crate::store::{
    AuditLogEntry, AuthAccountRecord, AuthStore, Clock, DeviceKeyVerifier, DeviceSessionRecord,
    Ed25519DeviceKeyVerifier, RefreshTokenRecord,
};

pub const ACCESS_TOKEN_TTL_SECONDS: u64 = 15 * 60;
pub const REFRESH_TOKEN_TTL_DAYS: i64 = 30;
pub const MAX_FAILED_LOGIN_ATTEMPTS: u32 = 5;
pub const MAX_REGISTER_FAILURES_PER_WINDOW: usize = 10;
pub const REGISTER_RATE_WINDOW_SECS: i64 = 300;
pub const AUTH_CHALLENGE_TTL_SECS: i64 = 60;
pub const TOTP_ENROLL_TTL_SECS: i64 = 600;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthChallengeResponse {
    pub challenge: String,
    pub purpose: String,
    pub expires_in_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestContext {
    pub remote_ip: Option<IpAddr>,
    pub is_loopback: bool,
    pub has_proxy_headers: bool,
}

impl RequestContext {
    pub fn loopback() -> Self {
        Self {
            remote_ip: Some(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)),
            is_loopback: true,
            has_proxy_headers: false,
        }
    }

    pub fn from_socket(ip: IpAddr, has_proxy_headers: bool) -> Self {
        Self {
            remote_ip: Some(ip),
            is_loopback: ip.is_loopback() && !has_proxy_headers,
            has_proxy_headers,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapRequest {
    pub setup_token: String,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub security_pin: Option<String>,
    #[serde(default)]
    pub totp_code: Option<String>,
    #[serde(default)]
    pub totp_secret_b32: Option<String>,
    pub device_name: String,
    pub device_public_key_ed25519_b64: String,
    #[serde(default)]
    pub device_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapResponse {
    pub principal: AuthPrincipal,
    pub tokens: TokenPair,
    pub recovery_codes: Vec<String>,
    pub device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub totp_code: Option<String>,
    pub recovery_code: Option<String>,
    pub device_id: String,
    pub device_signature_b64: Option<String>,
    #[serde(default)]
    pub challenge: Option<String>,
    #[serde(default)]
    pub device_name: Option<String>,
    #[serde(default)]
    pub device_public_key_ed25519_b64: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterWithCodeRequest {
    pub registration_code: String,
    pub username: String,
    pub password: String,
    pub device_name: String,
    pub device_id: String,
    pub device_public_key_ed25519_b64: String,
    #[serde(default)]
    pub device_signature_b64: Option<String>,
    #[serde(default)]
    pub challenge: Option<String>,
}

/// Generates a human-friendly, unambiguous registration code formatted as `CT-XXXX-XXXX`.
pub fn generate_registration_code() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut bytes = [0u8; 8];
    OsRng.fill_bytes(&mut bytes);
    let chars: String = bytes
        .iter()
        .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
        .collect();
    format!("CT-{}-{}", &chars[..4], &chars[4..8])
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub principal: AuthPrincipal,
    pub tokens: TokenPair,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotpEnrollment {
    pub secret_base32: String,
    pub otpauth_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JwtHeader {
    alg: &'static str,
    typ: &'static str,
    kid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JwtClaims {
    sub: String,
    user_id: String,
    username: String,
    tier: UserTier,
    device_id: String,
    session_id: String,
    roles: Vec<String>,
    module_profile: Option<String>,
    allowed_companies: Vec<String>,
    ai_policy: AiAccountPolicy,
    generation: u64,
    iat: i64,
    exp: i64,
}

type TimedEntryMap = Arc<Mutex<HashMap<String, (String, DateTime<Utc>)>>>;

/// Core authentication workflow seam (`S1A-1`).
pub struct AuthService<S: AuthStore, C: Clock> {
    store: Arc<S>,
    clock: Arc<C>,
    session_gate: Arc<SessionGate>,
    signing_key: SigningKey,
    key_id: String,
    argon_semaphore: Arc<Semaphore>,
    device_verifier: Arc<dyn DeviceKeyVerifier>,
    cipher: SecretCipher,
    register_failures: Arc<Mutex<HashMap<String, Vec<DateTime<Utc>>>>>,
    auth_challenges: TimedEntryMap,
    pending_totp: TimedEntryMap,
    dummy_password_hash: String,
}

impl<S: AuthStore, C: Clock> AuthService<S, C> {
    pub fn new(store: Arc<S>, clock: Arc<C>) -> Self {
        Self::with_key_hex_and_gate(store, clock, Arc::new(SessionGate::new()), None)
    }

    pub fn with_key_hex_and_gate(
        store: Arc<S>,
        clock: Arc<C>,
        session_gate: Arc<SessionGate>,
        signing_key_hex: Option<&str>,
    ) -> Self {
        let signing_key = if let Some(h) = signing_key_hex
            && let Ok(bytes) = hex::decode(h.trim())
            && let Ok(arr) = <[u8; 32]>::try_from(bytes.as_slice())
        {
            SigningKey::from_bytes(&arr)
        } else {
            let mut seed = [0u8; 32];
            OsRng.fill_bytes(&mut seed);
            SigningKey::from_bytes(&seed)
        };
        Self::with_dependencies(
            store,
            clock,
            session_gate,
            signing_key,
            Arc::new(Ed25519DeviceKeyVerifier),
        )
    }

    pub fn with_dependencies(
        store: Arc<S>,
        clock: Arc<C>,
        session_gate: Arc<SessionGate>,
        signing_key: SigningKey,
        device_verifier: Arc<dyn DeviceKeyVerifier>,
    ) -> Self {
        let pk_hash = Sha256::digest(signing_key.verifying_key().as_bytes());
        let key_id = hex::encode(&pk_hash[..8]);
        let dummy_password_hash = {
            let salt = SaltString::generate(&mut OsRng);
            let params = Params::new(19_456, 2, 1, None).expect("valid argon2 params");
            Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
                .hash_password(b"nomia-dummy-timing-guard", &salt)
                .expect("dummy argon2 hash")
                .to_string()
        };
        Self {
            store,
            clock,
            session_gate,
            signing_key,
            key_id,
            argon_semaphore: Arc::new(Semaphore::new(4)),
            device_verifier,
            cipher: SecretCipher::from_env(),
            register_failures: Arc::new(Mutex::new(HashMap::new())),
            auth_challenges: Arc::new(Mutex::new(HashMap::new())),
            pending_totp: Arc::new(Mutex::new(HashMap::new())),
            dummy_password_hash,
        }
    }

    pub fn with_cipher(mut self, cipher: SecretCipher) -> Self {
        self.cipher = cipher;
        self
    }

    pub fn cipher(&self) -> &SecretCipher {
        &self.cipher
    }

    pub fn encrypt_totp_secret(&self, secret_b32: &str) -> Result<String, RbacError> {
        self.cipher.encrypt_str(PURPOSE_TOTP, secret_b32.trim())
    }

    pub fn decrypt_totp_secret(&self, stored: &str) -> Result<Zeroizing<String>, RbacError> {
        self.cipher.decrypt_or_legacy(PURPOSE_TOTP, stored)
    }

    /// Issues a single-use random challenge (`TTL = 60s`) for Ed25519 device proof-of-possession.
    pub fn issue_auth_challenge(&self, purpose: &str) -> Result<AuthChallengeResponse, RbacError> {
        let norm_purpose = match purpose.trim().to_ascii_lowercase().as_str() {
            "login" => "login",
            "register" => "register",
            other => {
                return Err(RbacError::Validation(format!(
                    "tujuan challenge tidak valid: '{other}' (login|register)"
                )));
            }
        };
        let now = self.clock.now();
        let expires_at = now + Duration::seconds(AUTH_CHALLENGE_TTL_SECS);
        let challenge = format!("nomia-{norm_purpose}:{}", generate_random_token());
        let mut map = self.auth_challenges.lock().expect("auth challenge lock");
        map.retain(|_, (_, exp)| *exp > now);
        if map.len() >= 4096 {
            return Err(RbacError::TooManyRequests(
                "antrean challenge autentikasi penuh; coba lagi beberapa detik lagi".to_owned(),
            ));
        }
        map.insert(challenge.clone(), (norm_purpose.to_owned(), expires_at));
        Ok(AuthChallengeResponse {
            challenge,
            purpose: norm_purpose.to_owned(),
            expires_in_seconds: AUTH_CHALLENGE_TTL_SECS as u64,
        })
    }

    /// Atomically verifies and consumes a server-issued single-use Ed25519 challenge.
    pub fn consume_auth_challenge(
        &self,
        challenge: &str,
        expected_purpose: &str,
    ) -> Result<String, RbacError> {
        let now = self.clock.now();
        let mut map = self.auth_challenges.lock().expect("auth challenge lock");
        map.retain(|_, (_, exp)| *exp > now);
        let trimmed = challenge.trim();
        let Some((purpose, exp)) = map.remove(trimmed) else {
            return Err(RbacError::Unauthorized(
                "challenge autentikasi tidak valid, sudah dipakai, atau kedaluwarsa".to_owned(),
            ));
        };
        if exp <= now || purpose != expected_purpose {
            return Err(RbacError::Unauthorized(
                "challenge autentikasi kedaluwarsa atau tidak sesuai tujuan".to_owned(),
            ));
        }
        Ok(trimmed.to_owned())
    }

    /// Generates and stores a server-side encrypted pending TOTP enrollment secret (TTL 10 min).
    pub fn issue_pending_totp_enrollment(
        &self,
        auth_account_id: &str,
        username: &str,
    ) -> Result<TotpEnrollment, RbacError> {
        let enrollment = self.generate_totp_enrollment(username)?;
        let enc = self.encrypt_totp_secret(&enrollment.secret_base32)?;
        let now = self.clock.now();
        let exp = now + Duration::seconds(TOTP_ENROLL_TTL_SECS);
        let mut map = self.pending_totp.lock().expect("pending totp lock");
        map.retain(|_, (_, e)| *e > now);
        if map.len() >= 4096 && !map.contains_key(auth_account_id) {
            return Err(RbacError::TooManyRequests(
                "antrean pendaftaran TOTP penuh; coba lagi sebentar".to_owned(),
            ));
        }
        map.insert(auth_account_id.to_owned(), (enc, exp));
        Ok(enrollment)
    }

    pub fn get_pending_totp_secret(
        &self,
        auth_account_id: &str,
    ) -> Result<Zeroizing<String>, RbacError> {
        let now = self.clock.now();
        let mut map = self.pending_totp.lock().expect("pending totp lock");
        map.retain(|_, (_, e)| *e > now);
        let Some((enc, _)) = map.get(auth_account_id) else {
            return Err(RbacError::Validation(
                "sesi pendaftaran 2FA TOTP tidak ditemukan atau kedaluwarsa; mulai ulang dari Enroll".to_owned(),
            ));
        };
        self.decrypt_totp_secret(enc)
    }

    pub fn clear_pending_totp_secret(&self, auth_account_id: &str) {
        let mut map = self.pending_totp.lock().expect("pending totp lock");
        map.remove(auth_account_id);
    }

    /// Hydrates in-memory `SessionGate` from persistent PostgreSQL state on server startup.
    pub async fn hydrate_session_gate(&self) -> Result<(), RbacError> {
        let ks = self.store.get_kill_switch().await?;
        self.session_gate.set_kill_switch(ks);
        for sess_id in self.store.list_revoked_session_ids().await? {
            self.session_gate.revoke_session(&sess_id);
        }
        for acc_id in self.store.list_inactive_account_ids().await? {
            self.session_gate.revoke_account(&acc_id);
        }
        for (acc_id, generation) in self.store.list_account_token_generations().await? {
            self.session_gate
                .set_account_generation(&acc_id, generation);
        }
        Ok(())
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn store_arc(&self) -> Arc<S> {
        Arc::clone(&self.store)
    }

    pub fn clock(&self) -> &C {
        &self.clock
    }

    pub fn session_gate(&self) -> &Arc<SessionGate> {
        &self.session_gate
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }

    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    pub fn validate_security_pin(pin: &str) -> Result<&str, RbacError> {
        let trimmed = pin.trim();
        if trimmed.len() != 6 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
            return Err(RbacError::Validation(
                "PIN keamanan wajib terdiri dari tepat 6 digit angka".to_owned(),
            ));
        }
        Ok(trimmed)
    }

    pub async fn verify_account_security_pin(
        &self,
        account: &AuthAccountRecord,
        pin: Option<&str>,
    ) -> Result<(), RbacError> {
        let Some(ref stored_hash) = account.security_pin_hash else {
            return Ok(());
        };
        let now = self.clock.now();
        if let Some(locked_until) = account.locked_until
            && locked_until > now
        {
            let remaining = (locked_until - now).num_seconds().max(1);
            return Err(RbacError::TooManyRequests(format!(
                "akun terkunci sementara akibat gagal verifikasi berulang; coba lagi dalam {remaining} detik"
            )));
        }
        let provided = pin
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                RbacError::Unauthorized(
                    "PIN keamanan 6-digit diperlukan untuk tindakan sensitif ini".to_owned(),
                )
            })?;
        let valid = self.verify_password(provided, stored_hash).await?;
        if !valid {
            let next_failures = account.failed_attempts.saturating_add(1);
            let locked_until = if next_failures >= MAX_FAILED_LOGIN_ATTEMPTS {
                let exp = (next_failures - MAX_FAILED_LOGIN_ATTEMPTS).min(7);
                let secs = 30_i64.saturating_mul(2_i64.pow(exp));
                Some(now + Duration::seconds(secs))
            } else {
                None
            };
            self.store
                .update_login_failure(&account.auth_account_id, next_failures, locked_until)
                .await?;
            if locked_until.is_some() {
                return Err(RbacError::TooManyRequests(
                    "terlalu banyak percobaan PIN gagal; akun terkunci sementara".to_owned(),
                ));
            }
            return Err(RbacError::Unauthorized(
                "PIN keamanan 6-digit salah".to_owned(),
            ));
        }
        if account.failed_attempts > 0 || account.locked_until.is_some() {
            self.store
                .update_login_failure(&account.auth_account_id, 0, None)
                .await?;
        }
        Ok(())
    }

    pub fn tier0_requires_loopback(tier: UserTier, is_loopback: bool) -> Result<(), RbacError> {
        if tier.is_admin_server() && !is_loopback {
            return Err(RbacError::Forbidden(
                "Admin Server (Tier 0) hanya diizinkan melalui koneksi loopback (127.0.0.1 / ::1)"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    pub async fn hash_password(&self, password: &str) -> Result<String, RbacError> {
        if password.len() < 8 {
            return Err(RbacError::Validation(
                "kata sandi minimal 8 karakter".to_owned(),
            ));
        }
        self.hash_secret_argon2(password).await
    }

    pub async fn hash_security_pin(&self, pin: &str) -> Result<String, RbacError> {
        let valid = Self::validate_security_pin(pin)?;
        self.hash_secret_argon2(valid).await
    }

    async fn hash_secret_argon2(&self, value: &str) -> Result<String, RbacError> {
        let permit = self
            .argon_semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
        let secret = Zeroizing::new(value.to_owned());
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let salt = SaltString::generate(&mut OsRng);
            let params =
                Params::new(19_456, 2, 1, None).map_err(|e| RbacError::Storage(e.to_string()))?;
            let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
            argon2
                .hash_password(secret.as_bytes(), &salt)
                .map(|h| h.to_string())
                .map_err(|e| RbacError::Storage(e.to_string()))
        })
        .await
        .map_err(|e| RbacError::Storage(e.to_string()))?
    }

    pub async fn verify_password(&self, password: &str, hash: &str) -> Result<bool, RbacError> {
        let permit = self
            .argon_semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
        let secret = Zeroizing::new(password.to_owned());
        let stored_hash = hash.to_owned();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let Ok(parsed) = PasswordHash::new(&stored_hash) else {
                return Ok(false);
            };
            let argon2 = Argon2::default();
            Ok(argon2.verify_password(secret.as_bytes(), &parsed).is_ok())
        })
        .await
        .map_err(|e| RbacError::Storage(e.to_string()))?
    }

    pub fn generate_totp_enrollment(&self, username: &str) -> Result<TotpEnrollment, RbacError> {
        let secret = Secret::generate_secret();
        let secret_b32 = secret.to_encoded().to_string();
        let bytes = secret
            .to_bytes()
            .map_err(|e| RbacError::Validation(format!("secret TOTP tidak valid: {e}")))?;
        let totp = TOTP::new(
            TotpAlgorithm::SHA1,
            6,
            1,
            30,
            bytes,
            Some("Nomia".to_owned()),
            username.to_owned(),
        )
        .map_err(|e| RbacError::Validation(format!("gagal membuat TOTP: {e}")))?;
        Ok(TotpEnrollment {
            secret_base32: secret_b32,
            otpauth_url: totp.get_url(),
        })
    }

    pub fn verify_totp_code(&self, secret_b32: &str, username: &str, code: &str) -> bool {
        let Ok(bytes) = Secret::Encoded(secret_b32.trim().to_owned()).to_bytes() else {
            return false;
        };
        let Ok(totp) = TOTP::new(
            TotpAlgorithm::SHA1,
            6,
            1,
            30,
            bytes,
            Some("Nomia".to_owned()),
            username.to_owned(),
        ) else {
            return false;
        };
        let unix_ts = self.clock.now().timestamp().max(0) as u64;
        totp.check(code.trim(), unix_ts)
    }

    pub fn generate_recovery_codes(&self) -> (Vec<String>, Vec<String>) {
        const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let mut plain = Vec::with_capacity(8);
        let mut hashes = Vec::with_capacity(8);
        let mut bytes = [0u8; 8];
        for _ in 0..8 {
            OsRng.fill_bytes(&mut bytes);
            let part1: String = bytes[..4]
                .iter()
                .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
                .collect();
            let part2: String = bytes[4..]
                .iter()
                .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
                .collect();
            let code = format!("{part1}-{part2}");
            hashes.push(sha256_hex(code.as_bytes()));
            plain.push(code);
        }
        (plain, hashes)
    }

    pub async fn issue_setup_token(&self, token_file: Option<&Path>) -> Result<String, RbacError> {
        let state = self.store.get_bootstrap_state().await?;
        let tier0_count = self.store.count_tier0_accounts().await?;
        if state.is_locked || tier0_count > 0 {
            return Err(RbacError::Conflict(
                "bootstrap Admin Server (Tier 0) sudah terkunci permanen".to_owned(),
            ));
        }
        let mut raw = [0u8; 24];
        OsRng.fill_bytes(&mut raw);
        let token = Zeroizing::new(B64_URL.encode(raw));
        let token_hash = sha256_hex(token.as_bytes());
        self.store.set_setup_token_hash(token_hash).await?;

        if let Some(path) = token_file {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| RbacError::Storage(e.to_string()))?;
            }
            std::fs::write(path, format!("{}\n", token.as_str()))
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
                    .map_err(|e| RbacError::Storage(e.to_string()))?;
            }
        }
        Ok(token.to_string())
    }

    pub async fn bootstrap_tier0(
        &self,
        req: BootstrapRequest,
        ctx: RequestContext,
    ) -> Result<BootstrapResponse, RbacError> {
        if ctx.has_proxy_headers || !ctx.is_loopback {
            self.write_audit(
                "TIER0_BOOTSTRAP_BLOCKED",
                None,
                Some(req.username.clone()),
                Some(UserTier::Tier0AdminServer),
                None,
                None,
                &ctx,
                false,
                Some("bootstrap wajib loopback tanpa header proxy"),
                json!({}),
            )
            .await;
            return Err(RbacError::Forbidden(
                "bootstrap Admin Server (Tier 0) wajib dari koneksi loopback langsung (tanpa proxy header)"
                    .to_owned(),
            ));
        }

        let boot_state = self.store.get_bootstrap_state().await?;
        let tier0_count = self.store.count_tier0_accounts().await?;
        if boot_state.is_locked || tier0_count > 0 {
            return Err(RbacError::Conflict(
                "bootstrap Admin Server (Tier 0) sudah terkunci permanen".to_owned(),
            ));
        }

        let Some(expected_hash) = boot_state.setup_token_hash_hex else {
            return Err(RbacError::Unauthorized(
                "One-Time Setup Token belum diterbitkan".to_owned(),
            ));
        };
        let provided_hash = sha256_hex(req.setup_token.trim().as_bytes());
        if !constant_time_eq_str(&provided_hash, &expected_hash) {
            self.write_audit(
                "TIER0_BOOTSTRAP_INVALID_TOKEN",
                None,
                Some(req.username.clone()),
                Some(UserTier::Tier0AdminServer),
                None,
                None,
                &ctx,
                false,
                Some("setup token tidak cocok"),
                json!({}),
            )
            .await;
            return Err(RbacError::Unauthorized(
                "One-Time Setup Token tidak valid".to_owned(),
            ));
        }

        let security_pin_hash = match req
            .security_pin
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(pin) => Some(self.hash_security_pin(pin).await?),
            None => None,
        };

        let (totp_secret_enc, totp_enabled) = match req
            .totp_secret_b32
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(secret_b32) => {
                let code = req.totp_code.as_deref().unwrap_or("");
                if !self.verify_totp_code(secret_b32, &req.username, code) {
                    return Err(RbacError::Unauthorized(
                        "kode 2FA TOTP tidak valid".to_owned(),
                    ));
                }
                (Some(self.encrypt_totp_secret(secret_b32)?), true)
            }
            None => (None, false),
        };

        if security_pin_hash.is_none() && !totp_enabled {
            return Err(RbacError::Validation(
                "PIN keamanan 6-digit atau kode 2FA TOTP wajib diisi saat bootstrap".to_owned(),
            ));
        }

        let fingerprint =
            validate_ed25519_pubkey_and_fingerprint(&req.device_public_key_ed25519_b64)?;
        let password_hash = self.hash_password(&req.password).await?;
        let (recovery_plain, recovery_hashes) = self.generate_recovery_codes();
        let now = self.clock.now();
        let account_id = Uuid::new_v4().to_string();
        let session_id = Uuid::new_v4().to_string();
        let device_id = req
            .device_id
            .unwrap_or_else(|| format!("server-{}", &fingerprint[..12]));

        let account = AuthAccountRecord {
            auth_account_id: account_id.clone(),
            user_id: req.username.clone(),
            username: req.username.clone(),
            password_hash,
            security_pin_hash,
            tier: UserTier::Tier0AdminServer,
            totp_secret_enc,
            totp_enabled,
            recovery_code_hashes: recovery_hashes,
            failed_attempts: 0,
            locked_until: None,
            is_active: true,
            roles: vec![
                "Administrator".to_owned(),
                "System Manager".to_owned(),
                "Script Manager".to_owned(),
                "Workspace Manager".to_owned(),
                "All".to_owned(),
                "Desk User".to_owned(),
                "Flow User".to_owned(),
            ],
            module_profile: None,
            allowed_companies: Vec::new(),
            ai_policy: AiAccountPolicy {
                ai_enabled: true,
                ai_mode: AiMode::FullWithConfirmation,
                allowed_llm_providers: vec![
                    "openai_compatible".to_owned(),
                    "gemini".to_owned(),
                    "anthropic".to_owned(),
                    "ollama".to_owned(),
                ],
                max_transaction_amount_ai: rust_decimal::Decimal::from(999_999_999_999i64),
                blocked_tools: Vec::new(),
                require_pin_above_amount: None,
            },
            last_login_at: Some(now),
            created_at: now,
            updated_at: now,
        };

        let device = DeviceSessionRecord {
            session_id: session_id.clone(),
            auth_account_id: account_id.clone(),
            device_id: device_id.clone(),
            device_name: req.device_name,
            public_key_ed25519_b64: req.device_public_key_ed25519_b64,
            fingerprint_sha256: fingerprint,
            is_server_device: true,
            revoked: false,
            revoked_at: None,
            last_ip: ctx.remote_ip.map(|ip| ip.to_string()),
            last_seen_at: Some(now),
            created_at: now,
        };

        self.store
            .complete_bootstrap_tier0(account.clone(), device.clone(), now)
            .await?;

        let principal = account.to_principal(device_id.clone(), session_id.clone());
        let tokens = self.issue_tokens(&principal, &session_id, now).await?;

        self.write_audit(
            "TIER0_BOOTSTRAP",
            Some(&principal),
            None,
            None,
            Some("sys_auth_account"),
            Some(&account_id),
            &ctx,
            true,
            Some("bootstrap Admin Server selesai dan terkunci permanen"),
            json!({ "device_id": device_id }),
        )
        .await;

        Ok(BootstrapResponse {
            principal,
            tokens,
            recovery_codes: recovery_plain,
            device_id,
        })
    }

    pub async fn login(
        &self,
        req: LoginRequest,
        ctx: RequestContext,
    ) -> Result<LoginResponse, RbacError> {
        let now = self.clock.now();
        let Some(account) = self.store.get_account_by_username(&req.username).await? else {
            // Timing guard: run Argon2 verification against a dummy hash to prevent user enumeration.
            let _ = self
                .verify_password(&req.password, &self.dummy_password_hash)
                .await;
            self.write_audit(
                "LOGIN_FAILED",
                None,
                Some(req.username.clone()),
                None,
                None,
                None,
                &ctx,
                false,
                Some("akun tidak ditemukan"),
                json!({}),
            )
            .await;
            return Err(RbacError::Unauthorized(
                "nama pengguna atau kata sandi salah".to_owned(),
            ));
        };

        if let Some(locked_until) = account.locked_until
            && locked_until > now
        {
            let _ = self
                .verify_password(&req.password, &self.dummy_password_hash)
                .await;
            let remaining = (locked_until - now).num_seconds().max(1);
            return Err(RbacError::TooManyRequests(format!(
                "akun terkunci sementara akibat gagal login berulang; coba lagi dalam {remaining} detik"
            )));
        }

        if account.tier.is_admin_server() && (ctx.has_proxy_headers || !ctx.is_loopback) {
            let _ = self
                .verify_password(&req.password, &self.dummy_password_hash)
                .await;
            self.write_audit(
                "TIER0_NON_LOOPBACK_BLOCKED",
                None,
                Some(account.username.clone()),
                Some(account.tier),
                None,
                None,
                &ctx,
                false,
                Some("login Tier 0 ditolak dari non-loopback atau membawa header proxy"),
                json!({ "has_proxy_headers": ctx.has_proxy_headers }),
            )
            .await;
            return Err(RbacError::Forbidden(
                "Admin Server (Tier 0) wajib login langsung dari loopback (tanpa proxy header)"
                    .to_owned(),
            ));
        }

        if !self
            .verify_password(&req.password, &account.password_hash)
            .await?
        {
            let next_failures = account.failed_attempts.saturating_add(1);
            let locked_until = if next_failures >= MAX_FAILED_LOGIN_ATTEMPTS {
                let exp = (next_failures - MAX_FAILED_LOGIN_ATTEMPTS).min(7);
                let secs = 30_i64.saturating_mul(2_i64.pow(exp));
                Some(now + Duration::seconds(secs))
            } else {
                None
            };
            self.store
                .update_login_failure(&account.auth_account_id, next_failures, locked_until)
                .await?;
            self.write_audit(
                "LOGIN_FAILED",
                None,
                Some(account.username.clone()),
                Some(account.tier),
                None,
                None,
                &ctx,
                false,
                Some("kata sandi salah"),
                json!({ "failed_attempts": next_failures, "locked_until": locked_until }),
            )
            .await;
            if locked_until.is_some() {
                return Err(RbacError::TooManyRequests(
                    "terlalu banyak percobaan gagal; akun terkunci sementara".to_owned(),
                ));
            }
            return Err(RbacError::Unauthorized(
                "nama pengguna atau kata sandi salah".to_owned(),
            ));
        }

        if !account.is_active {
            return Err(RbacError::Forbidden(
                "akun dinonaktifkan oleh Admin Server".to_owned(),
            ));
        }

        let mut updated_recovery_hashes: Option<Vec<String>> = None;
        if account.totp_enabled {
            let mut mfa_ok = false;
            if let (Some(secret_stored), Some(code)) =
                (account.totp_secret_enc.as_deref(), req.totp_code.as_deref())
            {
                let decrypted = self.decrypt_totp_secret(secret_stored)?;
                if self.verify_totp_code(&decrypted, &account.username, code) {
                    mfa_ok = true;
                }
            }
            if !mfa_ok && let Some(ref rec_code) = req.recovery_code {
                let candidate_hash = sha256_hex(rec_code.trim().to_uppercase().as_bytes());
                if let Some(pos) = account
                    .recovery_code_hashes
                    .iter()
                    .position(|h| constant_time_eq_str(&candidate_hash, h))
                {
                    let mut remaining = account.recovery_code_hashes.clone();
                    remaining.remove(pos);
                    updated_recovery_hashes = Some(remaining);
                    mfa_ok = true;
                }
            }
            if !mfa_ok {
                return Err(RbacError::Unauthorized(
                    "kode 2FA TOTP atau recovery code wajib dan valid".to_owned(),
                ));
            }
        }

        let existing_device = self
            .store
            .get_device_session(&account.auth_account_id, &req.device_id)
            .await?;

        let mut dev = match existing_device {
            Some(dev) => {
                if dev.revoked {
                    return Err(RbacError::Unauthorized(
                        "sesi perangkat ini telah dicabut oleh Admin Server".to_owned(),
                    ));
                }
                if account.tier.is_admin_server() && !dev.is_server_device {
                    return Err(RbacError::Forbidden(
                        "perangkat ini bukan Server Device Key aktif untuk Tier 0".to_owned(),
                    ));
                }
                dev
            }
            None => {
                // Akun operasional (Tier 1..4) dapat masuk dari browser/PC baru cukup dengan
                // username + password valid selama menyertakan Device Key & tanda tangan Ed25519
                // atas challenge server. Tier 0 (Admin Server) tetap terkunci ke Server Device Key,
                // dan perangkat yang sudah pernah dicabut (revoked) tetap ditolak pada cabang Some(dev).
                let is_non_tier0 = !account.tier.is_admin_server();
                let pk_b64 = req
                    .device_public_key_ed25519_b64
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                let has_sig = req
                    .device_signature_b64
                    .as_deref()
                    .is_some_and(|s| !s.trim().is_empty());
                if !is_non_tier0 || pk_b64.is_none() || !has_sig {
                    return Err(RbacError::Forbidden(
                        "perangkat belum terdaftar; gunakan kode registrasi atau hubungi Admin Server"
                            .to_owned(),
                    ));
                }
                let pk_b64 = pk_b64.unwrap();
                let fingerprint = validate_ed25519_pubkey_and_fingerprint(pk_b64)?;
                let device_name = req
                    .device_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Perangkat Pertama")
                    .to_owned();
                DeviceSessionRecord {
                    session_id: Uuid::new_v4().to_string(),
                    auth_account_id: account.auth_account_id.clone(),
                    device_id: req.device_id.clone(),
                    device_name,
                    public_key_ed25519_b64: pk_b64.to_owned(),
                    fingerprint_sha256: fingerprint,
                    is_server_device: false,
                    revoked: false,
                    revoked_at: None,
                    last_ip: ctx.remote_ip.map(|ip| ip.to_string()),
                    last_seen_at: Some(now),
                    created_at: now,
                }
            }
        };
        let sig_b64 = req.device_signature_b64.as_deref().ok_or_else(|| {
            RbacError::Unauthorized("tanda tangan Device Key Ed25519 wajib disertakan".to_owned())
        })?;
        let raw_challenge = req.challenge.as_deref().ok_or_else(|| {
            RbacError::Unauthorized(
                "challenge nonce server wajib disertakan (panggil POST /api/v1/auth/challenge)"
                    .to_owned(),
            )
        })?;
        let msg = self.consume_auth_challenge(raw_challenge, "login")?;
        self.device_verifier.verify_ed25519(
            &dev.public_key_ed25519_b64,
            msg.as_bytes(),
            sig_b64,
        )?;
        dev.last_ip = ctx.remote_ip.map(|ip| ip.to_string());
        dev.last_seen_at = Some(now);
        let device_session = self.store.upsert_device_session(dev).await?;

        self.session_gate
            .restore_session(&device_session.session_id);
        self.store
            .record_login_success(&account.auth_account_id, now, updated_recovery_hashes)
            .await?;

        let principal = account.to_principal(req.device_id, device_session.session_id.clone());
        let tokens = self
            .issue_tokens(&principal, &device_session.session_id, now)
            .await?;

        self.write_audit(
            "LOGIN_SUCCESS",
            Some(&principal),
            None,
            None,
            None,
            None,
            &ctx,
            true,
            None,
            json!({ "device_id": principal.device_id }),
        )
        .await;

        Ok(LoginResponse { principal, tokens })
    }

    fn check_register_rate_limit(
        &self,
        ctx: &RequestContext,
        now: DateTime<Utc>,
    ) -> Result<(), RbacError> {
        let key = ctx
            .remote_ip
            .map(|ip| ip.to_string())
            .unwrap_or_else(|| "unknown".to_owned());
        let cutoff = now - Duration::seconds(REGISTER_RATE_WINDOW_SECS);
        let mut map = self.register_failures.lock().expect("register rate lock");
        let entries = map.entry(key).or_default();
        entries.retain(|ts| *ts > cutoff);
        if entries.len() >= MAX_REGISTER_FAILURES_PER_WINDOW {
            return Err(RbacError::TooManyRequests(
                "terlalu banyak percobaan kode registrasi gagal; coba lagi beberapa menit lagi"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    fn record_register_failure(&self, ctx: &RequestContext, now: DateTime<Utc>) {
        let key = ctx
            .remote_ip
            .map(|ip| ip.to_string())
            .unwrap_or_else(|| "unknown".to_owned());
        let cutoff = now - Duration::seconds(REGISTER_RATE_WINDOW_SECS);
        let mut map = self.register_failures.lock().expect("register rate lock");
        let entries = map.entry(key).or_default();
        entries.retain(|ts| *ts > cutoff);
        entries.push(now);
    }

    /// Registers a new client computer (Ed25519 Device Key) and creates its staff account
    /// using a quota-limited registration code generated by Tier 0 Admin Server.
    pub async fn register_with_code(
        &self,
        req: RegisterWithCodeRequest,
        ctx: RequestContext,
    ) -> Result<LoginResponse, RbacError> {
        let now = self.clock.now();
        self.check_register_rate_limit(&ctx, now)?;

        let username = req.username.trim().to_owned();
        if username.len() < 3 {
            return Err(RbacError::Validation(
                "nama pengguna minimal 3 karakter".to_owned(),
            ));
        }
        if req.password.len() < 8 {
            return Err(RbacError::Validation(
                "kata sandi minimal 8 karakter".to_owned(),
            ));
        }
        let code_norm = req.registration_code.trim().to_ascii_uppercase();
        if code_norm.is_empty() {
            return Err(RbacError::Validation(
                "kode registrasi wajib diisi".to_owned(),
            ));
        }
        if self
            .store
            .get_account_by_username(&username)
            .await?
            .is_some()
        {
            return Err(RbacError::Conflict(format!(
                "nama pengguna '{username}' sudah terdaftar"
            )));
        }

        let fingerprint =
            validate_ed25519_pubkey_and_fingerprint(&req.device_public_key_ed25519_b64)?;
        let sig_b64 = req.device_signature_b64.as_deref().ok_or_else(|| {
            RbacError::Unauthorized(
                "tanda tangan Device Key Ed25519 wajib disertakan saat registrasi".to_owned(),
            )
        })?;
        let raw_challenge = req.challenge.as_deref().ok_or_else(|| {
            RbacError::Unauthorized(
                "challenge nonce server wajib disertakan saat registrasi (panggil POST /api/v1/auth/challenge)"
                    .to_owned(),
            )
        })?;
        let msg = self.consume_auth_challenge(raw_challenge, "register")?;
        self.device_verifier.verify_ed25519(
            &req.device_public_key_ed25519_b64,
            msg.as_bytes(),
            sig_b64,
        )?;

        let preview = self.store.get_registration_code_by_code(&code_norm).await?;
        let valid_preview = preview.filter(|rec| {
            rec.is_active
                && rec.used_count < rec.max_uses
                && rec.expires_at.is_none_or(|exp| exp > now)
        });
        let Some(code_meta) = valid_preview else {
            self.record_register_failure(&ctx, now);
            self.write_audit(
                "REGISTER_CODE_REJECTED",
                None,
                Some(username),
                None,
                None,
                None,
                &ctx,
                false,
                Some("kode registrasi tidak valid, kedaluwarsa, atau kuota penuh"),
                json!({ "code": code_norm }),
            )
            .await;
            return Err(RbacError::Forbidden(
                "kode registrasi tidak valid, sudah dicabut, kedaluwarsa, atau kuota perangkat penuh"
                    .to_owned(),
            ));
        };

        let tier = if code_meta.default_tier.is_admin_server() {
            UserTier::Tier3Staff
        } else {
            code_meta.default_tier
        };
        let roles = if code_meta.roles.is_empty() {
            vec![
                "All".to_owned(),
                "Desk User".to_owned(),
                "Employee".to_owned(),
                "Flow User".to_owned(),
            ]
        } else {
            code_meta.roles.clone()
        };

        let password_hash = self.hash_password(&req.password).await?;
        let account_id = Uuid::new_v4().to_string();
        let session_id = Uuid::new_v4().to_string();
        let device_name = if req.device_name.trim().is_empty() {
            req.device_id.clone()
        } else {
            req.device_name.trim().to_owned()
        };

        let account = AuthAccountRecord {
            auth_account_id: account_id.clone(),
            user_id: username.clone(),
            username: username.clone(),
            password_hash,
            security_pin_hash: None,
            tier,
            totp_secret_enc: None,
            totp_enabled: false,
            recovery_code_hashes: vec![],
            failed_attempts: 0,
            locked_until: None,
            is_active: true,
            roles,
            module_profile: None,
            allowed_companies: code_meta.allowed_companies.clone(),
            ai_policy: AiAccountPolicy {
                ai_enabled: true,
                ai_mode: match tier {
                    UserTier::Tier4Auditor => AiMode::ReadOnly,
                    UserTier::Tier3Staff => AiMode::DraftOnly,
                    UserTier::Tier0AdminServer | UserTier::Tier1AdminOps | UserTier::Tier2Head => {
                        AiMode::FullWithConfirmation
                    }
                },
                allowed_llm_providers: vec!["ollama".to_owned()],
                max_transaction_amount_ai: if tier == UserTier::Tier4Auditor {
                    rust_decimal::Decimal::ZERO
                } else {
                    rust_decimal::Decimal::from(25_000_000u64)
                },
                blocked_tools: if tier == UserTier::Tier4Auditor {
                    vec![
                        "buat_dokumen_draf".to_owned(),
                        "ubah_dokumen_draf".to_owned(),
                        "hapus_dokumen_draf".to_owned(),
                        "jalankan_aksi_dokumen".to_owned(),
                        "eksekusi_kalkulasi_terbatas".to_owned(),
                    ]
                } else {
                    vec![]
                },
                require_pin_above_amount: None,
            },
            last_login_at: Some(now),
            created_at: now,
            updated_at: now,
        };

        let device = DeviceSessionRecord {
            session_id: session_id.clone(),
            auth_account_id: account_id.clone(),
            device_id: req.device_id.clone(),
            device_name: device_name.clone(),
            public_key_ed25519_b64: req.device_public_key_ed25519_b64,
            fingerprint_sha256: fingerprint,
            is_server_device: false,
            revoked: false,
            revoked_at: None,
            last_ip: ctx.remote_ip.map(|ip| ip.to_string()),
            last_seen_at: Some(now),
            created_at: now,
        };

        let Some(code_rec) = self
            .store
            .complete_registration_with_code(&code_norm, now, account.clone(), device)
            .await?
        else {
            self.record_register_failure(&ctx, now);
            return Err(RbacError::Forbidden(
                "kode registrasi tidak valid, sudah dicabut, kedaluwarsa, atau kuota perangkat penuh"
                    .to_owned(),
            ));
        };

        self.session_gate.restore_session(&session_id);

        let principal = account.to_principal(req.device_id.clone(), session_id.clone());
        let tokens = self.issue_tokens(&principal, &session_id, now).await?;

        self.write_audit(
            "DEVICE_REGISTERED_WITH_CODE",
            Some(&principal),
            None,
            None,
            None,
            None,
            &ctx,
            true,
            None,
            json!({
                "code_id": code_rec.code_id,
                "code": code_rec.code,
                "device_id": req.device_id,
                "device_name": device_name,
                "used_count": code_rec.used_count,
                "max_uses": code_rec.max_uses,
            }),
        )
        .await;

        Ok(LoginResponse { principal, tokens })
    }

    pub async fn refresh(
        &self,
        raw_refresh_token: &str,
        ctx: RequestContext,
    ) -> Result<LoginResponse, RbacError> {
        let now = self.clock.now();
        let token_hash = sha256_hex(raw_refresh_token.trim().as_bytes());
        let Some(stored) = self.store.get_refresh_token_by_hash(&token_hash).await? else {
            return Err(RbacError::Unauthorized(
                "refresh token tidak valid".to_owned(),
            ));
        };

        if stored.revoked_at.is_some() || stored.replaced_by.is_some() {
            // Replay / reuse detection: revoke entire token family + device session immediately
            self.store
                .revoke_refresh_family(&stored.family_id, now)
                .await?;
            self.store
                .revoke_device_session(&stored.session_id, now)
                .await?;
            self.session_gate.revoke_session(&stored.session_id);
            self.write_audit(
                "REFRESH_REUSE_DETECTED",
                None,
                None,
                None,
                Some("sys_device_session"),
                Some(&stored.session_id),
                &ctx,
                false,
                Some("refresh token yang sudah terpakai digunakan ulang; seluruh keluarga sesi dicabut"),
                json!({
                    "auth_account_id": stored.auth_account_id,
                    "family_id": stored.family_id,
                }),
            )
            .await;
            return Err(RbacError::Unauthorized(
                "penggunaan ulang refresh token terdeteksi; sesi perangkat dicabut".to_owned(),
            ));
        }

        if stored.expires_at <= now {
            return Err(RbacError::Unauthorized(
                "refresh token telah kedaluwarsa".to_owned(),
            ));
        }

        match self
            .session_gate
            .check(&stored.session_id, &stored.auth_account_id)
        {
            SessionStatus::Active => {}
            SessionStatus::Revoked => {
                return Err(RbacError::Unauthorized("sesi telah dicabut".to_owned()));
            }
            SessionStatus::KillSwitched => {
                return Err(RbacError::Forbidden(
                    "akses dihentikan sementara oleh Kill-Switch Admin Server".to_owned(),
                ));
            }
        }

        let Some(account) = self
            .store
            .get_account_by_id(&stored.auth_account_id)
            .await?
        else {
            return Err(RbacError::Unauthorized("akun tidak ditemukan".to_owned()));
        };
        if !account.is_active {
            return Err(RbacError::Forbidden("akun tidak aktif".to_owned()));
        }
        if account.tier.is_admin_server() && (ctx.has_proxy_headers || !ctx.is_loopback) {
            return Err(RbacError::Forbidden(
                "refresh sesi Tier 0 wajib melalui loopback langsung".to_owned(),
            ));
        }

        let Some(device) = self
            .store
            .get_device_session_by_id(&stored.session_id)
            .await?
        else {
            return Err(RbacError::Unauthorized(
                "sesi perangkat tidak ditemukan".to_owned(),
            ));
        };
        if device.revoked {
            return Err(RbacError::Unauthorized(
                "perangkat telah dicabut".to_owned(),
            ));
        }

        let new_raw = generate_random_token();
        let new_record = RefreshTokenRecord {
            token_id: Uuid::new_v4().to_string(),
            family_id: stored.family_id.clone(),
            session_id: stored.session_id.clone(),
            auth_account_id: account.auth_account_id.clone(),
            token_hash_hex: sha256_hex(new_raw.as_bytes()),
            expires_at: now + Duration::days(REFRESH_TOKEN_TTL_DAYS),
            revoked_at: None,
            replaced_by: None,
            created_at: now,
        };
        self.store
            .rotate_refresh_token(&stored.token_id, new_record, now)
            .await?;

        let principal = account.to_principal(device.device_id, device.session_id.clone());
        let access_token = self.mint_access_token(&principal, now)?;

        Ok(LoginResponse {
            principal,
            tokens: TokenPair {
                access_token,
                refresh_token: new_raw,
                expires_in_seconds: ACCESS_TOKEN_TTL_SECONDS,
            },
        })
    }

    pub async fn logout(
        &self,
        principal: &AuthPrincipal,
        ctx: RequestContext,
    ) -> Result<(), RbacError> {
        let now = self.clock.now();
        self.session_gate.revoke_session(&principal.session_id);
        self.store
            .revoke_device_session(&principal.session_id, now)
            .await?;
        self.write_audit(
            "LOGOUT",
            Some(principal),
            None,
            None,
            Some("sys_device_session"),
            Some(&principal.session_id),
            &ctx,
            true,
            None,
            json!({}),
        )
        .await;
        Ok(())
    }

    pub fn verify_access_token(&self, token: &str) -> Result<AuthPrincipal, RbacError> {
        self.verify_access_token_with_generation(token)
            .map(|(principal, _)| principal)
    }

    pub fn verify_access_token_with_generation(
        &self,
        token: &str,
    ) -> Result<(AuthPrincipal, u64), RbacError> {
        let mut parts = token.trim().split('.');
        let header_b64 = parts
            .next()
            .ok_or_else(|| RbacError::Unauthorized("format JWT tidak valid".to_owned()))?;
        let claims_b64 = parts
            .next()
            .ok_or_else(|| RbacError::Unauthorized("format JWT tidak valid".to_owned()))?;
        let sig_b64 = parts
            .next()
            .ok_or_else(|| RbacError::Unauthorized("format JWT tidak valid".to_owned()))?;
        if parts.next().is_some() {
            return Err(RbacError::Unauthorized("format JWT tidak valid".to_owned()));
        }

        let sig_bytes = B64_URL
            .decode(sig_b64)
            .map_err(|_| RbacError::Unauthorized("tanda tangan JWT tidak valid".to_owned()))?;
        let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| {
            RbacError::Unauthorized("panjang tanda tangan JWT tidak valid".to_owned())
        })?;
        let signature = Signature::from_bytes(&sig_arr);
        let signing_input = format!("{header_b64}.{claims_b64}");

        self.signing_key
            .verifying_key()
            .verify(signing_input.as_bytes(), &signature)
            .map_err(|_| {
                RbacError::Unauthorized("verifikasi tanda tangan Ed25519 JWT gagal".to_owned())
            })?;

        let claims_bytes = B64_URL
            .decode(claims_b64)
            .map_err(|_| RbacError::Unauthorized("payload JWT tidak valid".to_owned()))?;
        let claims: JwtClaims = serde_json::from_slice(&claims_bytes)
            .map_err(|_| RbacError::Unauthorized("klaim JWT tidak valid".to_owned()))?;

        let now_ts = self.clock.now().timestamp();
        if claims.exp <= now_ts {
            return Err(RbacError::Unauthorized(
                "access token telah kedaluwarsa".to_owned(),
            ));
        }

        match self.session_gate.check_with_generation(
            &claims.session_id,
            &claims.sub,
            claims.generation,
        ) {
            SessionStatus::Active => {}
            SessionStatus::Revoked => {
                return Err(RbacError::Unauthorized(
                    "sesi atau akun telah dicabut secara instan".to_owned(),
                ));
            }
            SessionStatus::KillSwitched => {
                return Err(RbacError::Forbidden(
                    "akses dihentikan sementara oleh Kill-Switch Admin Server".to_owned(),
                ));
            }
        }

        Ok((
            AuthPrincipal {
                auth_account_id: claims.sub,
                user_id: claims.user_id,
                username: claims.username,
                tier: claims.tier,
                device_id: claims.device_id,
                session_id: claims.session_id,
                roles: claims.roles,
                module_profile: claims.module_profile,
                allowed_companies: claims.allowed_companies,
                ai_policy: claims.ai_policy,
            },
            claims.generation,
        ))
    }

    async fn issue_tokens(
        &self,
        principal: &AuthPrincipal,
        session_id: &str,
        now: DateTime<Utc>,
    ) -> Result<TokenPair, RbacError> {
        let access_token = self.mint_access_token(principal, now)?;
        let refresh_raw = generate_random_token();
        let refresh_rec = RefreshTokenRecord {
            token_id: Uuid::new_v4().to_string(),
            family_id: Uuid::new_v4().to_string(),
            session_id: session_id.to_owned(),
            auth_account_id: principal.auth_account_id.clone(),
            token_hash_hex: sha256_hex(refresh_raw.as_bytes()),
            expires_at: now + Duration::days(REFRESH_TOKEN_TTL_DAYS),
            revoked_at: None,
            replaced_by: None,
            created_at: now,
        };
        self.store.insert_refresh_token(refresh_rec).await?;
        Ok(TokenPair {
            access_token,
            refresh_token: refresh_raw,
            expires_in_seconds: ACCESS_TOKEN_TTL_SECONDS,
        })
    }

    fn mint_access_token(
        &self,
        principal: &AuthPrincipal,
        now: DateTime<Utc>,
    ) -> Result<String, RbacError> {
        let header = JwtHeader {
            alg: "EdDSA",
            typ: "JWT",
            kid: self.key_id.clone(),
        };
        let claims = JwtClaims {
            sub: principal.auth_account_id.clone(),
            user_id: principal.user_id.clone(),
            username: principal.username.clone(),
            tier: principal.tier,
            device_id: principal.device_id.clone(),
            session_id: principal.session_id.clone(),
            roles: principal.roles.clone(),
            module_profile: principal.module_profile.clone(),
            allowed_companies: principal.allowed_companies.clone(),
            ai_policy: principal.ai_policy.clone(),
            generation: self
                .session_gate
                .current_generation(&principal.auth_account_id),
            iat: now.timestamp(),
            exp: (now + Duration::seconds(ACCESS_TOKEN_TTL_SECONDS as i64)).timestamp(),
        };
        let header_json =
            serde_json::to_vec(&header).map_err(|e| RbacError::Storage(e.to_string()))?;
        let claims_json =
            serde_json::to_vec(&claims).map_err(|e| RbacError::Storage(e.to_string()))?;
        let signing_input = format!(
            "{}.{}",
            B64_URL.encode(header_json),
            B64_URL.encode(claims_json)
        );
        let sig = self.signing_key.sign(signing_input.as_bytes());
        Ok(format!(
            "{signing_input}.{}",
            B64_URL.encode(sig.to_bytes())
        ))
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn write_audit(
        &self,
        event_type: &str,
        actor: Option<&AuthPrincipal>,
        fallback_username: Option<String>,
        fallback_tier: Option<UserTier>,
        target_doctype: Option<&str>,
        target_name: Option<&str>,
        ctx: &RequestContext,
        success: bool,
        reason: Option<&str>,
        metadata: serde_json::Value,
    ) {
        let entry = AuditLogEntry {
            audit_id: Uuid::new_v4().to_string(),
            event_time: self.clock.now(),
            event_type: event_type.to_owned(),
            actor_account_id: actor.map(|a| a.auth_account_id.clone()),
            actor_username: actor.map(|a| a.username.clone()).or(fallback_username),
            actor_tier: actor.map(|a| a.tier).or(fallback_tier),
            target_doctype: target_doctype.map(str::to_owned),
            target_name: target_name.map(str::to_owned),
            remote_addr: ctx.remote_ip.map(|ip| ip.to_string()),
            success,
            reason: reason.map(str::to_owned),
            metadata,
        };
        let _ = self.store.append_audit_log(entry).await;
    }
}

pub fn sha256_hex(input: &[u8]) -> String {
    let digest = Sha256::digest(input);
    hex::encode(digest)
}

pub fn validate_ed25519_pubkey_and_fingerprint(public_key_b64: &str) -> Result<String, RbacError> {
    let bytes = B64_STD
        .decode(public_key_b64.trim())
        .map_err(|_| RbacError::Validation("public key Ed25519 tidak valid (base64)".to_owned()))?;
    let arr: [u8; 32] = bytes
        .try_into()
        .map_err(|_| RbacError::Validation("public key Ed25519 harus 32 byte".to_owned()))?;
    VerifyingKey::from_bytes(&arr)
        .map_err(|_| RbacError::Validation("public key Ed25519 tidak valid".to_owned()))?;
    Ok(sha256_hex(&arr))
}

fn generate_random_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    B64_URL.encode(bytes)
}

pub fn constant_time_eq_str(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    bool::from(a.as_bytes().ct_eq(b.as_bytes()))
}

/// Generates an Ed25519 `(public_key_b64, signature_b64)` pair from a 32-byte seed for integration tests.
pub fn ed25519_sign_with_seed(seed: [u8; 32], message: &[u8]) -> (String, String) {
    let sk = SigningKey::from_bytes(&seed);
    let pk_b64 = B64_STD.encode(sk.verifying_key().as_bytes());
    let sig_b64 = B64_STD.encode(sk.sign(message).to_bytes());
    (pk_b64, sig_b64)
}

/// Generates the current 6-digit TOTP code for a given Base32 secret and username.
pub fn generate_totp_code(
    secret_b32: &str,
    username: &str,
    unix_ts: u64,
) -> Result<String, RbacError> {
    let bytes = Secret::Encoded(secret_b32.trim().to_owned())
        .to_bytes()
        .map_err(|e| RbacError::Validation(format!("secret TOTP tidak valid: {e}")))?;
    let totp = TOTP::new(
        TotpAlgorithm::SHA1,
        6,
        1,
        30,
        bytes,
        Some("Nomia".to_owned()),
        username.to_owned(),
    )
    .map_err(|e| RbacError::Validation(format!("gagal membuat TOTP: {e}")))?;
    Ok(totp.generate(unix_ts))
}
