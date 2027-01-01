//! Countimo RBAC, Authentication, SessionGate, PolicyGate, and Hybrid RLS Compiler (`Sub-Milestone 1A`).
//!
//! Deep module seams locked upfront:
//! - [`store::AuthStore`], [`store::Clock`], & [`store::DeviceKeyVerifier`] for unit-testing `AuthService` & `PolicyGate` without PostgreSQL.
//! - [`auth_service::AuthService`] for Tier 0 loopback bootstrap, Argon2id, TOTP, Ed25519 JWT, and refresh rotation.
//! - [`session_gate::SessionGate`] for `<1 ms` in-memory session/kill-switch revocation.
//! - [`policy_gate::PolicyGate`] for 4-layer RBAC (`Module Profile`, `DocPerm`/`Custom DocPerm`, `User Permission`, `Authorization Rule`).
//! - [`rls_compiler::RlsCompiler`] for parameterized `WHERE` predicates and `permlevel` projection.
//! - [`authorized_tx::AuthorizedTx`] for `SET LOCAL ROLE countimo_app` + RLS GUC scoping.

pub mod auth_service;
pub mod authorized_tx;
pub mod crypto;
pub mod error;
pub mod license;
pub mod policy_gate;
pub mod rls_compiler;
pub mod session_gate;
pub mod store;

pub use auth_service::{
    AuthChallengeResponse, AuthService, BootstrapRequest, BootstrapResponse, LoginRequest,
    LoginResponse, RegisterWithCodeRequest, RequestContext, TokenPair, TotpEnrollment,
    generate_registration_code,
};
pub use authorized_tx::AuthorizedTx;
pub use crypto::{PURPOSE_DOC_PASSWORD, PURPOSE_TOTP, PURPOSE_WEBHOOK_SECRET, SecretCipher};
pub use error::RbacError;
pub use license::{
    LicenseEnvelope, LicensePayload, LicenseStatus, VerifiedLicense,
    resolve_license_verifying_key_hex, sign_license_payload, verify_license_json,
};
pub use policy_gate::{PolicyDecision, PolicyGate};
pub use rls_compiler::{CompiledRlsPredicate, RlsClause, RlsCompiler, UserPermissionScope};
pub use session_gate::{SessionGate, SessionStatus};
pub use store::{
    AuditLogEntry, AuthAccountRecord, AuthStore, AuthorizationRuleRecord, BootstrapState, Clock,
    CustomDocPermRecord, DeviceKeyVerifier, DeviceSessionRecord, Ed25519DeviceKeyVerifier,
    FixedClock, InMemoryAuthStore, ModuleProfileRecord, PgAuthStore, RefreshTokenRecord,
    RegistrationCodeRecord, StoredUserPermission, SystemClock,
};
