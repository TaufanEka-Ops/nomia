use std::collections::BTreeMap;
use std::str::FromStr;

use chrono::Utc;
use countimo_metadata::DoctypeSpec;
use countimo_rbac::{
    AuditLogEntry, AuthStore, CustomDocPermRecord, ModuleProfileRecord, PolicyDecision, PolicyGate,
    RlsCompiler, UserPermissionScope,
};
use countimo_types::{AuthPrincipal, PermissionAction};
use rust_decimal::Decimal;
use serde_json::{Map, Value};
use sqlx::{PgConnection, Postgres, QueryBuilder, Transaction};
use uuid::Uuid;

use crate::AppState;
use crate::error::ServerError;

/// Loads the principal's `ModuleProfileRecord` (if configured) and all `CustomDocPermRecord`s
/// for `spec.name` from the authoritative `sys_rbac_*` tables via `state.auth_store`.
pub async fn load_policy_context(
    state: &AppState,
    principal: &AuthPrincipal,
    doctype_name: &str,
) -> Result<(Option<ModuleProfileRecord>, Vec<CustomDocPermRecord>), ServerError> {
    if principal.tier.is_admin_server() {
        return Ok((None, Vec::new()));
    }
    let module_profile = match principal
        .module_profile
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(mp_name) => state.auth_store.get_module_profile(mp_name).await?,
        None => None,
    };
    let custom_docperms = state
        .auth_store
        .list_custom_docperms(Some(doctype_name))
        .await?;
    Ok((module_profile, custom_docperms))
}

/// Evaluates RBAC without throwing `Forbidden` (for manifest/UI projection filtering).
pub async fn evaluate_doctype_decision(
    state: &AppState,
    principal: &AuthPrincipal,
    spec: &DoctypeSpec,
    action: PermissionAction,
) -> Result<PolicyDecision, ServerError> {
    let (mp, custom) = load_policy_context(state, principal, &spec.name).await?;
    Ok(PolicyGate::evaluate_doctype_with_context(
        principal,
        spec,
        action,
        &custom,
        mp.as_ref(),
    )?)
}

/// Enforces `Module Profile` + `DocPerm`/`Custom DocPerm` via `PolicyGate`, returning `403` on denial.
pub async fn authorize_doctype_action(
    state: &AppState,
    principal: &AuthPrincipal,
    spec: &DoctypeSpec,
    action: PermissionAction,
) -> Result<PolicyDecision, ServerError> {
    let (mp, custom) = load_policy_context(state, principal, &spec.name).await?;
    Ok(PolicyGate::enforce_doctype(
        principal,
        spec,
        action,
        &custom,
        mp.as_ref(),
    )?)
}

/// Loads `User Permission` scopes for `principal` from `sys_rbac_user_permission`.
pub async fn load_user_permission_scopes(
    state: &AppState,
    principal: &AuthPrincipal,
) -> Result<Vec<UserPermissionScope>, ServerError> {
    if principal.tier.is_admin_server() {
        return Ok(Vec::new());
    }
    let rows = state
        .auth_store
        .list_user_permissions(&principal.user_id)
        .await?;
    let mut grouped: BTreeMap<(String, Option<String>, bool), Vec<String>> = BTreeMap::new();
    for row in rows {
        let applicable_for = row
            .applicable_for
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        grouped
            .entry((row.allow_doctype, applicable_for, row.hide_descendants))
            .or_default()
            .push(row.for_value);
    }
    Ok(grouped
        .into_iter()
        .map(
            |((allow_doctype, applicable_for, hide_descendants), for_values)| UserPermissionScope {
                allow_doctype,
                for_values,
                applicable_for,
                hide_descendants,
            },
        )
        .collect())
}

fn parse_decimal_opt(val: Option<&Value>) -> Option<Decimal> {
    match val? {
        Value::Number(n) => Decimal::from_str(&n.to_string()).ok(),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Decimal::from_str(t).ok()
            }
        }
        _ => None,
    }
}

/// Extracts `(company, grand_total, discount_pct)` from `payload`, falling back to `existing_doc`.
pub fn extract_authorization_metrics(
    payload: &Map<String, Value>,
    existing_doc: Option<&Map<String, Value>>,
) -> (Option<String>, Option<Decimal>, Option<Decimal>) {
    let lookup = |field: &str| -> Option<&Value> {
        payload.get(field).filter(|v| !v.is_null()).or_else(|| {
            existing_doc
                .and_then(|d| d.get(field))
                .filter(|v| !v.is_null())
        })
    };

    let company = lookup("company")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let grand_total = [
        "grand_total",
        "base_grand_total",
        "total",
        "net_total",
        "paid_amount",
        "total_amount",
    ]
    .iter()
    .find_map(|f| parse_decimal_opt(lookup(f)));

    let discount_pct = ["additional_discount_percentage", "discount_percentage"]
        .iter()
        .find_map(|f| parse_decimal_opt(lookup(f)));

    (company, grand_total, discount_pct)
}

/// Enforces Layer 4A `sys_rbac_authorization_rule` thresholds for `Create`, `Write`, `Delete`,
/// `Submit`, and `Cancel` transactions.
pub async fn enforce_authorization_rules(
    state: &AppState,
    principal: &AuthPrincipal,
    spec: &DoctypeSpec,
    payload: &Map<String, Value>,
    existing_doc: Option<&Map<String, Value>>,
) -> Result<(), ServerError> {
    if principal.tier.is_admin_server() {
        return Ok(());
    }
    let rules = state
        .auth_store
        .list_authorization_rules(Some(&spec.name))
        .await?;
    if rules.is_empty() {
        return Ok(());
    }
    let (company, grand_total, discount_pct) = extract_authorization_metrics(payload, existing_doc);
    PolicyGate::check_authorization_rules(
        principal,
        &spec.name,
        company.as_deref(),
        grand_total,
        discount_pct,
        &rules,
    )?;
    Ok(())
}

/// Verifies inside an active `AuthorizedTx` that `doc_name` satisfies `if_owner_only` +
/// `UserPermissionScope` (`RlsCompiler`), preventing horizontal same-company IDOR on
/// single-document `GET`, `POST`, `PUT`, `DELETE`, `Submit`, `Cancel`, and tree operations.
pub async fn verify_row_rls_access(
    tx: &mut Transaction<'_, Postgres>,
    principal: &AuthPrincipal,
    spec: &DoctypeSpec,
    doc_name: &str,
    if_owner_only: bool,
    scopes: &[UserPermissionScope],
    denied_msg: &str,
) -> Result<(), ServerError> {
    verify_row_rls_access_on(
        tx,
        principal,
        spec,
        doc_name,
        if_owner_only,
        scopes,
        denied_msg,
    )
    .await
}

/// Connection-level variant of [`verify_row_rls_access`] for callers already inside a transaction.
#[allow(clippy::too_many_arguments)]
pub async fn verify_row_rls_access_on(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    spec: &DoctypeSpec,
    doc_name: &str,
    if_owner_only: bool,
    scopes: &[UserPermissionScope],
    denied_msg: &str,
) -> Result<(), ServerError> {
    let clauses = RlsCompiler::compile_clauses(principal, spec, if_owner_only, scopes);
    if clauses.is_empty() {
        return Ok(());
    }
    let table = format!("doc_{}", spec.slug);
    let mut qb: QueryBuilder<'_, Postgres> =
        QueryBuilder::new(format!("SELECT 1 FROM \"{table}\" WHERE \"name\" = "));
    qb.push_bind(doc_name.to_owned());
    qb.push(" AND (");
    RlsCompiler::push_where_clauses(&mut qb, &clauses);
    qb.push(")");

    let allowed = qb.build().fetch_optional(&mut *conn).await?.is_some();
    if !allowed {
        return Err(ServerError::Forbidden(denied_msg.to_owned()));
    }
    Ok(())
}

/// Records an immutable ERP mutation event (`DOC_SUBMIT`, `DOC_CANCEL`, `DOC_DELETE`)
/// into `security_audit_log` (best-effort warn on storage failure after committed tx).
pub async fn record_erp_audit_event(
    state: &AppState,
    principal: &AuthPrincipal,
    event_type: &str,
    target_doctype: &str,
    target_name: &str,
) {
    let entry = AuditLogEntry {
        audit_id: Uuid::new_v4().to_string(),
        event_time: Utc::now(),
        event_type: event_type.to_owned(),
        actor_account_id: Some(principal.auth_account_id.clone()),
        actor_username: Some(principal.username.clone()),
        actor_tier: Some(principal.tier),
        target_doctype: Some(target_doctype.to_owned()),
        target_name: Some(target_name.to_owned()),
        remote_addr: None,
        success: true,
        reason: None,
        metadata: serde_json::json!({ "session_id": principal.session_id }),
    };
    if let Err(err) = state.auth_store.append_audit_log(entry).await {
        tracing::warn!(
            event_type,
            target_doctype,
            target_name,
            error = %err,
            "gagal mencatat audit log mutasi ERP"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extract_authorization_metrics_merges_payload_over_existing_doc() {
        let existing: Map<String, Value> = serde_json::from_value(json!({
            "company": "PT Lama",
            "grand_total": "15000000",
            "additional_discount_percentage": "5.5"
        }))
        .unwrap();
        let submit_only_payload: Map<String, Value> =
            serde_json::from_value(json!({ "docstatus": 1 })).unwrap();

        let (comp, gt, disc) = extract_authorization_metrics(&submit_only_payload, Some(&existing));
        assert_eq!(comp.as_deref(), Some("PT Lama"));
        assert_eq!(gt, Some(Decimal::from(15_000_000)));
        assert_eq!(disc, Some(Decimal::from_str("5.5").unwrap()));

        let override_payload: Map<String, Value> = serde_json::from_value(json!({
            "company": "PT Baru",
            "grand_total": 25000000
        }))
        .unwrap();
        let (comp2, gt2, disc2) = extract_authorization_metrics(&override_payload, Some(&existing));
        assert_eq!(comp2.as_deref(), Some("PT Baru"));
        assert_eq!(gt2, Some(Decimal::from(25_000_000)));
        assert_eq!(disc2, Some(Decimal::from_str("5.5").unwrap()));
    }
}
