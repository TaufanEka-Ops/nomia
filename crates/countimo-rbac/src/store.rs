use std::future::Future;
use std::pin::Pin;

use chrono::{DateTime, Utc};
use countimo_types::{AuthPrincipal, DevicePublicKeyInfo, KillSwitchState};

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

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, RbacError>> + Send + 'a>>;

/// Persistence seam for `AuthAccount`, `DeviceSession`, `RefreshToken`, `KillSwitch`, and `UserPermission`.
/// Implemented by `InMemoryAuthStore` in tests and PostgreSQL store in `Sub-Milestone 1A`.
pub trait AuthStore: Send + Sync {
    fn count_tier0_accounts(&self) -> BoxFuture<'_, usize>;
    fn get_principal_by_account_id(
        &self,
        auth_account_id: &str,
    ) -> BoxFuture<'_, Option<AuthPrincipal>>;
    fn get_kill_switch(&self) -> BoxFuture<'_, KillSwitchState>;
    fn list_device_keys(&self, auth_account_id: &str) -> BoxFuture<'_, Vec<DevicePublicKeyInfo>>;
}
