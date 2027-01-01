use std::sync::Arc;

use arc_swap::ArcSwap;
use countimo_types::KillSwitchState;
use dashmap::DashMap;

/// In-memory `<1 ms` revocation & kill-switch gate backed by `DashMap` and lock-free `ArcSwap`.
#[derive(Debug, Default)]
pub struct SessionGate {
    revoked_sessions: DashMap<String, ()>,
    revoked_accounts: DashMap<String, ()>,
    account_generations: DashMap<String, u64>,
    kill_switch: ArcSwap<KillSwitchState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Active,
    Revoked,
    KillSwitched,
}

impl SessionGate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn check(&self, session_id: &str, auth_account_id: &str) -> SessionStatus {
        let ks = self.kill_switch.load();
        if ks.is_blocked(auth_account_id) {
            return SessionStatus::KillSwitched;
        }
        if self.revoked_accounts.contains_key(auth_account_id) {
            return SessionStatus::Revoked;
        }
        if self.revoked_sessions.contains_key(session_id) {
            return SessionStatus::Revoked;
        }
        SessionStatus::Active
    }

    pub fn check_with_generation(
        &self,
        session_id: &str,
        auth_account_id: &str,
        token_generation: u64,
    ) -> SessionStatus {
        let base = self.check(session_id, auth_account_id);
        if base != SessionStatus::Active {
            return base;
        }
        if let Some(current_gen) = self.account_generations.get(auth_account_id)
            && *current_gen != token_generation
        {
            return SessionStatus::Revoked;
        }
        SessionStatus::Active
    }

    pub fn current_generation(&self, auth_account_id: &str) -> u64 {
        self.account_generations
            .get(auth_account_id)
            .map(|v| *v)
            .unwrap_or(0)
    }

    pub fn set_account_generation(&self, auth_account_id: &str, generation: u64) {
        self.account_generations
            .insert(auth_account_id.to_owned(), generation);
    }

    /// Bumps the account generation counter so previously minted tokens are invalidated in `<1 ms`
    /// (used on tier/role change, lockout, or forced re-login) while allowing newly issued tokens.
    pub fn bump_account_generation(&self, auth_account_id: &str) -> u64 {
        let mut entry = self
            .account_generations
            .entry(auth_account_id.to_owned())
            .or_insert(0);
        *entry += 1;
        *entry
    }

    pub fn revoke_session(&self, session_id: &str) {
        self.revoked_sessions.insert(session_id.to_owned(), ());
    }

    pub fn restore_session(&self, session_id: &str) {
        self.revoked_sessions.remove(session_id);
    }

    pub fn revoke_account(&self, auth_account_id: &str) {
        self.revoked_accounts.insert(auth_account_id.to_owned(), ());
    }

    pub fn restore_account(&self, auth_account_id: &str) {
        self.revoked_accounts.remove(auth_account_id);
    }

    pub fn set_kill_switch(&self, state: KillSwitchState) {
        self.kill_switch.store(Arc::new(state));
    }

    pub fn kill_switch_snapshot(&self) -> KillSwitchState {
        self.kill_switch.load().as_ref().clone()
    }
}
