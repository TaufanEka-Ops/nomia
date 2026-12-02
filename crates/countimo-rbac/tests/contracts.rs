use countimo_rbac::{
    AuthService, InMemoryAuthStore, PolicyGate, RbacError, SessionGate, SessionStatus, SystemClock,
};
use countimo_types::{
    AiAccountPolicy, AuthPrincipal, CountimoError, KillSwitchState, UserTier,
};

fn sample_principal(tier: UserTier) -> AuthPrincipal {
    AuthPrincipal {
        auth_account_id: "acc-1".to_owned(),
        user_id: "u1".to_owned(),
        username: "admin".to_owned(),
        tier,
        device_id: "dev-1".to_owned(),
        session_id: "sess-1".to_owned(),
        roles: vec!["System Manager".to_owned()],
        module_profile: None,
        allowed_companies: vec!["PT Demo".to_owned()],
        ai_policy: AiAccountPolicy::default(),
    }
}

#[test]
fn tier0_loopback_and_governance_guards_enforce_403_for_tier1() {
    let t0 = sample_principal(UserTier::Tier0AdminServer);
    let t1 = sample_principal(UserTier::Tier1AdminOps);

    assert!(PolicyGate::require_tier0(&t0).is_ok());
    assert!(matches!(
        PolicyGate::require_tier0(&t1),
        Err(RbacError::Forbidden(_))
    ));

    assert!(AuthService::<InMemoryAuthStore, SystemClock>::tier0_requires_loopback(UserTier::Tier0AdminServer, true).is_ok());
    assert!(matches!(
        AuthService::<InMemoryAuthStore, SystemClock>::tier0_requires_loopback(UserTier::Tier0AdminServer, false),
        Err(RbacError::Forbidden(_))
    ));

    let converted: CountimoError = RbacError::TooManyRequests("limit".into()).into();
    assert!(matches!(converted, CountimoError::TooManyRequests(_)));
}

#[test]
fn session_gate_enforces_instant_revoke_and_kill_switch() {
    let gate = SessionGate::new();
    assert_eq!(gate.check("sess-1", "acc-1"), SessionStatus::Active);

    gate.revoke_session("sess-1");
    assert_eq!(gate.check("sess-1", "acc-1"), SessionStatus::Revoked);
    assert_eq!(gate.check("sess-2", "acc-1"), SessionStatus::Active);

    gate.set_kill_switch(KillSwitchState {
        global_disabled: true,
        ..Default::default()
    });
    assert_eq!(gate.check("sess-2", "acc-1"), SessionStatus::KillSwitched);
}
