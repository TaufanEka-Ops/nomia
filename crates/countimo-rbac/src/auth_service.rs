use std::sync::Arc;

use countimo_types::{AuthPrincipal, UserTier};
use serde::{Deserialize, Serialize};

use crate::RbacError;
use crate::store::{AuthStore, Clock};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapRequest {
    pub setup_token: String,
    pub username: String,
    pub password: String,
    pub totp_code: String,
    pub device_name: String,
    pub device_public_key_ed25519_b64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub totp_code: Option<String>,
    pub recovery_code: Option<String>,
    pub device_id: String,
    pub device_signature_b64: Option<String>,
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

/// Core authentication workflow seam (implemented in `Sub-Milestone 1A`).
pub struct AuthService<S: AuthStore, C: Clock> {
    store: Arc<S>,
    clock: Arc<C>,
}

impl<S: AuthStore, C: Clock> AuthService<S, C> {
    pub fn new(store: Arc<S>, clock: Arc<C>) -> Self {
        Self { store, clock }
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn clock(&self) -> &C {
        &self.clock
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
}
