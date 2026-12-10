use countimo_rbac::{
    AuthService, InMemoryAuthStore, PolicyGate, RbacError, SessionGate, SessionStatus, SystemClock,
};
use countimo_types::{AiAccountPolicy, AuthPrincipal, CountimoError, KillSwitchState, UserTier};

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

    assert!(
        AuthService::<InMemoryAuthStore, SystemClock>::tier0_requires_loopback(
            UserTier::Tier0AdminServer,
            true
        )
        .is_ok()
    );
    assert!(matches!(
        AuthService::<InMemoryAuthStore, SystemClock>::tier0_requires_loopback(
            UserTier::Tier0AdminServer,
            false
        ),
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

fn collect_unquoted_sql_words(sql: &str) -> Vec<String> {
    let mut words = Vec::new();
    let bytes = sql.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            i += 1;
        } else if b == b'\'' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'\'' {
                i += 1;
            }
            i += 1;
        } else if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            words.push(sql[start..i].to_owned());
        } else {
            i += 1;
        }
    }
    words
}

#[test]
fn pg_auth_store_sys_rbac_sql_quotes_all_table_and_column_identifiers_including_create_and_select()
{
    use countimo_rbac::store::{
        SQL_GET_MODULE_PROFILE, SQL_LIST_AUTHORIZATION_RULES_ALL,
        SQL_LIST_AUTHORIZATION_RULES_BY_DOCTYPE, SQL_LIST_CUSTOM_DOCPERMS_ALL,
        SQL_LIST_CUSTOM_DOCPERMS_BY_PARENT, SQL_LIST_USER_PERMISSIONS,
        SQL_UPSERT_AUTHORIZATION_RULE, SQL_UPSERT_CUSTOM_DOCPERM, SQL_UPSERT_MODULE_PROFILE,
        SQL_UPSERT_USER_PERMISSION,
    };

    const SQL_SYNTAX_WORDS: &[&str] = &[
        "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "ON", "CONFLICT", "DO", "UPDATE",
        "SET", "EXCLUDED", "AS", "NOW", "text", "uuid",
    ];

    let rbac_queries = [
        (
            "SQL_LIST_CUSTOM_DOCPERMS_BY_PARENT",
            SQL_LIST_CUSTOM_DOCPERMS_BY_PARENT,
        ),
        ("SQL_LIST_CUSTOM_DOCPERMS_ALL", SQL_LIST_CUSTOM_DOCPERMS_ALL),
        ("SQL_UPSERT_CUSTOM_DOCPERM", SQL_UPSERT_CUSTOM_DOCPERM),
        ("SQL_GET_MODULE_PROFILE", SQL_GET_MODULE_PROFILE),
        ("SQL_UPSERT_MODULE_PROFILE", SQL_UPSERT_MODULE_PROFILE),
        ("SQL_LIST_USER_PERMISSIONS", SQL_LIST_USER_PERMISSIONS),
        ("SQL_UPSERT_USER_PERMISSION", SQL_UPSERT_USER_PERMISSION),
        (
            "SQL_LIST_AUTHORIZATION_RULES_BY_DOCTYPE",
            SQL_LIST_AUTHORIZATION_RULES_BY_DOCTYPE,
        ),
        (
            "SQL_LIST_AUTHORIZATION_RULES_ALL",
            SQL_LIST_AUTHORIZATION_RULES_ALL,
        ),
        (
            "SQL_UPSERT_AUTHORIZATION_RULE",
            SQL_UPSERT_AUTHORIZATION_RULE,
        ),
    ];

    for (name, sql) in rbac_queries {
        let unquoted = collect_unquoted_sql_words(sql);
        let leaked_identifiers: Vec<&str> = unquoted
            .iter()
            .map(String::as_str)
            .filter(|w| !SQL_SYNTAX_WORDS.contains(w))
            .collect();
        assert!(
            leaked_identifiers.is_empty(),
            "{name} has unquoted identifier(s): {leaked_identifiers:?} in SQL: {sql}"
        );
    }

    for (name, sql) in [
        (
            "SQL_LIST_CUSTOM_DOCPERMS_BY_PARENT",
            SQL_LIST_CUSTOM_DOCPERMS_BY_PARENT,
        ),
        ("SQL_LIST_CUSTOM_DOCPERMS_ALL", SQL_LIST_CUSTOM_DOCPERMS_ALL),
        ("SQL_UPSERT_CUSTOM_DOCPERM", SQL_UPSERT_CUSTOM_DOCPERM),
    ] {
        for quoted_ident in [
            "\"sys_rbac_custom_docperm\"",
            "\"create\"",
            "\"select\"",
            "\"read\"",
            "\"write\"",
            "\"delete\"",
            "\"role\"",
            "\"parent\"",
            "\"permlevel\"",
            "\"if_owner\"",
        ] {
            assert!(
                sql.contains(quoted_ident),
                "{name} must quote {quoted_ident}: {sql}"
            );
        }
    }
}
