use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::RwLock;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64_STD;
use chrono::{DateTime, Duration, Utc};
use countimo_metadata::DocPermSpec;
use countimo_types::{
    AiAccountPolicy, AuthPrincipal, DevicePublicKeyInfo, KillSwitchState, UserTier,
};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::RbacError;

/// Time abstraction enabling deterministic clock injection (`FixedClock`) in TDD unit tests (`S1A-1`/`S1A-2`).
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// Deterministic test clock for `S1A-1`/`S1A-2` unit tests.
#[derive(Debug)]
pub struct FixedClock {
    current: RwLock<DateTime<Utc>>,
}

impl FixedClock {
    pub fn new(now: DateTime<Utc>) -> Self {
        Self {
            current: RwLock::new(now),
        }
    }

    pub fn advance(&self, delta: Duration) {
        if let Ok(mut guard) = self.current.write() {
            *guard += delta;
        }
    }

    pub fn set(&self, now: DateTime<Utc>) {
        if let Ok(mut guard) = self.current.write() {
            *guard = now;
        }
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        *self.current.read().expect("fixed clock lock")
    }
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, RbacError>> + Send + 'a>>;

/// Seam for verifying Ed25519 desktop/server device signatures.
pub trait DeviceKeyVerifier: Send + Sync {
    fn verify_ed25519(
        &self,
        public_key_b64: &str,
        message: &[u8],
        signature_b64: &str,
    ) -> Result<(), RbacError>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Ed25519DeviceKeyVerifier;

impl DeviceKeyVerifier for Ed25519DeviceKeyVerifier {
    fn verify_ed25519(
        &self,
        public_key_b64: &str,
        message: &[u8],
        signature_b64: &str,
    ) -> Result<(), RbacError> {
        let pk_bytes = B64_STD.decode(public_key_b64.trim()).map_err(|_| {
            RbacError::Unauthorized("format public key perangkat tidak valid".into())
        })?;
        let pk_arr: [u8; 32] = pk_bytes.try_into().map_err(|_| {
            RbacError::Unauthorized("panjang public key Ed25519 harus 32 byte".into())
        })?;
        let verifying_key = VerifyingKey::from_bytes(&pk_arr)
            .map_err(|_| RbacError::Unauthorized("public key Ed25519 tidak valid".into()))?;

        let sig_bytes = B64_STD.decode(signature_b64.trim()).map_err(|_| {
            RbacError::Unauthorized("format tanda tangan perangkat tidak valid".into())
        })?;
        let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| {
            RbacError::Unauthorized("panjang tanda tangan Ed25519 harus 64 byte".into())
        })?;
        let sig = Signature::from_bytes(&sig_arr);

        verifying_key.verify(message, &sig).map_err(|_| {
            RbacError::Unauthorized("tanda tangan Device Key Ed25519 gagal diverifikasi".into())
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrationCodeRecord {
    pub code_id: String,
    pub code: String,
    pub label: String,
    pub default_tier: UserTier,
    pub roles: Vec<String>,
    pub allowed_companies: Vec<String>,
    pub max_uses: u32,
    pub used_count: u32,
    pub is_active: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthAccountRecord {
    pub auth_account_id: String,
    pub user_id: String,
    pub username: String,
    pub password_hash: String,
    pub security_pin_hash: Option<String>,
    pub tier: UserTier,
    pub totp_secret_enc: Option<String>,
    pub totp_enabled: bool,
    pub recovery_code_hashes: Vec<String>,
    pub failed_attempts: u32,
    pub locked_until: Option<DateTime<Utc>>,
    pub is_active: bool,
    pub roles: Vec<String>,
    pub module_profile: Option<String>,
    pub allowed_companies: Vec<String>,
    pub ai_policy: AiAccountPolicy,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl AuthAccountRecord {
    pub fn to_principal(&self, device_id: String, session_id: String) -> AuthPrincipal {
        AuthPrincipal {
            auth_account_id: self.auth_account_id.clone(),
            user_id: self.user_id.clone(),
            username: self.username.clone(),
            tier: self.tier,
            device_id,
            session_id,
            roles: self.roles.clone(),
            module_profile: self.module_profile.clone(),
            allowed_companies: self.allowed_companies.clone(),
            ai_policy: self.ai_policy.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceSessionRecord {
    pub session_id: String,
    pub auth_account_id: String,
    pub device_id: String,
    pub device_name: String,
    pub public_key_ed25519_b64: String,
    pub fingerprint_sha256: String,
    pub is_server_device: bool,
    pub revoked: bool,
    pub revoked_at: Option<DateTime<Utc>>,
    pub last_ip: Option<String>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<&DeviceSessionRecord> for DevicePublicKeyInfo {
    fn from(rec: &DeviceSessionRecord) -> Self {
        Self {
            device_id: rec.device_id.clone(),
            auth_account_id: rec.auth_account_id.clone(),
            device_name: rec.device_name.clone(),
            public_key_ed25519_b64: rec.public_key_ed25519_b64.clone(),
            fingerprint_sha256: rec.fingerprint_sha256.clone(),
            is_server_device: rec.is_server_device,
            revoked: rec.revoked,
            created_at: rec.created_at,
            last_seen_at: rec.last_seen_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshTokenRecord {
    pub token_id: String,
    pub family_id: String,
    pub session_id: String,
    pub auth_account_id: String,
    pub token_hash_hex: String,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub replaced_by: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BootstrapState {
    pub is_locked: bool,
    pub setup_token_hash_hex: Option<String>,
    pub bootstrapped_account_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomDocPermRecord {
    pub id: String,
    pub parent: String,
    pub perm: DocPermSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleProfileRecord {
    pub module_profile_name: String,
    pub blocked_modules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredUserPermission {
    pub id: String,
    pub user_id: String,
    pub allow_doctype: String,
    pub for_value: String,
    pub applicable_for: Option<String>,
    pub hide_descendants: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationRuleRecord {
    pub id: String,
    pub transaction: String,
    pub based_on: String,
    pub company: Option<String>,
    pub value: Decimal,
    pub system_role: Option<String>,
    pub system_user: Option<String>,
    pub approving_role: Option<String>,
    pub approving_user: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub audit_id: String,
    pub event_time: DateTime<Utc>,
    pub event_type: String,
    pub actor_account_id: Option<String>,
    pub actor_username: Option<String>,
    pub actor_tier: Option<UserTier>,
    pub target_doctype: Option<String>,
    pub target_name: Option<String>,
    pub remote_addr: Option<String>,
    pub success: bool,
    pub reason: Option<String>,
    pub metadata: Value,
}

/// Persistence seam for `AuthAccount`, `DeviceSession`, `RefreshToken`, `KillSwitch`, RBAC, and `security_audit_log`.
/// Implemented by `InMemoryAuthStore` in tests and `PgAuthStore` in production (`Sub-Milestone 1A`).
pub trait AuthStore: Send + Sync {
    fn count_tier0_accounts(&self) -> BoxFuture<'_, usize>;
    fn get_principal_by_account_id(
        &self,
        auth_account_id: &str,
    ) -> BoxFuture<'_, Option<AuthPrincipal>>;
    fn get_kill_switch(&self) -> BoxFuture<'_, KillSwitchState>;
    fn list_device_keys(&self, auth_account_id: &str) -> BoxFuture<'_, Vec<DevicePublicKeyInfo>>;

    fn get_bootstrap_state(&self) -> BoxFuture<'_, BootstrapState>;
    fn set_setup_token_hash(&self, setup_token_hash_hex: String) -> BoxFuture<'_, ()>;
    fn complete_bootstrap_tier0(
        &self,
        account: AuthAccountRecord,
        device: DeviceSessionRecord,
        locked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()>;

    fn get_account_by_username(&self, username: &str) -> BoxFuture<'_, Option<AuthAccountRecord>>;
    fn get_account_by_id(&self, auth_account_id: &str) -> BoxFuture<'_, Option<AuthAccountRecord>>;
    fn list_accounts(&self) -> BoxFuture<'_, Vec<AuthAccountRecord>>;
    fn create_account(&self, account: AuthAccountRecord) -> BoxFuture<'_, ()>;
    fn update_account(&self, account: AuthAccountRecord) -> BoxFuture<'_, ()>;
    fn update_login_failure(
        &self,
        auth_account_id: &str,
        failed_attempts: u32,
        locked_until: Option<DateTime<Utc>>,
    ) -> BoxFuture<'_, ()>;
    fn record_login_success(
        &self,
        auth_account_id: &str,
        now: DateTime<Utc>,
        consumed_recovery_hashes: Option<Vec<String>>,
    ) -> BoxFuture<'_, ()>;

    fn upsert_device_session(
        &self,
        session: DeviceSessionRecord,
    ) -> BoxFuture<'_, DeviceSessionRecord>;
    fn get_device_session(
        &self,
        auth_account_id: &str,
        device_id: &str,
    ) -> BoxFuture<'_, Option<DeviceSessionRecord>>;
    fn get_device_session_by_id(
        &self,
        session_id: &str,
    ) -> BoxFuture<'_, Option<DeviceSessionRecord>>;
    fn revoke_device_session(
        &self,
        session_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()>;
    fn revoke_all_account_sessions(
        &self,
        auth_account_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()>;

    fn insert_refresh_token(&self, token: RefreshTokenRecord) -> BoxFuture<'_, ()>;
    fn get_refresh_token_by_hash(
        &self,
        token_hash_hex: &str,
    ) -> BoxFuture<'_, Option<RefreshTokenRecord>>;
    fn rotate_refresh_token(
        &self,
        old_token_id: &str,
        new_token: RefreshTokenRecord,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()>;
    fn revoke_refresh_family(
        &self,
        family_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()>;

    fn update_ai_policy(
        &self,
        auth_account_id: &str,
        policy: AiAccountPolicy,
        updated_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()>;
    fn set_kill_switch(&self, state: KillSwitchState) -> BoxFuture<'_, ()>;

    fn append_audit_log(&self, entry: AuditLogEntry) -> BoxFuture<'_, ()>;
    fn list_audit_logs(&self, limit: usize) -> BoxFuture<'_, Vec<AuditLogEntry>>;

    fn list_custom_docperms(
        &self,
        doctype: Option<&str>,
    ) -> BoxFuture<'_, Vec<CustomDocPermRecord>>;
    fn upsert_custom_docperm(&self, rec: CustomDocPermRecord) -> BoxFuture<'_, ()>;
    fn get_module_profile(&self, name: &str) -> BoxFuture<'_, Option<ModuleProfileRecord>>;
    fn upsert_module_profile(&self, profile: ModuleProfileRecord) -> BoxFuture<'_, ()>;
    fn list_user_permissions(&self, user_id: &str) -> BoxFuture<'_, Vec<StoredUserPermission>>;
    fn upsert_user_permission(&self, perm: StoredUserPermission) -> BoxFuture<'_, ()>;
    fn list_authorization_rules(
        &self,
        doctype: Option<&str>,
    ) -> BoxFuture<'_, Vec<AuthorizationRuleRecord>>;
    fn upsert_authorization_rule(&self, rule: AuthorizationRuleRecord) -> BoxFuture<'_, ()>;

    fn create_registration_code(&self, rec: RegistrationCodeRecord) -> BoxFuture<'_, ()>;
    fn list_registration_codes(&self) -> BoxFuture<'_, Vec<RegistrationCodeRecord>>;
    fn get_registration_code_by_code(
        &self,
        code: &str,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>>;
    /// Atomically increments `used_count` if code is active, not expired, and `used_count < max_uses`.
    fn consume_registration_code(
        &self,
        code: &str,
        now: DateTime<Utc>,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>>;
    /// Atomically validates+consumes the registration code, inserts the new account (+ AI policy),
    /// and registers its Ed25519 device session so failures never leak quota.
    fn complete_registration_with_code(
        &self,
        code: &str,
        now: DateTime<Utc>,
        account: AuthAccountRecord,
        device: DeviceSessionRecord,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>>;
    fn revoke_registration_code(&self, code_id: &str) -> BoxFuture<'_, bool>;

    /// Lists all revoked `session_id`s for hydrating `SessionGate` on server startup.
    fn list_revoked_session_ids(&self) -> BoxFuture<'_, Vec<String>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    /// Lists `(auth_account_id, is_active)` for all inactive accounts.
    fn list_inactive_account_ids(&self) -> BoxFuture<'_, Vec<String>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    /// Lists `(auth_account_id, token_generation)` for active generation hydration.
    fn list_account_token_generations(&self) -> BoxFuture<'_, Vec<(String, u64)>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    /// Atomically increments persistent `token_generation` in storage and returns the new value.
    fn bump_account_token_generation(&self, _auth_account_id: &str) -> BoxFuture<'_, u64> {
        Box::pin(async { Ok(0) })
    }
}

#[derive(Default)]
struct MemoryState {
    bootstrap: BootstrapState,
    accounts: BTreeMap<String, AuthAccountRecord>,
    sessions: BTreeMap<String, DeviceSessionRecord>,
    refresh_tokens: BTreeMap<String, RefreshTokenRecord>,
    kill_switch: KillSwitchState,
    audit_logs: Vec<AuditLogEntry>,
    custom_docperms: BTreeMap<String, CustomDocPermRecord>,
    module_profiles: BTreeMap<String, ModuleProfileRecord>,
    user_permissions: BTreeMap<String, StoredUserPermission>,
    authorization_rules: BTreeMap<String, AuthorizationRuleRecord>,
    account_generations: BTreeMap<String, u64>,
    registration_codes: BTreeMap<String, RegistrationCodeRecord>,
}

/// Pure in-memory `AuthStore` adapter for unit and HTTP tests (`S1A-1`, `S1A-2`).
#[derive(Default)]
pub struct InMemoryAuthStore {
    inner: RwLock<MemoryState>,
}

impl InMemoryAuthStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl AuthStore for InMemoryAuthStore {
    fn count_tier0_accounts(&self) -> BoxFuture<'_, usize> {
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.accounts
                .values()
                .filter(|a| a.tier.is_admin_server())
                .count())
        })
    }

    fn get_principal_by_account_id(
        &self,
        auth_account_id: &str,
    ) -> BoxFuture<'_, Option<AuthPrincipal>> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.accounts
                .get(&id)
                .map(|a| a.to_principal(String::new(), String::new())))
        })
    }

    fn get_kill_switch(&self) -> BoxFuture<'_, KillSwitchState> {
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.kill_switch.clone())
        })
    }

    fn list_device_keys(&self, auth_account_id: &str) -> BoxFuture<'_, Vec<DevicePublicKeyInfo>> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.sessions
                .values()
                .filter(|s| s.auth_account_id == id)
                .map(DevicePublicKeyInfo::from)
                .collect())
        })
    }

    fn get_bootstrap_state(&self) -> BoxFuture<'_, BootstrapState> {
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.bootstrap.clone())
        })
    }

    fn set_setup_token_hash(&self, setup_token_hash_hex: String) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            g.bootstrap.setup_token_hash_hex = Some(setup_token_hash_hex);
            Ok(())
        })
    }

    fn complete_bootstrap_tier0(
        &self,
        account: AuthAccountRecord,
        device: DeviceSessionRecord,
        _locked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            if g.bootstrap.is_locked || g.accounts.values().any(|a| a.tier.is_admin_server()) {
                return Err(RbacError::Conflict(
                    "bootstrap Admin Server (Tier 0) sudah terkunci permanen".into(),
                ));
            }
            if g.accounts.values().any(|a| a.username == account.username) {
                return Err(RbacError::Conflict("username sudah terdaftar".into()));
            }
            g.bootstrap.is_locked = true;
            g.bootstrap.setup_token_hash_hex = None;
            g.bootstrap.bootstrapped_account_id = Some(account.auth_account_id.clone());
            g.accounts.insert(account.auth_account_id.clone(), account);
            g.sessions.insert(device.session_id.clone(), device);
            Ok(())
        })
    }

    fn get_account_by_username(&self, username: &str) -> BoxFuture<'_, Option<AuthAccountRecord>> {
        let uname = username.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.accounts.values().find(|a| a.username == uname).cloned())
        })
    }

    fn get_account_by_id(&self, auth_account_id: &str) -> BoxFuture<'_, Option<AuthAccountRecord>> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.accounts.get(&id).cloned())
        })
    }

    fn list_accounts(&self) -> BoxFuture<'_, Vec<AuthAccountRecord>> {
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.accounts.values().cloned().collect())
        })
    }

    fn create_account(&self, account: AuthAccountRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            if g.accounts
                .values()
                .any(|a| a.username == account.username || a.user_id == account.user_id)
            {
                return Err(RbacError::Conflict(
                    "username atau user_id sudah terdaftar".into(),
                ));
            }
            g.accounts.insert(account.auth_account_id.clone(), account);
            Ok(())
        })
    }

    fn update_account(&self, account: AuthAccountRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            if !g.accounts.contains_key(&account.auth_account_id) {
                return Err(RbacError::Validation("akun tidak ditemukan".into()));
            }
            g.accounts.insert(account.auth_account_id.clone(), account);
            Ok(())
        })
    }

    fn update_login_failure(
        &self,
        auth_account_id: &str,
        failed_attempts: u32,
        locked_until: Option<DateTime<Utc>>,
    ) -> BoxFuture<'_, ()> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            if let Some(acc) = g.accounts.get_mut(&id) {
                acc.failed_attempts = failed_attempts;
                acc.locked_until = locked_until;
            }
            Ok(())
        })
    }

    fn record_login_success(
        &self,
        auth_account_id: &str,
        now: DateTime<Utc>,
        consumed_recovery_hashes: Option<Vec<String>>,
    ) -> BoxFuture<'_, ()> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            if let Some(acc) = g.accounts.get_mut(&id) {
                acc.failed_attempts = 0;
                acc.locked_until = None;
                acc.last_login_at = Some(now);
                acc.updated_at = now;
                if let Some(hashes) = consumed_recovery_hashes {
                    acc.recovery_code_hashes = hashes;
                }
            }
            Ok(())
        })
    }

    fn upsert_device_session(
        &self,
        session: DeviceSessionRecord,
    ) -> BoxFuture<'_, DeviceSessionRecord> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            if let Some(existing_id) = g
                .sessions
                .values()
                .find(|s| {
                    s.auth_account_id == session.auth_account_id && s.device_id == session.device_id
                })
                .map(|s| s.session_id.clone())
            {
                let mut updated = session;
                updated.session_id = existing_id.clone();
                g.sessions.insert(existing_id, updated.clone());
                return Ok(updated);
            }
            g.sessions
                .insert(session.session_id.clone(), session.clone());
            Ok(session)
        })
    }

    fn get_device_session(
        &self,
        auth_account_id: &str,
        device_id: &str,
    ) -> BoxFuture<'_, Option<DeviceSessionRecord>> {
        let acc_id = auth_account_id.to_owned();
        let dev_id = device_id.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.sessions
                .values()
                .find(|s| s.auth_account_id == acc_id && s.device_id == dev_id)
                .cloned())
        })
    }

    fn get_device_session_by_id(
        &self,
        session_id: &str,
    ) -> BoxFuture<'_, Option<DeviceSessionRecord>> {
        let sid = session_id.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.sessions.get(&sid).cloned())
        })
    }

    fn revoke_device_session(
        &self,
        session_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let sid = session_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            if let Some(sess) = g.sessions.get_mut(&sid) {
                sess.revoked = true;
                sess.revoked_at = Some(revoked_at);
            }
            for tok in g.refresh_tokens.values_mut() {
                if tok.session_id == sid && tok.revoked_at.is_none() {
                    tok.revoked_at = Some(revoked_at);
                }
            }
            Ok(())
        })
    }

    fn revoke_all_account_sessions(
        &self,
        auth_account_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let acc_id = auth_account_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            for sess in g.sessions.values_mut() {
                if sess.auth_account_id == acc_id {
                    sess.revoked = true;
                    sess.revoked_at = Some(revoked_at);
                }
            }
            for tok in g.refresh_tokens.values_mut() {
                if tok.auth_account_id == acc_id && tok.revoked_at.is_none() {
                    tok.revoked_at = Some(revoked_at);
                }
            }
            Ok(())
        })
    }

    fn insert_refresh_token(&self, token: RefreshTokenRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            g.refresh_tokens.insert(token.token_id.clone(), token);
            Ok(())
        })
    }

    fn get_refresh_token_by_hash(
        &self,
        token_hash_hex: &str,
    ) -> BoxFuture<'_, Option<RefreshTokenRecord>> {
        let hash = token_hash_hex.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.refresh_tokens
                .values()
                .find(|t| t.token_hash_hex == hash)
                .cloned())
        })
    }

    fn rotate_refresh_token(
        &self,
        old_token_id: &str,
        new_token: RefreshTokenRecord,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let old_id = old_token_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            if let Some(old) = g.refresh_tokens.get_mut(&old_id) {
                old.revoked_at = Some(revoked_at);
                old.replaced_by = Some(new_token.token_id.clone());
            }
            g.refresh_tokens
                .insert(new_token.token_id.clone(), new_token);
            Ok(())
        })
    }

    fn revoke_refresh_family(
        &self,
        family_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let fid = family_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            for tok in g.refresh_tokens.values_mut() {
                if tok.family_id == fid && tok.revoked_at.is_none() {
                    tok.revoked_at = Some(revoked_at);
                }
            }
            Ok(())
        })
    }

    fn update_ai_policy(
        &self,
        auth_account_id: &str,
        policy: AiAccountPolicy,
        updated_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            let acc = g
                .accounts
                .get_mut(&id)
                .ok_or_else(|| RbacError::Validation("akun tidak ditemukan".into()))?;
            acc.ai_policy = policy;
            acc.updated_at = updated_at;
            Ok(())
        })
    }

    fn set_kill_switch(&self, state: KillSwitchState) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            g.kill_switch = state;
            Ok(())
        })
    }

    fn append_audit_log(&self, entry: AuditLogEntry) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            g.audit_logs.push(entry);
            Ok(())
        })
    }

    fn list_audit_logs(&self, limit: usize) -> BoxFuture<'_, Vec<AuditLogEntry>> {
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.audit_logs.iter().rev().take(limit).cloned().collect())
        })
    }

    fn list_custom_docperms(
        &self,
        doctype: Option<&str>,
    ) -> BoxFuture<'_, Vec<CustomDocPermRecord>> {
        let dt = doctype.map(str::to_owned);
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.custom_docperms
                .values()
                .filter(|c| dt.as_deref().is_none_or(|d| c.parent == d))
                .cloned()
                .collect())
        })
    }

    fn upsert_custom_docperm(&self, rec: CustomDocPermRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            g.custom_docperms.insert(rec.id.clone(), rec);
            Ok(())
        })
    }

    fn get_module_profile(&self, name: &str) -> BoxFuture<'_, Option<ModuleProfileRecord>> {
        let n = name.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.module_profiles.get(&n).cloned())
        })
    }

    fn upsert_module_profile(&self, profile: ModuleProfileRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            g.module_profiles
                .insert(profile.module_profile_name.clone(), profile);
            Ok(())
        })
    }

    fn list_user_permissions(&self, user_id: &str) -> BoxFuture<'_, Vec<StoredUserPermission>> {
        let uid = user_id.to_owned();
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.user_permissions
                .values()
                .filter(|p| p.user_id == uid)
                .cloned()
                .collect())
        })
    }

    fn upsert_user_permission(&self, perm: StoredUserPermission) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            g.user_permissions.insert(perm.id.clone(), perm);
            Ok(())
        })
    }

    fn list_authorization_rules(
        &self,
        doctype: Option<&str>,
    ) -> BoxFuture<'_, Vec<AuthorizationRuleRecord>> {
        let dt = doctype.map(str::to_owned);
        Box::pin(async move {
            let g = self.inner.read().expect("mem store lock");
            Ok(g.authorization_rules
                .values()
                .filter(|r| dt.as_deref().is_none_or(|d| r.transaction == d))
                .cloned()
                .collect())
        })
    }

    fn upsert_authorization_rule(&self, rule: AuthorizationRuleRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("mem store lock");
            g.authorization_rules.insert(rule.id.clone(), rule);
            Ok(())
        })
    }

    fn create_registration_code(&self, rec: RegistrationCodeRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut g = self.inner.write().expect("auth store lock");
            g.registration_codes.insert(rec.code_id.clone(), rec);
            Ok(())
        })
    }

    fn list_registration_codes(&self) -> BoxFuture<'_, Vec<RegistrationCodeRecord>> {
        Box::pin(async move {
            let g = self.inner.read().expect("auth store lock");
            let mut out: Vec<_> = g.registration_codes.values().cloned().collect();
            out.sort_by_key(|a| std::cmp::Reverse(a.created_at));
            Ok(out)
        })
    }

    fn get_registration_code_by_code(
        &self,
        code: &str,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>> {
        let target = code.trim().to_ascii_uppercase();
        Box::pin(async move {
            let g = self.inner.read().expect("auth store lock");
            Ok(g.registration_codes
                .values()
                .find(|r| r.code.eq_ignore_ascii_case(&target))
                .cloned())
        })
    }

    fn consume_registration_code(
        &self,
        code: &str,
        now: DateTime<Utc>,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>> {
        let target = code.trim().to_ascii_uppercase();
        Box::pin(async move {
            let mut g = self.inner.write().expect("auth store lock");
            let matched = g
                .registration_codes
                .values_mut()
                .find(|r| r.code.eq_ignore_ascii_case(&target));
            let Some(rec) = matched else {
                return Ok(None);
            };
            if !rec.is_active || rec.used_count >= rec.max_uses {
                return Ok(None);
            }
            if let Some(exp) = rec.expires_at
                && exp <= now
            {
                return Ok(None);
            }
            rec.used_count = rec.used_count.saturating_add(1);
            Ok(Some(rec.clone()))
        })
    }

    fn complete_registration_with_code(
        &self,
        code: &str,
        now: DateTime<Utc>,
        account: AuthAccountRecord,
        device: DeviceSessionRecord,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>> {
        let target = code.trim().to_ascii_uppercase();
        Box::pin(async move {
            let mut g = self.inner.write().expect("auth store lock");
            if g.accounts.values().any(|a| a.username == account.username) {
                return Err(RbacError::Conflict(format!(
                    "nama pengguna '{}' sudah terdaftar",
                    account.username
                )));
            }
            let Some(rec) = g
                .registration_codes
                .values_mut()
                .find(|r| r.code.eq_ignore_ascii_case(&target))
            else {
                return Ok(None);
            };
            if !rec.is_active || rec.used_count >= rec.max_uses {
                return Ok(None);
            }
            if let Some(exp) = rec.expires_at
                && exp <= now
            {
                return Ok(None);
            }
            rec.used_count = rec.used_count.saturating_add(1);
            let updated_rec = rec.clone();
            g.accounts.insert(account.auth_account_id.clone(), account);
            g.sessions.insert(device.session_id.clone(), device);
            Ok(Some(updated_rec))
        })
    }

    fn revoke_registration_code(&self, code_id: &str) -> BoxFuture<'_, bool> {
        let id = code_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("auth store lock");
            if let Some(rec) = g.registration_codes.get_mut(&id) {
                rec.is_active = false;
                Ok(true)
            } else {
                Ok(false)
            }
        })
    }

    fn list_revoked_session_ids(&self) -> BoxFuture<'_, Vec<String>> {
        Box::pin(async move {
            let g = self.inner.read().expect("auth store lock");
            Ok(g.sessions
                .values()
                .filter(|s| s.revoked)
                .map(|s| s.session_id.clone())
                .collect())
        })
    }

    fn list_inactive_account_ids(&self) -> BoxFuture<'_, Vec<String>> {
        Box::pin(async move {
            let g = self.inner.read().expect("auth store lock");
            Ok(g.accounts
                .values()
                .filter(|a| !a.is_active)
                .map(|a| a.auth_account_id.clone())
                .collect())
        })
    }

    fn list_account_token_generations(&self) -> BoxFuture<'_, Vec<(String, u64)>> {
        Box::pin(async move {
            let g = self.inner.read().expect("auth store lock");
            Ok(g.account_generations
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect())
        })
    }

    fn bump_account_token_generation(&self, auth_account_id: &str) -> BoxFuture<'_, u64> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let mut g = self.inner.write().expect("auth store lock");
            let entry = g.account_generations.entry(id).or_insert(0);
            *entry += 1;
            Ok(*entry)
        })
    }
}

pub const SQL_LIST_CUSTOM_DOCPERMS_BY_PARENT: &str = "SELECT \"id\", \"parent\", \"role\", \"permlevel\", \"if_owner\", \"read\", \"write\", \"create\", \"delete\", \"submit\", \"cancel\", \"amend\", \"report\", \"export\", \"import\", \"print\", \"email\", \"select\", \"share\" FROM \"sys_rbac_custom_docperm\" WHERE \"parent\" = $1";
pub const SQL_LIST_CUSTOM_DOCPERMS_ALL: &str = "SELECT \"id\", \"parent\", \"role\", \"permlevel\", \"if_owner\", \"read\", \"write\", \"create\", \"delete\", \"submit\", \"cancel\", \"amend\", \"report\", \"export\", \"import\", \"print\", \"email\", \"select\", \"share\" FROM \"sys_rbac_custom_docperm\"";
pub const SQL_UPSERT_CUSTOM_DOCPERM: &str =
    "INSERT INTO \"sys_rbac_custom_docperm\" (\"id\", \"parent\", \"role\", \"permlevel\", \"if_owner\", \"read\", \"write\", \"create\", \"delete\", \"submit\", \"cancel\", \"amend\", \"report\", \"export\", \"import\", \"print\", \"email\", \"select\", \"share\")
     VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19)
     ON CONFLICT (\"id\") DO UPDATE SET
       \"parent\" = EXCLUDED.\"parent\", \"role\" = EXCLUDED.\"role\", \"permlevel\" = EXCLUDED.\"permlevel\", \"if_owner\" = EXCLUDED.\"if_owner\",
       \"read\" = EXCLUDED.\"read\", \"write\" = EXCLUDED.\"write\", \"create\" = EXCLUDED.\"create\", \"delete\" = EXCLUDED.\"delete\",
       \"submit\" = EXCLUDED.\"submit\", \"cancel\" = EXCLUDED.\"cancel\", \"amend\" = EXCLUDED.\"amend\", \"report\" = EXCLUDED.\"report\",
       \"export\" = EXCLUDED.\"export\", \"import\" = EXCLUDED.\"import\", \"print\" = EXCLUDED.\"print\", \"email\" = EXCLUDED.\"email\",
       \"select\" = EXCLUDED.\"select\", \"share\" = EXCLUDED.\"share\"";
pub const SQL_GET_MODULE_PROFILE: &str = "SELECT \"module_profile_name\", \"blocked_modules\" FROM \"sys_rbac_module_profile\" WHERE \"module_profile_name\" = $1";
pub const SQL_UPSERT_MODULE_PROFILE: &str = "INSERT INTO \"sys_rbac_module_profile\" (\"module_profile_name\", \"blocked_modules\", \"updated_at\") VALUES ($1, $2, NOW()) ON CONFLICT (\"module_profile_name\") DO UPDATE SET \"blocked_modules\" = EXCLUDED.\"blocked_modules\", \"updated_at\" = NOW()";
pub const SQL_LIST_USER_PERMISSIONS: &str = "SELECT \"id\"::text AS \"id\", \"user_id\", \"allow_doctype\", \"for_value\", \"applicable_for\", \"hide_descendants\", \"is_default\" FROM \"sys_rbac_user_permission\" WHERE \"user_id\" = $1";
pub const SQL_UPSERT_USER_PERMISSION: &str =
    "INSERT INTO \"sys_rbac_user_permission\" (\"id\", \"user_id\", \"allow_doctype\", \"for_value\", \"applicable_for\", \"hide_descendants\", \"is_default\")
     VALUES ($1::uuid, $2, $3, $4, $5, $6, $7)
     ON CONFLICT (\"id\") DO UPDATE SET
       \"user_id\" = EXCLUDED.\"user_id\", \"allow_doctype\" = EXCLUDED.\"allow_doctype\", \"for_value\" = EXCLUDED.\"for_value\",
       \"applicable_for\" = EXCLUDED.\"applicable_for\", \"hide_descendants\" = EXCLUDED.\"hide_descendants\", \"is_default\" = EXCLUDED.\"is_default\"";
pub const SQL_LIST_AUTHORIZATION_RULES_BY_DOCTYPE: &str = "SELECT \"id\"::text AS \"id\", \"transaction\", \"based_on\", \"company\", \"value\", \"system_role\", \"system_user\", \"approving_role\", \"approving_user\" FROM \"sys_rbac_authorization_rule\" WHERE \"transaction\" = $1";
pub const SQL_LIST_AUTHORIZATION_RULES_ALL: &str = "SELECT \"id\"::text AS \"id\", \"transaction\", \"based_on\", \"company\", \"value\", \"system_role\", \"system_user\", \"approving_role\", \"approving_user\" FROM \"sys_rbac_authorization_rule\"";
pub const SQL_UPSERT_AUTHORIZATION_RULE: &str =
    "INSERT INTO \"sys_rbac_authorization_rule\" (\"id\", \"transaction\", \"based_on\", \"company\", \"value\", \"system_role\", \"system_user\", \"approving_role\", \"approving_user\")
     VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8, $9)
     ON CONFLICT (\"id\") DO UPDATE SET
       \"transaction\" = EXCLUDED.\"transaction\", \"based_on\" = EXCLUDED.\"based_on\", \"company\" = EXCLUDED.\"company\",
       \"value\" = EXCLUDED.\"value\", \"system_role\" = EXCLUDED.\"system_role\", \"system_user\" = EXCLUDED.\"system_user\",
       \"approving_role\" = EXCLUDED.\"approving_role\", \"approving_user\" = EXCLUDED.\"approving_user\"";

/// PostgreSQL 16 `AuthStore` adapter backed by `PgPool` (`Sub-Milestone 1A`).
#[derive(Debug, Clone)]
pub struct PgAuthStore {
    pool: PgPool,
}

impl PgAuthStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

fn validate_uuid_str<'a>(val: &'a str, label: &str) -> Result<&'a str, RbacError> {
    Uuid::parse_str(val).map_err(|_| RbacError::Validation(format!("UUID {label} tidak valid")))?;
    Ok(val)
}

fn map_account_row(row: &sqlx::postgres::PgRow) -> Result<AuthAccountRecord, RbacError> {
    let tier_i16: i16 = row
        .try_get("tier")
        .map_err(|e| RbacError::Storage(e.to_string()))?;
    let tier = UserTier::try_from(tier_i16 as u8).map_err(|e| RbacError::Storage(e.to_string()))?;
    let recovery_val: Value = row
        .try_get("recovery_code_hashes")
        .map_err(|e| RbacError::Storage(e.to_string()))?;
    let roles_val: Value = row
        .try_get("roles")
        .map_err(|e| RbacError::Storage(e.to_string()))?;
    let companies_val: Value = row
        .try_get("allowed_companies")
        .map_err(|e| RbacError::Storage(e.to_string()))?;

    let ai_enabled: bool = row.try_get("ai_enabled").unwrap_or(false);
    let ai_mode_str: String = row
        .try_get("ai_mode")
        .unwrap_or_else(|_| "disabled".to_owned());
    let ai_mode = serde_json::from_value(Value::String(ai_mode_str)).unwrap_or_default();
    let allowed_llm_providers: Vec<String> = row
        .try_get::<Value, _>("allowed_llm_providers")
        .ok()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    let max_tx: Decimal = row
        .try_get("max_transaction_amount_ai")
        .unwrap_or(Decimal::ZERO);
    let blocked_tools: Vec<String> = row
        .try_get::<Value, _>("blocked_tools")
        .ok()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    let require_pin: Option<Decimal> = row.try_get("require_pin_above_amount").ok().flatten();

    Ok(AuthAccountRecord {
        auth_account_id: row
            .try_get("auth_account_id")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        user_id: row
            .try_get("user_id")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        username: row
            .try_get("username")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        password_hash: row
            .try_get("password_hash")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        security_pin_hash: row.try_get("security_pin_hash").ok().flatten(),
        tier,
        totp_secret_enc: row
            .try_get("totp_secret_enc")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        totp_enabled: row
            .try_get("totp_enabled")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        recovery_code_hashes: serde_json::from_value(recovery_val).unwrap_or_default(),
        failed_attempts: row
            .try_get::<i32, _>("failed_attempts")
            .map_err(|e| RbacError::Storage(e.to_string()))? as u32,
        locked_until: row
            .try_get("locked_until")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        is_active: row
            .try_get("is_active")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        roles: serde_json::from_value(roles_val).unwrap_or_default(),
        module_profile: row
            .try_get("module_profile")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        allowed_companies: serde_json::from_value(companies_val).unwrap_or_default(),
        ai_policy: AiAccountPolicy {
            ai_enabled,
            ai_mode,
            allowed_llm_providers,
            max_transaction_amount_ai: max_tx,
            blocked_tools,
            require_pin_above_amount: require_pin,
        },
        last_login_at: row
            .try_get("last_login_at")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        created_at: row
            .try_get("created_at")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
    })
}

fn map_session_row(row: &sqlx::postgres::PgRow) -> Result<DeviceSessionRecord, RbacError> {
    Ok(DeviceSessionRecord {
        session_id: row
            .try_get("session_id")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        auth_account_id: row
            .try_get("auth_account_id")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        device_id: row
            .try_get("device_id")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        device_name: row
            .try_get("device_name")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        public_key_ed25519_b64: row
            .try_get("public_key_ed25519_b64")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        fingerprint_sha256: row
            .try_get("fingerprint_sha256")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        is_server_device: row
            .try_get("is_server_device")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        revoked: row
            .try_get("revoked")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        revoked_at: row
            .try_get("revoked_at")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        last_ip: row
            .try_get("last_ip")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        last_seen_at: row
            .try_get("last_seen_at")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        created_at: row
            .try_get("created_at")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
    })
}

const ACCOUNT_SELECT: &str = r#"
SELECT
    a."auth_account_id"::text AS "auth_account_id", a."user_id", a."username", a."password_hash", a."security_pin_hash", a."tier",
    a."totp_secret_enc", a."totp_enabled", a."recovery_code_hashes", a."failed_attempts",
    a."locked_until", a."is_active", a."roles", a."module_profile", a."allowed_companies",
    a."last_login_at", a."created_at", a."updated_at",
    p."ai_enabled", p."ai_mode", p."allowed_llm_providers", p."max_transaction_amount_ai",
    p."blocked_tools", p."require_pin_above_amount"
FROM "sys_auth_account" a
LEFT JOIN "sys_ai_account_policy" p ON p."auth_account_id" = a."auth_account_id"
"#;

impl AuthStore for PgAuthStore {
    fn count_tier0_accounts(&self) -> BoxFuture<'_, usize> {
        Box::pin(async move {
            let count: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM \"sys_auth_account\" WHERE \"tier\" = 0")
                    .fetch_one(&self.pool)
                    .await
                    .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(count.max(0) as usize)
        })
    }

    fn get_principal_by_account_id(
        &self,
        auth_account_id: &str,
    ) -> BoxFuture<'_, Option<AuthPrincipal>> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let id = validate_uuid_str(&id, "auth_account_id")?;
            let sql = format!("{ACCOUNT_SELECT} WHERE a.\"auth_account_id\" = $1::uuid");
            let row = sqlx::query(&sql)
                .bind(id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            match row {
                Some(r) => Ok(Some(
                    map_account_row(&r)?.to_principal(String::new(), String::new()),
                )),
                None => Ok(None),
            }
        })
    }

    fn get_kill_switch(&self) -> BoxFuture<'_, KillSwitchState> {
        Box::pin(async move {
            let row = sqlx::query(
                "SELECT \"global_disabled\", \"disabled_accounts\", \"reason\", \"updated_at\", \"updated_by\" FROM \"sys_kill_switch\" WHERE \"id\" = 1",
            )
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            match row {
                Some(r) => {
                    let disabled_val: Value = r
                        .try_get("disabled_accounts")
                        .unwrap_or_else(|_| Value::Array(vec![]));
                    Ok(KillSwitchState {
                        global_disabled: r.try_get("global_disabled").unwrap_or(false),
                        disabled_accounts: serde_json::from_value(disabled_val).unwrap_or_default(),
                        reason: r.try_get("reason").ok().flatten(),
                        updated_at: r.try_get("updated_at").ok().flatten(),
                        updated_by: r.try_get("updated_by").ok().flatten(),
                    })
                }
                None => Ok(KillSwitchState::default()),
            }
        })
    }

    fn list_device_keys(&self, auth_account_id: &str) -> BoxFuture<'_, Vec<DevicePublicKeyInfo>> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let id = validate_uuid_str(&id, "auth_account_id")?;
            let rows = sqlx::query(
                "SELECT \"session_id\"::text AS \"session_id\", \"auth_account_id\"::text AS \"auth_account_id\", \"device_id\", \"device_name\", \"public_key_ed25519_b64\", \"fingerprint_sha256\", \"is_server_device\", \"revoked\", \"revoked_at\", \"last_ip\", \"last_seen_at\", \"created_at\" FROM \"sys_device_session\" WHERE \"auth_account_id\" = $1::uuid ORDER BY \"created_at\" DESC",
            )
            .bind(id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                let rec = map_session_row(&r)?;
                out.push(DevicePublicKeyInfo::from(&rec));
            }
            Ok(out)
        })
    }

    fn get_bootstrap_state(&self) -> BoxFuture<'_, BootstrapState> {
        Box::pin(async move {
            let row = sqlx::query(
                "SELECT \"is_locked\", \"setup_token_hash_hex\", \"bootstrapped_account_id\"::text AS \"bootstrapped_account_id\" FROM \"sys_bootstrap_lock\" WHERE \"id\" = 1",
            )
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            match row {
                Some(r) => Ok(BootstrapState {
                    is_locked: r.try_get("is_locked").unwrap_or(false),
                    setup_token_hash_hex: r.try_get("setup_token_hash_hex").ok().flatten(),
                    bootstrapped_account_id: r.try_get("bootstrapped_account_id").ok().flatten(),
                }),
                None => Ok(BootstrapState::default()),
            }
        })
    }

    fn set_setup_token_hash(&self, setup_token_hash_hex: String) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO \"sys_bootstrap_lock\" (\"id\", \"is_locked\", \"setup_token_hash_hex\") VALUES (1, FALSE, $1) ON CONFLICT (\"id\") DO UPDATE SET \"setup_token_hash_hex\" = EXCLUDED.\"setup_token_hash_hex\" WHERE \"sys_bootstrap_lock\".\"is_locked\" = FALSE",
            )
            .bind(setup_token_hash_hex)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn complete_bootstrap_tier0(
        &self,
        account: AuthAccountRecord,
        device: DeviceSessionRecord,
        locked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let mut tx = self
                .pool
                .begin()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;

            let locked: Option<bool> = sqlx::query_scalar(
                "SELECT \"is_locked\" FROM \"sys_bootstrap_lock\" WHERE \"id\" = 1 FOR UPDATE",
            )
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            if locked.unwrap_or(false) {
                return Err(RbacError::Conflict(
                    "bootstrap Admin Server (Tier 0) sudah terkunci permanen".into(),
                ));
            }
            let tier0_count: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM \"sys_auth_account\" WHERE \"tier\" = 0")
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|e| RbacError::Storage(e.to_string()))?;
            if tier0_count > 0 {
                return Err(RbacError::Conflict(
                    "akun Admin Server (Tier 0) sudah ada".into(),
                ));
            }

            let acc_id = validate_uuid_str(&account.auth_account_id, "auth_account_id")?;
            let sess_id = validate_uuid_str(&device.session_id, "session_id")?;

            sqlx::query(
                "INSERT INTO \"sys_auth_account\" (\"auth_account_id\", \"user_id\", \"username\", \"password_hash\", \"security_pin_hash\", \"tier\", \"totp_secret_enc\", \"totp_enabled\", \"recovery_code_hashes\", \"failed_attempts\", \"locked_until\", \"is_active\", \"roles\", \"module_profile\", \"allowed_companies\", \"last_login_at\", \"created_at\", \"updated_at\") VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)",
            )
            .bind(acc_id)
            .bind(&account.user_id)
            .bind(&account.username)
            .bind(&account.password_hash)
            .bind(&account.security_pin_hash)
            .bind(account.tier.as_u8() as i16)
            .bind(&account.totp_secret_enc)
            .bind(account.totp_enabled)
            .bind(serde_json::to_value(&account.recovery_code_hashes).unwrap_or_default())
            .bind(account.failed_attempts as i32)
            .bind(account.locked_until)
            .bind(account.is_active)
            .bind(serde_json::to_value(&account.roles).unwrap_or_default())
            .bind(&account.module_profile)
            .bind(serde_json::to_value(&account.allowed_companies).unwrap_or_default())
            .bind(account.last_login_at)
            .bind(account.created_at)
            .bind(account.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            let ai_mode_json = serde_json::to_value(account.ai_policy.ai_mode)
                .unwrap_or_else(|_| Value::String("full_with_confirmation".into()));
            let ai_mode_str = ai_mode_json.as_str().unwrap_or("full_with_confirmation");
            sqlx::query(
                "INSERT INTO \"sys_ai_account_policy\" (\"auth_account_id\", \"ai_enabled\", \"ai_mode\", \"allowed_llm_providers\", \"max_transaction_amount_ai\", \"blocked_tools\", \"require_pin_above_amount\", \"updated_at\") VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8)",
            )
            .bind(acc_id)
            .bind(account.ai_policy.ai_enabled)
            .bind(ai_mode_str)
            .bind(serde_json::to_value(&account.ai_policy.allowed_llm_providers).unwrap_or_default())
            .bind(account.ai_policy.max_transaction_amount_ai)
            .bind(serde_json::to_value(&account.ai_policy.blocked_tools).unwrap_or_default())
            .bind(account.ai_policy.require_pin_above_amount)
            .bind(account.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            sqlx::query(
                "INSERT INTO \"sys_device_session\" (\"session_id\", \"auth_account_id\", \"device_id\", \"device_name\", \"public_key_ed25519_b64\", \"fingerprint_sha256\", \"is_server_device\", \"revoked\", \"revoked_at\", \"last_ip\", \"last_seen_at\", \"created_at\") VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
            )
            .bind(sess_id)
            .bind(acc_id)
            .bind(&device.device_id)
            .bind(&device.device_name)
            .bind(&device.public_key_ed25519_b64)
            .bind(&device.fingerprint_sha256)
            .bind(device.is_server_device)
            .bind(device.revoked)
            .bind(device.revoked_at)
            .bind(&device.last_ip)
            .bind(device.last_seen_at)
            .bind(device.created_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            sqlx::query(
                "INSERT INTO \"sys_bootstrap_lock\" (\"id\", \"is_locked\", \"setup_token_hash_hex\", \"bootstrapped_account_id\", \"locked_at\") VALUES (1, TRUE, NULL, $1::uuid, $2) ON CONFLICT (\"id\") DO UPDATE SET \"is_locked\" = TRUE, \"setup_token_hash_hex\" = NULL, \"bootstrapped_account_id\" = EXCLUDED.\"bootstrapped_account_id\", \"locked_at\" = EXCLUDED.\"locked_at\"",
            )
            .bind(acc_id)
            .bind(locked_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            tx.commit()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn get_account_by_username(&self, username: &str) -> BoxFuture<'_, Option<AuthAccountRecord>> {
        let uname = username.to_owned();
        Box::pin(async move {
            let sql = format!("{ACCOUNT_SELECT} WHERE a.\"username\" = $1");
            let row = sqlx::query(&sql)
                .bind(uname)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            row.as_ref().map(map_account_row).transpose()
        })
    }

    fn get_account_by_id(&self, auth_account_id: &str) -> BoxFuture<'_, Option<AuthAccountRecord>> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let id = validate_uuid_str(&id, "auth_account_id")?;
            let sql = format!("{ACCOUNT_SELECT} WHERE a.\"auth_account_id\" = $1::uuid");
            let row = sqlx::query(&sql)
                .bind(id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            row.as_ref().map(map_account_row).transpose()
        })
    }

    fn list_accounts(&self) -> BoxFuture<'_, Vec<AuthAccountRecord>> {
        Box::pin(async move {
            let sql = format!("{ACCOUNT_SELECT} ORDER BY a.\"tier\" ASC, a.\"created_at\" ASC");
            let rows = sqlx::query(&sql)
                .fetch_all(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            rows.iter().map(map_account_row).collect()
        })
    }

    fn create_account(&self, account: AuthAccountRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let acc_id = validate_uuid_str(&account.auth_account_id, "auth_account_id")?;
            let mut tx = self
                .pool
                .begin()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            sqlx::query(
                "INSERT INTO \"sys_auth_account\" (\"auth_account_id\", \"user_id\", \"username\", \"password_hash\", \"security_pin_hash\", \"tier\", \"totp_secret_enc\", \"totp_enabled\", \"recovery_code_hashes\", \"failed_attempts\", \"locked_until\", \"is_active\", \"roles\", \"module_profile\", \"allowed_companies\", \"last_login_at\", \"created_at\", \"updated_at\") VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)",
            )
            .bind(acc_id)
            .bind(&account.user_id)
            .bind(&account.username)
            .bind(&account.password_hash)
            .bind(&account.security_pin_hash)
            .bind(account.tier.as_u8() as i16)
            .bind(&account.totp_secret_enc)
            .bind(account.totp_enabled)
            .bind(serde_json::to_value(&account.recovery_code_hashes).unwrap_or_default())
            .bind(account.failed_attempts as i32)
            .bind(account.locked_until)
            .bind(account.is_active)
            .bind(serde_json::to_value(&account.roles).unwrap_or_default())
            .bind(&account.module_profile)
            .bind(serde_json::to_value(&account.allowed_companies).unwrap_or_default())
            .bind(account.last_login_at)
            .bind(account.created_at)
            .bind(account.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| {
                if let sqlx::Error::Database(db_err) = &e
                    && db_err.code().as_deref() == Some("23505")
                {
                    return RbacError::Conflict("username atau user_id sudah terdaftar".into());
                }
                RbacError::Storage(e.to_string())
            })?;

            let ai_mode_json = serde_json::to_value(account.ai_policy.ai_mode)
                .unwrap_or_else(|_| Value::String("disabled".into()));
            let ai_mode_str = ai_mode_json.as_str().unwrap_or("disabled");
            sqlx::query(
                "INSERT INTO \"sys_ai_account_policy\" (\"auth_account_id\", \"ai_enabled\", \"ai_mode\", \"allowed_llm_providers\", \"max_transaction_amount_ai\", \"blocked_tools\", \"require_pin_above_amount\", \"updated_at\") VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8)",
            )
            .bind(acc_id)
            .bind(account.ai_policy.ai_enabled)
            .bind(ai_mode_str)
            .bind(serde_json::to_value(&account.ai_policy.allowed_llm_providers).unwrap_or_default())
            .bind(account.ai_policy.max_transaction_amount_ai)
            .bind(serde_json::to_value(&account.ai_policy.blocked_tools).unwrap_or_default())
            .bind(account.ai_policy.require_pin_above_amount)
            .bind(account.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            tx.commit()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn update_account(&self, account: AuthAccountRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let acc_id = validate_uuid_str(&account.auth_account_id, "auth_account_id")?;
            sqlx::query(
                "UPDATE \"sys_auth_account\" SET \"password_hash\" = $2, \"security_pin_hash\" = $3, \"tier\" = $4, \"totp_secret_enc\" = $5, \"totp_enabled\" = $6, \"recovery_code_hashes\" = $7, \"is_active\" = $8, \"roles\" = $9, \"module_profile\" = $10, \"allowed_companies\" = $11, \"updated_at\" = $12 WHERE \"auth_account_id\" = $1::uuid",
            )
            .bind(acc_id)
            .bind(&account.password_hash)
            .bind(&account.security_pin_hash)
            .bind(account.tier.as_u8() as i16)
            .bind(&account.totp_secret_enc)
            .bind(account.totp_enabled)
            .bind(serde_json::to_value(&account.recovery_code_hashes).unwrap_or_default())
            .bind(account.is_active)
            .bind(serde_json::to_value(&account.roles).unwrap_or_default())
            .bind(&account.module_profile)
            .bind(serde_json::to_value(&account.allowed_companies).unwrap_or_default())
            .bind(account.updated_at)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn update_login_failure(
        &self,
        auth_account_id: &str,
        failed_attempts: u32,
        locked_until: Option<DateTime<Utc>>,
    ) -> BoxFuture<'_, ()> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let id = validate_uuid_str(&id, "auth_account_id")?;
            sqlx::query(
                "UPDATE \"sys_auth_account\" SET \"failed_attempts\" = $2, \"locked_until\" = $3 WHERE \"auth_account_id\" = $1::uuid",
            )
            .bind(id)
            .bind(failed_attempts as i32)
            .bind(locked_until)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn record_login_success(
        &self,
        auth_account_id: &str,
        now: DateTime<Utc>,
        consumed_recovery_hashes: Option<Vec<String>>,
    ) -> BoxFuture<'_, ()> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let id = validate_uuid_str(&id, "auth_account_id")?;
            if let Some(hashes) = consumed_recovery_hashes {
                sqlx::query(
                    "UPDATE \"sys_auth_account\" SET \"failed_attempts\" = 0, \"locked_until\" = NULL, \"last_login_at\" = $2, \"updated_at\" = $2, \"recovery_code_hashes\" = $3 WHERE \"auth_account_id\" = $1::uuid",
                )
                .bind(id)
                .bind(now)
                .bind(serde_json::to_value(hashes).unwrap_or_default())
                .execute(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            } else {
                sqlx::query(
                    "UPDATE \"sys_auth_account\" SET \"failed_attempts\" = 0, \"locked_until\" = NULL, \"last_login_at\" = $2, \"updated_at\" = $2 WHERE \"auth_account_id\" = $1::uuid",
                )
                .bind(id)
                .bind(now)
                .execute(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            }
            Ok(())
        })
    }

    fn upsert_device_session(
        &self,
        session: DeviceSessionRecord,
    ) -> BoxFuture<'_, DeviceSessionRecord> {
        Box::pin(async move {
            let acc_id = validate_uuid_str(&session.auth_account_id, "auth_account_id")?;
            let sess_id = validate_uuid_str(&session.session_id, "session_id")?;
            let row = sqlx::query(
                "INSERT INTO \"sys_device_session\" (\"session_id\", \"auth_account_id\", \"device_id\", \"device_name\", \"public_key_ed25519_b64\", \"fingerprint_sha256\", \"is_server_device\", \"revoked\", \"revoked_at\", \"last_ip\", \"last_seen_at\", \"created_at\")
                 VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                 ON CONFLICT (\"auth_account_id\", \"device_id\") DO UPDATE SET
                   \"device_name\" = EXCLUDED.\"device_name\",
                   \"public_key_ed25519_b64\" = EXCLUDED.\"public_key_ed25519_b64\",
                   \"fingerprint_sha256\" = EXCLUDED.\"fingerprint_sha256\",
                   \"is_server_device\" = EXCLUDED.\"is_server_device\",
                   \"revoked\" = FALSE,
                   \"revoked_at\" = NULL,
                   \"last_ip\" = COALESCE(EXCLUDED.\"last_ip\", \"sys_device_session\".\"last_ip\"),
                   \"last_seen_at\" = COALESCE(EXCLUDED.\"last_seen_at\", \"sys_device_session\".\"last_seen_at\")
                 RETURNING \"session_id\"::text AS \"session_id\", \"auth_account_id\"::text AS \"auth_account_id\", \"device_id\", \"device_name\", \"public_key_ed25519_b64\", \"fingerprint_sha256\", \"is_server_device\", \"revoked\", \"revoked_at\", \"last_ip\", \"last_seen_at\", \"created_at\"",
            )
            .bind(sess_id)
            .bind(acc_id)
            .bind(&session.device_id)
            .bind(&session.device_name)
            .bind(&session.public_key_ed25519_b64)
            .bind(&session.fingerprint_sha256)
            .bind(session.is_server_device)
            .bind(session.revoked)
            .bind(session.revoked_at)
            .bind(&session.last_ip)
            .bind(session.last_seen_at)
            .bind(session.created_at)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            map_session_row(&row)
        })
    }

    fn get_device_session(
        &self,
        auth_account_id: &str,
        device_id: &str,
    ) -> BoxFuture<'_, Option<DeviceSessionRecord>> {
        let acc_id = auth_account_id.to_owned();
        let dev_id = device_id.to_owned();
        Box::pin(async move {
            let acc_id = validate_uuid_str(&acc_id, "auth_account_id")?;
            let row = sqlx::query(
                "SELECT \"session_id\"::text AS \"session_id\", \"auth_account_id\"::text AS \"auth_account_id\", \"device_id\", \"device_name\", \"public_key_ed25519_b64\", \"fingerprint_sha256\", \"is_server_device\", \"revoked\", \"revoked_at\", \"last_ip\", \"last_seen_at\", \"created_at\" FROM \"sys_device_session\" WHERE \"auth_account_id\" = $1::uuid AND \"device_id\" = $2",
            )
            .bind(acc_id)
            .bind(dev_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            row.as_ref().map(map_session_row).transpose()
        })
    }

    fn get_device_session_by_id(
        &self,
        session_id: &str,
    ) -> BoxFuture<'_, Option<DeviceSessionRecord>> {
        let sid = session_id.to_owned();
        Box::pin(async move {
            let sid = validate_uuid_str(&sid, "session_id")?;
            let row = sqlx::query(
                "SELECT \"session_id\"::text AS \"session_id\", \"auth_account_id\"::text AS \"auth_account_id\", \"device_id\", \"device_name\", \"public_key_ed25519_b64\", \"fingerprint_sha256\", \"is_server_device\", \"revoked\", \"revoked_at\", \"last_ip\", \"last_seen_at\", \"created_at\" FROM \"sys_device_session\" WHERE \"session_id\" = $1::uuid",
            )
            .bind(sid)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            row.as_ref().map(map_session_row).transpose()
        })
    }

    fn revoke_device_session(
        &self,
        session_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let sid = session_id.to_owned();
        Box::pin(async move {
            let sid = validate_uuid_str(&sid, "session_id")?;
            let mut tx = self
                .pool
                .begin()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            sqlx::query("UPDATE \"sys_device_session\" SET \"revoked\" = TRUE, \"revoked_at\" = $2 WHERE \"session_id\" = $1::uuid")
                .bind(sid)
                .bind(revoked_at)
                .execute(&mut *tx)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            sqlx::query("UPDATE \"sys_refresh_token\" SET \"revoked_at\" = COALESCE(\"revoked_at\", $2) WHERE \"session_id\" = $1::uuid")
                .bind(sid)
                .bind(revoked_at)
                .execute(&mut *tx)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            tx.commit()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn revoke_all_account_sessions(
        &self,
        auth_account_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let acc_id = auth_account_id.to_owned();
        Box::pin(async move {
            let acc_id = validate_uuid_str(&acc_id, "auth_account_id")?;
            let mut tx = self
                .pool
                .begin()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            sqlx::query("UPDATE \"sys_device_session\" SET \"revoked\" = TRUE, \"revoked_at\" = $2 WHERE \"auth_account_id\" = $1::uuid")
                .bind(acc_id)
                .bind(revoked_at)
                .execute(&mut *tx)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            sqlx::query("UPDATE \"sys_refresh_token\" SET \"revoked_at\" = COALESCE(\"revoked_at\", $2) WHERE \"auth_account_id\" = $1::uuid")
                .bind(acc_id)
                .bind(revoked_at)
                .execute(&mut *tx)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            tx.commit()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn insert_refresh_token(&self, token: RefreshTokenRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let tid = validate_uuid_str(&token.token_id, "token_id")?;
            let fid = validate_uuid_str(&token.family_id, "family_id")?;
            let sid = validate_uuid_str(&token.session_id, "session_id")?;
            let aid = validate_uuid_str(&token.auth_account_id, "auth_account_id")?;
            let rep = token
                .replaced_by
                .as_deref()
                .map(|s| validate_uuid_str(s, "replaced_by"))
                .transpose()?;
            sqlx::query(
                "INSERT INTO \"sys_refresh_token\" (\"token_id\", \"family_id\", \"session_id\", \"auth_account_id\", \"token_hash_hex\", \"expires_at\", \"revoked_at\", \"replaced_by\", \"created_at\") VALUES ($1::uuid, $2::uuid, $3::uuid, $4::uuid, $5, $6, $7, $8::uuid, $9)",
            )
            .bind(tid)
            .bind(fid)
            .bind(sid)
            .bind(aid)
            .bind(&token.token_hash_hex)
            .bind(token.expires_at)
            .bind(token.revoked_at)
            .bind(rep)
            .bind(token.created_at)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn get_refresh_token_by_hash(
        &self,
        token_hash_hex: &str,
    ) -> BoxFuture<'_, Option<RefreshTokenRecord>> {
        let hash = token_hash_hex.to_owned();
        Box::pin(async move {
            let row = sqlx::query(
                "SELECT \"token_id\"::text AS \"token_id\", \"family_id\"::text AS \"family_id\", \"session_id\"::text AS \"session_id\", \"auth_account_id\"::text AS \"auth_account_id\", \"token_hash_hex\", \"expires_at\", \"revoked_at\", \"replaced_by\"::text AS \"replaced_by\", \"created_at\" FROM \"sys_refresh_token\" WHERE \"token_hash_hex\" = $1",
            )
            .bind(hash)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            match row {
                Some(r) => Ok(Some(RefreshTokenRecord {
                    token_id: r
                        .try_get("token_id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    family_id: r
                        .try_get("family_id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    session_id: r
                        .try_get("session_id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    auth_account_id: r
                        .try_get("auth_account_id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    token_hash_hex: r
                        .try_get("token_hash_hex")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    expires_at: r
                        .try_get("expires_at")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    revoked_at: r
                        .try_get("revoked_at")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    replaced_by: r
                        .try_get("replaced_by")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    created_at: r
                        .try_get("created_at")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                })),
                None => Ok(None),
            }
        })
    }

    fn rotate_refresh_token(
        &self,
        old_token_id: &str,
        new_token: RefreshTokenRecord,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let old_id = old_token_id.to_owned();
        Box::pin(async move {
            let old_id = validate_uuid_str(&old_id, "old_token_id")?;
            let new_id = validate_uuid_str(&new_token.token_id, "token_id")?;
            let fid = validate_uuid_str(&new_token.family_id, "family_id")?;
            let sid = validate_uuid_str(&new_token.session_id, "session_id")?;
            let aid = validate_uuid_str(&new_token.auth_account_id, "auth_account_id")?;
            let mut tx = self
                .pool
                .begin()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;

            sqlx::query("UPDATE \"sys_refresh_token\" SET \"revoked_at\" = $2, \"replaced_by\" = $3::uuid WHERE \"token_id\" = $1::uuid")
                .bind(old_id)
                .bind(revoked_at)
                .bind(new_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;

            sqlx::query(
                "INSERT INTO \"sys_refresh_token\" (\"token_id\", \"family_id\", \"session_id\", \"auth_account_id\", \"token_hash_hex\", \"expires_at\", \"revoked_at\", \"replaced_by\", \"created_at\") VALUES ($1::uuid, $2::uuid, $3::uuid, $4::uuid, $5, $6, NULL, NULL, $7)",
            )
            .bind(new_id)
            .bind(fid)
            .bind(sid)
            .bind(aid)
            .bind(&new_token.token_hash_hex)
            .bind(new_token.expires_at)
            .bind(new_token.created_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            tx.commit()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn revoke_refresh_family(
        &self,
        family_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let fid = family_id.to_owned();
        Box::pin(async move {
            let fid = validate_uuid_str(&fid, "family_id")?;
            sqlx::query("UPDATE \"sys_refresh_token\" SET \"revoked_at\" = COALESCE(\"revoked_at\", $2) WHERE \"family_id\" = $1::uuid")
                .bind(fid)
                .bind(revoked_at)
                .execute(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn update_ai_policy(
        &self,
        auth_account_id: &str,
        policy: AiAccountPolicy,
        updated_at: DateTime<Utc>,
    ) -> BoxFuture<'_, ()> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let id = validate_uuid_str(&id, "auth_account_id")?;
            let ai_mode_json = serde_json::to_value(policy.ai_mode)
                .unwrap_or_else(|_| Value::String("disabled".into()));
            let ai_mode_str = ai_mode_json.as_str().unwrap_or("disabled");
            sqlx::query(
                "INSERT INTO \"sys_ai_account_policy\" (\"auth_account_id\", \"ai_enabled\", \"ai_mode\", \"allowed_llm_providers\", \"max_transaction_amount_ai\", \"blocked_tools\", \"require_pin_above_amount\", \"updated_at\")
                 VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8)
                 ON CONFLICT (\"auth_account_id\") DO UPDATE SET
                   \"ai_enabled\" = EXCLUDED.\"ai_enabled\",
                   \"ai_mode\" = EXCLUDED.\"ai_mode\",
                   \"allowed_llm_providers\" = EXCLUDED.\"allowed_llm_providers\",
                   \"max_transaction_amount_ai\" = EXCLUDED.\"max_transaction_amount_ai\",
                   \"blocked_tools\" = EXCLUDED.\"blocked_tools\",
                   \"require_pin_above_amount\" = EXCLUDED.\"require_pin_above_amount\",
                   \"updated_at\" = EXCLUDED.\"updated_at\"",
            )
            .bind(id)
            .bind(policy.ai_enabled)
            .bind(ai_mode_str)
            .bind(serde_json::to_value(&policy.allowed_llm_providers).unwrap_or_default())
            .bind(policy.max_transaction_amount_ai)
            .bind(serde_json::to_value(&policy.blocked_tools).unwrap_or_default())
            .bind(policy.require_pin_above_amount)
            .bind(updated_at)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn set_kill_switch(&self, state: KillSwitchState) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO \"sys_kill_switch\" (\"id\", \"global_disabled\", \"disabled_accounts\", \"reason\", \"updated_at\", \"updated_by\")
                 VALUES (1, $1, $2, $3, COALESCE($4, NOW()), $5)
                 ON CONFLICT (\"id\") DO UPDATE SET
                   \"global_disabled\" = EXCLUDED.\"global_disabled\",
                   \"disabled_accounts\" = EXCLUDED.\"disabled_accounts\",
                   \"reason\" = EXCLUDED.\"reason\",
                   \"updated_at\" = EXCLUDED.\"updated_at\",
                   \"updated_by\" = EXCLUDED.\"updated_by\"",
            )
            .bind(state.global_disabled)
            .bind(serde_json::to_value(&state.disabled_accounts).unwrap_or_default())
            .bind(state.reason)
            .bind(state.updated_at)
            .bind(state.updated_by)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn append_audit_log(&self, entry: AuditLogEntry) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let aid = validate_uuid_str(&entry.audit_id, "audit_id")?;
            let actor_uuid_str = entry
                .actor_account_id
                .as_deref()
                .filter(|s| Uuid::parse_str(s).is_ok());
            sqlx::query(
                "INSERT INTO \"security_audit_log\" (\"audit_id\", \"event_time\", \"event_type\", \"actor_account_id\", \"actor_username\", \"actor_tier\", \"target_doctype\", \"target_name\", \"remote_addr\", \"success\", \"reason\", \"metadata\") VALUES ($1::uuid, $2, $3, $4::uuid, $5, $6, $7, $8, $9, $10, $11, $12)",
            )
            .bind(aid)
            .bind(entry.event_time)
            .bind(&entry.event_type)
            .bind(actor_uuid_str)
            .bind(&entry.actor_username)
            .bind(entry.actor_tier.map(|t| t.as_u8() as i16))
            .bind(&entry.target_doctype)
            .bind(&entry.target_name)
            .bind(&entry.remote_addr)
            .bind(entry.success)
            .bind(&entry.reason)
            .bind(&entry.metadata)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn list_audit_logs(&self, limit: usize) -> BoxFuture<'_, Vec<AuditLogEntry>> {
        Box::pin(async move {
            let rows = sqlx::query(
                "SELECT \"audit_id\"::text AS \"audit_id\", \"event_time\", \"event_type\", \"actor_account_id\"::text AS \"actor_account_id\", \"actor_username\", \"actor_tier\", \"target_doctype\", \"target_name\", \"remote_addr\", \"success\", \"reason\", \"metadata\" FROM \"security_audit_log\" ORDER BY \"event_time\" DESC LIMIT $1",
            )
            .bind(limit.min(500) as i64)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                let tier_opt = r
                    .try_get::<Option<i16>, _>("actor_tier")
                    .ok()
                    .flatten()
                    .and_then(|t| UserTier::try_from(t as u8).ok());
                out.push(AuditLogEntry {
                    audit_id: r
                        .try_get("audit_id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    event_time: r
                        .try_get("event_time")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    event_type: r
                        .try_get("event_type")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    actor_account_id: r.try_get("actor_account_id").ok().flatten(),
                    actor_username: r.try_get("actor_username").ok().flatten(),
                    actor_tier: tier_opt,
                    target_doctype: r.try_get("target_doctype").ok().flatten(),
                    target_name: r.try_get("target_name").ok().flatten(),
                    remote_addr: r.try_get("remote_addr").ok().flatten(),
                    success: r.try_get("success").unwrap_or(false),
                    reason: r.try_get("reason").ok().flatten(),
                    metadata: r
                        .try_get("metadata")
                        .unwrap_or_else(|_| Value::Object(Default::default())),
                });
            }
            Ok(out)
        })
    }

    fn list_custom_docperms(
        &self,
        doctype: Option<&str>,
    ) -> BoxFuture<'_, Vec<CustomDocPermRecord>> {
        let dt = doctype.map(str::to_owned);
        Box::pin(async move {
            let rows = match dt {
                Some(ref d) => sqlx::query(SQL_LIST_CUSTOM_DOCPERMS_BY_PARENT)
                    .bind(d)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|e| RbacError::Storage(e.to_string()))?,
                None => sqlx::query(SQL_LIST_CUSTOM_DOCPERMS_ALL)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|e| RbacError::Storage(e.to_string()))?,
            };
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                out.push(CustomDocPermRecord {
                    id: r
                        .try_get("id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    parent: r
                        .try_get("parent")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    perm: DocPermSpec {
                        role: r
                            .try_get("role")
                            .map_err(|e| RbacError::Storage(e.to_string()))?,
                        permlevel: r.try_get::<i32, _>("permlevel").unwrap_or(0) as u32,
                        if_owner: r.try_get("if_owner").unwrap_or(false),
                        read: r.try_get("read").unwrap_or(false),
                        write: r.try_get("write").unwrap_or(false),
                        create: r.try_get("create").unwrap_or(false),
                        delete: r.try_get("delete").unwrap_or(false),
                        submit: r.try_get("submit").unwrap_or(false),
                        cancel: r.try_get("cancel").unwrap_or(false),
                        amend: r.try_get("amend").unwrap_or(false),
                        report: r.try_get("report").unwrap_or(false),
                        export: r.try_get("export").unwrap_or(false),
                        import: r.try_get("import").unwrap_or(false),
                        print: r.try_get("print").unwrap_or(false),
                        email: r.try_get("email").unwrap_or(false),
                        select: r.try_get("select").unwrap_or(false),
                        share: r.try_get("share").unwrap_or(false),
                    },
                });
            }
            Ok(out)
        })
    }

    fn upsert_custom_docperm(&self, rec: CustomDocPermRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            sqlx::query(SQL_UPSERT_CUSTOM_DOCPERM)
                .bind(&rec.id)
                .bind(&rec.parent)
                .bind(&rec.perm.role)
                .bind(rec.perm.permlevel as i32)
                .bind(rec.perm.if_owner)
                .bind(rec.perm.read)
                .bind(rec.perm.write)
                .bind(rec.perm.create)
                .bind(rec.perm.delete)
                .bind(rec.perm.submit)
                .bind(rec.perm.cancel)
                .bind(rec.perm.amend)
                .bind(rec.perm.report)
                .bind(rec.perm.export)
                .bind(rec.perm.import)
                .bind(rec.perm.print)
                .bind(rec.perm.email)
                .bind(rec.perm.select)
                .bind(rec.perm.share)
                .execute(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn get_module_profile(&self, name: &str) -> BoxFuture<'_, Option<ModuleProfileRecord>> {
        let n = name.to_owned();
        Box::pin(async move {
            let row = sqlx::query(SQL_GET_MODULE_PROFILE)
                .bind(n)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            match row {
                Some(r) => {
                    let blocked_val: Value = r
                        .try_get("blocked_modules")
                        .unwrap_or_else(|_| Value::Array(vec![]));
                    Ok(Some(ModuleProfileRecord {
                        module_profile_name: r
                            .try_get("module_profile_name")
                            .map_err(|e| RbacError::Storage(e.to_string()))?,
                        blocked_modules: serde_json::from_value(blocked_val).unwrap_or_default(),
                    }))
                }
                None => Ok(None),
            }
        })
    }

    fn upsert_module_profile(&self, profile: ModuleProfileRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            sqlx::query(SQL_UPSERT_MODULE_PROFILE)
                .bind(&profile.module_profile_name)
                .bind(serde_json::to_value(&profile.blocked_modules).unwrap_or_default())
                .execute(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn list_user_permissions(&self, user_id: &str) -> BoxFuture<'_, Vec<StoredUserPermission>> {
        let uid = user_id.to_owned();
        Box::pin(async move {
            let rows = sqlx::query(SQL_LIST_USER_PERMISSIONS)
                .bind(uid)
                .fetch_all(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                out.push(StoredUserPermission {
                    id: r
                        .try_get("id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    user_id: r
                        .try_get("user_id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    allow_doctype: r
                        .try_get("allow_doctype")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    for_value: r
                        .try_get("for_value")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    applicable_for: r.try_get("applicable_for").ok().flatten(),
                    hide_descendants: r.try_get("hide_descendants").unwrap_or(false),
                    is_default: r.try_get("is_default").unwrap_or(false),
                });
            }
            Ok(out)
        })
    }

    fn upsert_user_permission(&self, perm: StoredUserPermission) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let id = validate_uuid_str(&perm.id, "user_permission_id")?;
            sqlx::query(SQL_UPSERT_USER_PERMISSION)
                .bind(id)
                .bind(&perm.user_id)
                .bind(&perm.allow_doctype)
                .bind(&perm.for_value)
                .bind(&perm.applicable_for)
                .bind(perm.hide_descendants)
                .bind(perm.is_default)
                .execute(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn list_authorization_rules(
        &self,
        doctype: Option<&str>,
    ) -> BoxFuture<'_, Vec<AuthorizationRuleRecord>> {
        let dt = doctype.map(str::to_owned);
        Box::pin(async move {
            let rows = match dt {
                Some(ref d) => sqlx::query(SQL_LIST_AUTHORIZATION_RULES_BY_DOCTYPE)
                    .bind(d)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|e| RbacError::Storage(e.to_string()))?,
                None => sqlx::query(SQL_LIST_AUTHORIZATION_RULES_ALL)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(|e| RbacError::Storage(e.to_string()))?,
            };
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                out.push(AuthorizationRuleRecord {
                    id: r
                        .try_get("id")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    transaction: r
                        .try_get("transaction")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    based_on: r
                        .try_get("based_on")
                        .map_err(|e| RbacError::Storage(e.to_string()))?,
                    company: r.try_get("company").ok().flatten(),
                    value: r.try_get("value").unwrap_or(Decimal::ZERO),
                    system_role: r.try_get("system_role").ok().flatten(),
                    system_user: r.try_get("system_user").ok().flatten(),
                    approving_role: r.try_get("approving_role").ok().flatten(),
                    approving_user: r.try_get("approving_user").ok().flatten(),
                });
            }
            Ok(out)
        })
    }

    fn upsert_authorization_rule(&self, rule: AuthorizationRuleRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let id = validate_uuid_str(&rule.id, "authorization_rule_id")?;
            sqlx::query(SQL_UPSERT_AUTHORIZATION_RULE)
                .bind(id)
                .bind(&rule.transaction)
                .bind(&rule.based_on)
                .bind(&rule.company)
                .bind(rule.value)
                .bind(&rule.system_role)
                .bind(&rule.system_user)
                .bind(&rule.approving_role)
                .bind(&rule.approving_user)
                .execute(&self.pool)
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn create_registration_code(&self, rec: RegistrationCodeRecord) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let code_id = validate_uuid_str(&rec.code_id, "code_id")?;
            let created_by = rec
                .created_by
                .as_deref()
                .map(|s| validate_uuid_str(s, "created_by"))
                .transpose()?;
            let roles_json =
                serde_json::to_value(&rec.roles).map_err(|e| RbacError::Storage(e.to_string()))?;
            let companies_json = serde_json::to_value(&rec.allowed_companies)
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            sqlx::query(
                "INSERT INTO \"sys_registration_code\" (\"code_id\", \"code\", \"label\", \"default_tier\", \"roles\", \"allowed_companies\", \"max_uses\", \"used_count\", \"is_active\", \"expires_at\", \"created_by\", \"created_at\")
                 VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11::uuid, $12)",
            )
            .bind(code_id)
            .bind(&rec.code)
            .bind(&rec.label)
            .bind(rec.default_tier.as_u8() as i16)
            .bind(roles_json)
            .bind(companies_json)
            .bind(rec.max_uses as i32)
            .bind(rec.used_count as i32)
            .bind(rec.is_active)
            .bind(rec.expires_at)
            .bind(created_by)
            .bind(rec.created_at)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(())
        })
    }

    fn list_registration_codes(&self) -> BoxFuture<'_, Vec<RegistrationCodeRecord>> {
        Box::pin(async move {
            let rows = sqlx::query(
                "SELECT \"code_id\"::text AS \"code_id\", \"code\", \"label\", \"default_tier\", \"roles\", \"allowed_companies\", \"max_uses\", \"used_count\", \"is_active\", \"expires_at\", \"created_by\"::text AS \"created_by\", \"created_at\"
                 FROM \"sys_registration_code\" ORDER BY \"created_at\" DESC",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            rows.into_iter().map(map_registration_code_row).collect()
        })
    }

    fn get_registration_code_by_code(
        &self,
        code: &str,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>> {
        let target = code.trim().to_ascii_uppercase();
        Box::pin(async move {
            let row = sqlx::query(
                "SELECT \"code_id\"::text AS \"code_id\", \"code\", \"label\", \"default_tier\", \"roles\", \"allowed_companies\", \"max_uses\", \"used_count\", \"is_active\", \"expires_at\", \"created_by\"::text AS \"created_by\", \"created_at\"
                 FROM \"sys_registration_code\" WHERE UPPER(\"code\") = $1",
            )
            .bind(target)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            row.map(map_registration_code_row).transpose()
        })
    }

    fn consume_registration_code(
        &self,
        code: &str,
        now: DateTime<Utc>,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>> {
        let target = code.trim().to_ascii_uppercase();
        Box::pin(async move {
            let row = sqlx::query(
                "UPDATE \"sys_registration_code\"
                 SET \"used_count\" = \"used_count\" + 1
                 WHERE UPPER(\"code\") = $1
                   AND \"is_active\" = TRUE
                   AND \"used_count\" < \"max_uses\"
                   AND (\"expires_at\" IS NULL OR \"expires_at\" > $2)
                 RETURNING \"code_id\"::text AS \"code_id\", \"code\", \"label\", \"default_tier\", \"roles\", \"allowed_companies\", \"max_uses\", \"used_count\", \"is_active\", \"expires_at\", \"created_by\"::text AS \"created_by\", \"created_at\"",
            )
            .bind(target)
            .bind(now)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            row.map(map_registration_code_row).transpose()
        })
    }

    fn complete_registration_with_code(
        &self,
        code: &str,
        now: DateTime<Utc>,
        account: AuthAccountRecord,
        device: DeviceSessionRecord,
    ) -> BoxFuture<'_, Option<RegistrationCodeRecord>> {
        let target = code.trim().to_ascii_uppercase();
        Box::pin(async move {
            let mut tx = self
                .pool
                .begin()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;

            let existing_user: Option<String> = sqlx::query_scalar(
                "SELECT \"auth_account_id\"::text FROM \"sys_auth_account\" WHERE \"username\" = $1",
            )
            .bind(&account.username)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            if existing_user.is_some() {
                return Err(RbacError::Conflict(format!(
                    "nama pengguna '{}' sudah terdaftar",
                    account.username
                )));
            }

            let row = sqlx::query(
                "UPDATE \"sys_registration_code\"
                 SET \"used_count\" = \"used_count\" + 1
                 WHERE UPPER(\"code\") = $1
                   AND \"is_active\" = TRUE
                   AND \"used_count\" < \"max_uses\"
                   AND (\"expires_at\" IS NULL OR \"expires_at\" > $2)
                 RETURNING \"code_id\"::text AS \"code_id\", \"code\", \"label\", \"default_tier\", \"roles\", \"allowed_companies\", \"max_uses\", \"used_count\", \"is_active\", \"expires_at\", \"created_by\"::text AS \"created_by\", \"created_at\"",
            )
            .bind(target)
            .bind(now)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            let Some(row) = row else {
                return Ok(None);
            };
            let code_rec = map_registration_code_row(row)?;

            let acc_id = validate_uuid_str(&account.auth_account_id, "auth_account_id")?;
            let sess_id = validate_uuid_str(&device.session_id, "session_id")?;

            sqlx::query(
                "INSERT INTO \"sys_auth_account\" (\"auth_account_id\", \"user_id\", \"username\", \"password_hash\", \"security_pin_hash\", \"tier\", \"totp_secret_enc\", \"totp_enabled\", \"recovery_code_hashes\", \"failed_attempts\", \"locked_until\", \"is_active\", \"roles\", \"module_profile\", \"allowed_companies\", \"last_login_at\", \"created_at\", \"updated_at\") VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)",
            )
            .bind(acc_id)
            .bind(&account.user_id)
            .bind(&account.username)
            .bind(&account.password_hash)
            .bind(&account.security_pin_hash)
            .bind(account.tier.as_u8() as i16)
            .bind(&account.totp_secret_enc)
            .bind(account.totp_enabled)
            .bind(serde_json::to_value(&account.recovery_code_hashes).unwrap_or_default())
            .bind(account.failed_attempts as i32)
            .bind(account.locked_until)
            .bind(account.is_active)
            .bind(serde_json::to_value(&account.roles).unwrap_or_default())
            .bind(&account.module_profile)
            .bind(serde_json::to_value(&account.allowed_companies).unwrap_or_default())
            .bind(account.last_login_at)
            .bind(account.created_at)
            .bind(account.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            let ai_mode_json = serde_json::to_value(account.ai_policy.ai_mode)
                .unwrap_or_else(|_| Value::String("draft_only".into()));
            let ai_mode_str = ai_mode_json.as_str().unwrap_or("draft_only");
            sqlx::query(
                "INSERT INTO \"sys_ai_account_policy\" (\"auth_account_id\", \"ai_enabled\", \"ai_mode\", \"allowed_llm_providers\", \"max_transaction_amount_ai\", \"blocked_tools\", \"require_pin_above_amount\", \"updated_at\") VALUES ($1::uuid, $2, $3, $4, $5, $6, $7, $8)",
            )
            .bind(acc_id)
            .bind(account.ai_policy.ai_enabled)
            .bind(ai_mode_str)
            .bind(serde_json::to_value(&account.ai_policy.allowed_llm_providers).unwrap_or_default())
            .bind(account.ai_policy.max_transaction_amount_ai)
            .bind(serde_json::to_value(&account.ai_policy.blocked_tools).unwrap_or_default())
            .bind(account.ai_policy.require_pin_above_amount)
            .bind(account.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            sqlx::query(
                "INSERT INTO \"sys_device_session\" (\"session_id\", \"auth_account_id\", \"device_id\", \"device_name\", \"public_key_ed25519_b64\", \"fingerprint_sha256\", \"is_server_device\", \"revoked\", \"revoked_at\", \"last_ip\", \"last_seen_at\", \"created_at\") VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
            )
            .bind(sess_id)
            .bind(acc_id)
            .bind(&device.device_id)
            .bind(&device.device_name)
            .bind(&device.public_key_ed25519_b64)
            .bind(&device.fingerprint_sha256)
            .bind(device.is_server_device)
            .bind(device.revoked)
            .bind(device.revoked_at)
            .bind(&device.last_ip)
            .bind(device.last_seen_at)
            .bind(device.created_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;

            tx.commit()
                .await
                .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(Some(code_rec))
        })
    }

    fn revoke_registration_code(&self, code_id: &str) -> BoxFuture<'_, bool> {
        let id = code_id.to_owned();
        Box::pin(async move {
            let id = validate_uuid_str(&id, "code_id")?;
            let res = sqlx::query(
                "UPDATE \"sys_registration_code\" SET \"is_active\" = FALSE WHERE \"code_id\" = $1::uuid",
            )
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(res.rows_affected() > 0)
        })
    }

    fn list_revoked_session_ids(&self) -> BoxFuture<'_, Vec<String>> {
        Box::pin(async move {
            let rows = sqlx::query(
                "SELECT \"session_id\"::text AS \"session_id\" FROM \"sys_device_session\" WHERE \"revoked\" = TRUE",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(rows
                .into_iter()
                .filter_map(|r| r.try_get::<String, _>("session_id").ok())
                .collect())
        })
    }

    fn list_inactive_account_ids(&self) -> BoxFuture<'_, Vec<String>> {
        Box::pin(async move {
            let rows = sqlx::query(
                "SELECT \"auth_account_id\"::text AS \"auth_account_id\" FROM \"sys_auth_account\" WHERE \"is_active\" = FALSE",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(rows
                .into_iter()
                .filter_map(|r| r.try_get::<String, _>("auth_account_id").ok())
                .collect())
        })
    }

    fn list_account_token_generations(&self) -> BoxFuture<'_, Vec<(String, u64)>> {
        Box::pin(async move {
            let rows = sqlx::query(
                "SELECT \"auth_account_id\"::text AS \"auth_account_id\", \"token_generation\" FROM \"sys_auth_account\" WHERE \"token_generation\" > 0",
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(rows
                .into_iter()
                .filter_map(|r| {
                    let id = r.try_get::<String, _>("auth_account_id").ok()?;
                    let generation = r.try_get::<i64, _>("token_generation").ok()?;
                    Some((id, generation.max(0) as u64))
                })
                .collect())
        })
    }

    fn bump_account_token_generation(&self, auth_account_id: &str) -> BoxFuture<'_, u64> {
        let id = auth_account_id.to_owned();
        Box::pin(async move {
            let id = validate_uuid_str(&id, "auth_account_id")?;
            let next: i64 = sqlx::query_scalar(
                "UPDATE \"sys_auth_account\" SET \"token_generation\" = \"token_generation\" + 1, \"updated_at\" = NOW() WHERE \"auth_account_id\" = $1::uuid RETURNING \"token_generation\"",
            )
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RbacError::Storage(e.to_string()))?;
            Ok(next.max(0) as u64)
        })
    }
}

fn map_registration_code_row(
    row: sqlx::postgres::PgRow,
) -> Result<RegistrationCodeRecord, RbacError> {
    let tier_raw: i16 = row
        .try_get("default_tier")
        .map_err(|e| RbacError::Storage(e.to_string()))?;
    let default_tier = UserTier::try_from(tier_raw as u8).unwrap_or(UserTier::Tier3Staff);
    let roles_val: Value = row
        .try_get("roles")
        .unwrap_or_else(|_| Value::Array(vec![]));
    let companies_val: Value = row
        .try_get("allowed_companies")
        .unwrap_or_else(|_| Value::Array(vec![]));
    let max_uses: i32 = row.try_get("max_uses").unwrap_or(1);
    let used_count: i32 = row.try_get("used_count").unwrap_or(0);
    Ok(RegistrationCodeRecord {
        code_id: row
            .try_get("code_id")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        code: row
            .try_get("code")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
        label: row.try_get("label").unwrap_or_default(),
        default_tier,
        roles: serde_json::from_value(roles_val).unwrap_or_default(),
        allowed_companies: serde_json::from_value(companies_val).unwrap_or_default(),
        max_uses: max_uses.max(1) as u32,
        used_count: used_count.max(0) as u32,
        is_active: row.try_get("is_active").unwrap_or(false),
        expires_at: row.try_get("expires_at").ok().flatten(),
        created_by: row.try_get("created_by").ok().flatten(),
        created_at: row
            .try_get("created_at")
            .map_err(|e| RbacError::Storage(e.to_string()))?,
    })
}
