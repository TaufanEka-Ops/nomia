use countimo_metadata::DoctypeSpec;
use countimo_types::{AuthPrincipal, PermissionAction};

use crate::RbacError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyDecision {
    pub allowed: bool,
    pub if_owner_only: bool,
    pub max_readable_permlevel: u32,
    pub max_writable_permlevel: u32,
    pub bypass_rls: bool,
}

/// 4-layer RBAC policy evaluator (`Module Profile`, `DocPerm`/`Custom DocPerm`, `User Permission`, `Authorization Rule`).
/// Expanded with full Custom DocPerm override & Authorization Rule evaluation in `Sub-Milestone 1A`.
#[derive(Debug, Default, Clone)]
pub struct PolicyGate;

impl PolicyGate {
    pub fn require_tier0(principal: &AuthPrincipal) -> Result<(), RbacError> {
        if !principal.tier.is_admin_server() {
            return Err(RbacError::Forbidden(
                "endpoint tata kelola server khusus untuk Admin Server (Tier 0)".to_owned(),
            ));
        }
        Ok(())
    }

    pub fn evaluate_doctype(
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        action: PermissionAction,
    ) -> Result<PolicyDecision, RbacError> {
        if principal.tier.is_admin_server() {
            return Ok(PolicyDecision {
                allowed: true,
                if_owner_only: false,
                max_readable_permlevel: u32::MAX,
                max_writable_permlevel: u32::MAX,
                bypass_rls: true,
            });
        }

        let _ = (spec, action);
        Ok(PolicyDecision {
            allowed: false,
            if_owner_only: true,
            max_readable_permlevel: 0,
            max_writable_permlevel: 0,
            bypass_rls: false,
        })
    }
}
