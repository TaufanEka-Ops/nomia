use std::collections::HashSet;
use std::sync::RwLock;

use countimo_types::KillSwitchState;

/// In-memory `<1 ms` revocation & kill-switch gate (expanded with `DashMap` in `Sub-Milestone 1A`).
#[derive(Debug, Default)]
pub struct SessionGate {
    revoked_sessions: RwLock<HashSet<String>>,
    revoked_accounts: RwLock<HashSet<String>>,
    kill_switch: RwLock<KillSwitchState>,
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
        if let Ok(ks) = self.kill_switch.read()
            && ks.is_blocked(auth_account_id)
        {
            return SessionStatus::KillSwitched;
        }
        if let Ok(accs) = self.revoked_accounts.read()
            && accs.contains(auth_account_id)
        {
            return SessionStatus::Revoked;
        }
        if let Ok(sess) = self.revoked_sessions.read()
            && sess.contains(session_id)
        {
            return SessionStatus::Revoked;
        }
        SessionStatus::Active
    }

    pub fn revoke_session(&self, session_id: &str) {
        if let Ok(mut sess) = self.revoked_sessions.write() {
            sess.insert(session_id.to_owned());
        }
    }

    pub fn revoke_account(&self, auth_account_id: &str) {
        if let Ok(mut accs) = self.revoked_accounts.write() {
            accs.insert(auth_account_id.to_owned());
        }
    }

    pub fn set_kill_switch(&self, state: KillSwitchState) {
        if let Ok(mut ks) = self.kill_switch.write() {
            *ks = state;
        }
    }
}
