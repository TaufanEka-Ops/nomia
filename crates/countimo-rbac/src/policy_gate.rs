use countimo_metadata::{DocPermSpec, DoctypeSpec, EntityKind};
use countimo_types::{AiMode, AuthPrincipal, PermissionAction, UserTier};
use rust_decimal::Decimal;

use crate::RbacError;
use crate::store::{AuthorizationRuleRecord, CustomDocPermRecord, ModuleProfileRecord};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyDecision {
    pub allowed: bool,
    pub if_owner_only: bool,
    pub max_readable_permlevel: u32,
    pub max_writable_permlevel: u32,
    pub bypass_rls: bool,
}

/// 4-layer RBAC policy evaluator (`Module Profile`, `DocPerm`/`Custom DocPerm`, `User Permission`, `Authorization Rule`).
#[derive(Debug, Default, Clone)]
pub struct PolicyGate;

/// Operational roles allowed to access child-table rows that inherit permission from their parent.
const CHILD_TABLE_OPERATIONAL_ROLES: &[&str] = &[
    "System Manager",
    "Administrator",
    "Accounts Manager",
    "Accounts User",
    "Sales Manager",
    "Sales User",
    "Sales Master Manager",
    "Purchase Manager",
    "Purchase User",
    "Purchase Master Manager",
    "Stock Manager",
    "Stock User",
    "Manufacturing Manager",
    "Manufacturing User",
    "Projects Manager",
    "Projects User",
    "HR Manager",
    "HR User",
    "Pajak Admin",
    "Pajak User",
    "Quality Manager",
    "Item Manager",
    "Delivery Manager",
    "Delivery User",
    "Maintenance Manager",
    "Maintenance User",
    "Fleet Manager",
];

fn is_read_like_action(action: PermissionAction) -> bool {
    matches!(
        action,
        PermissionAction::Read
            | PermissionAction::Report
            | PermissionAction::Export
            | PermissionAction::Print
            | PermissionAction::Select
    )
}

fn perm_grants_action(perm: &DocPermSpec, action: PermissionAction) -> bool {
    match action {
        PermissionAction::Read => perm.read,
        PermissionAction::Write => perm.write,
        PermissionAction::Create => perm.create,
        PermissionAction::Delete => perm.delete,
        PermissionAction::Submit => perm.submit,
        PermissionAction::Cancel => perm.cancel,
        PermissionAction::Amend => perm.amend,
        PermissionAction::Report => perm.report,
        PermissionAction::Export => perm.export,
        PermissionAction::Import => perm.import,
        PermissionAction::Print => perm.print,
        PermissionAction::Email => perm.email,
        PermissionAction::Select => perm.select,
        PermissionAction::Share => perm.share,
    }
}

impl PolicyGate {
    /// Tier 0 governance guard: Tier 1–4 unconditionally receive `403 Forbidden`,
    /// even if they hold the `System Manager` role.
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
        Self::evaluate_doctype_with_context(principal, spec, action, &[], None)
    }

    pub fn evaluate_doctype_with_context(
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        action: PermissionAction,
        custom_docperms: &[CustomDocPermRecord],
        module_profile: Option<&ModuleProfileRecord>,
    ) -> Result<PolicyDecision, RbacError> {
        // Decision 2A: Tier 0 acts as full super-user bypassing DocPerm & User Permission across all 826 DocTypes.
        if principal.tier.is_admin_server() {
            return Ok(PolicyDecision {
                allowed: true,
                if_owner_only: false,
                max_readable_permlevel: u32::MAX,
                max_writable_permlevel: u32::MAX,
                bypass_rls: true,
            });
        }

        // Layer 1: Module Profile check
        if let Some(mp) = module_profile
            && mp
                .blocked_modules
                .iter()
                .any(|m| m.eq_ignore_ascii_case(&spec.module))
        {
            return Ok(PolicyDecision {
                allowed: false,
                if_owner_only: true,
                max_readable_permlevel: 0,
                max_writable_permlevel: 0,
                bypass_rls: false,
            });
        }

        // Layer 2: Custom DocPerm completely overrides default DocPerm for a DocType when present (Decision 2C)
        let matching_custom: Vec<&DocPermSpec> = custom_docperms
            .iter()
            .filter(|c| c.parent == spec.name)
            .map(|c| &c.perm)
            .collect();

        let effective_perms: Vec<&DocPermSpec> = if !matching_custom.is_empty() {
            matching_custom
        } else {
            spec.permissions.iter().collect()
        };

        // Child tables normally carry no DocPerm of their own; their rows inherit access from
        // the parent document. Allow operational roles full access and keep Auditor read-only.
        if effective_perms.is_empty() && spec.kind == EntityKind::ChildTable {
            let is_auditor = principal.tier == UserTier::Tier4Auditor
                || principal.roles.iter().any(|r| r == "Auditor");
            let has_operational_role = principal.roles.iter().any(|r| {
                CHILD_TABLE_OPERATIONAL_ROLES
                    .iter()
                    .any(|allowed| *allowed == r)
            });
            let allowed = if principal.tier == UserTier::Tier4Auditor {
                is_read_like_action(action)
            } else if is_read_like_action(action) {
                has_operational_role || is_auditor
            } else {
                has_operational_role
            };
            return Ok(PolicyDecision {
                allowed,
                if_owner_only: false,
                max_readable_permlevel: 0,
                max_writable_permlevel: 0,
                bypass_rls: false,
            });
        }

        let mut any_non_owner_grant = false;
        let mut any_owner_grant = false;
        let mut max_readable_permlevel = 0u32;
        let mut max_writable_permlevel = 0u32;

        for perm in effective_perms {
            if !principal.roles.iter().any(|r| r == &perm.role) {
                continue;
            }
            if perm.read && perm.permlevel > max_readable_permlevel {
                max_readable_permlevel = perm.permlevel;
            }
            if (perm.write || perm.create) && perm.permlevel > max_writable_permlevel {
                max_writable_permlevel = perm.permlevel;
            }
            if perm.permlevel == 0 && perm_grants_action(perm, action) {
                if perm.if_owner {
                    any_owner_grant = true;
                } else {
                    any_non_owner_grant = true;
                }
            }
        }

        let allowed = any_non_owner_grant || any_owner_grant;
        let if_owner_only = allowed && !any_non_owner_grant && any_owner_grant;

        Ok(PolicyDecision {
            allowed,
            if_owner_only,
            max_readable_permlevel,
            max_writable_permlevel,
            bypass_rls: false,
        })
    }

    pub fn enforce_doctype(
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        action: PermissionAction,
        custom_docperms: &[CustomDocPermRecord],
        module_profile: Option<&ModuleProfileRecord>,
    ) -> Result<PolicyDecision, RbacError> {
        if !principal.tier.is_admin_server()
            && let Some(mp) = module_profile
            && mp
                .blocked_modules
                .iter()
                .any(|m| m.eq_ignore_ascii_case(&spec.module))
        {
            return Err(RbacError::Forbidden(format!(
                "modul '{}' diblokir oleh Module Profile '{}'",
                spec.module, mp.module_profile_name
            )));
        }

        let decision = Self::evaluate_doctype_with_context(
            principal,
            spec,
            action,
            custom_docperms,
            module_profile,
        )?;
        if !decision.allowed {
            return Err(RbacError::Forbidden(format!(
                "peran akun tidak memiliki izin '{action:?}' pada DocType '{}'",
                spec.name
            )));
        }
        Ok(decision)
    }

    /// Layer 4A: Evaluates `Authorization Rule` thresholds (Grand Total / Discount).
    pub fn check_authorization_rules(
        principal: &AuthPrincipal,
        doctype: &str,
        company: Option<&str>,
        grand_total: Option<Decimal>,
        discount_pct: Option<Decimal>,
        rules: &[AuthorizationRuleRecord],
    ) -> Result<(), RbacError> {
        if principal.tier.is_admin_server() {
            return Ok(());
        }
        for rule in rules {
            if rule.transaction != doctype {
                continue;
            }
            if let (Some(rc), Some(dc)) = (rule.company.as_deref(), company)
                && !rc.is_empty()
                && rc != dc
            {
                continue;
            }
            if let Some(ref sys_role) = rule.system_role
                && !sys_role.is_empty()
                && !principal.roles.iter().any(|r| r == sys_role)
            {
                continue;
            }
            if let Some(ref sys_user) = rule.system_user
                && !sys_user.is_empty()
                && sys_user != &principal.user_id
                && sys_user != &principal.username
            {
                continue;
            }

            let actual = match rule.based_on.as_str() {
                "Grand Total" => grand_total,
                "Average Discount"
                | "Customerwise Discount"
                | "Itemwise Discount"
                | "Item Group wise Discount" => discount_pct,
                _ => None,
            };

            if let Some(val) = actual
                && val > rule.value
            {
                let has_approver_role = rule
                    .approving_role
                    .as_deref()
                    .is_some_and(|ar| principal.roles.iter().any(|r| r == ar));
                let is_approving_user = rule
                    .approving_user
                    .as_deref()
                    .is_some_and(|au| au == principal.user_id || au == principal.username);
                if !has_approver_role && !is_approving_user {
                    return Err(RbacError::Forbidden(format!(
                        "nilai {} ({val}) melebihi batas Authorization Rule ({}) untuk {}; memerlukan persetujuan '{}'",
                        rule.based_on,
                        rule.value,
                        doctype,
                        rule.approving_role
                            .as_deref()
                            .or(rule.approving_user.as_deref())
                            .unwrap_or("Approver")
                    )));
                }
            }
        }
        Ok(())
    }

    /// Layer 4B: Evaluates per-account `sys_ai_account_policy`.
    pub fn check_ai_policy(
        principal: &AuthPrincipal,
        tool_name: &str,
        is_mutating: bool,
        is_submit: bool,
        monetary_amount: Option<Decimal>,
    ) -> Result<(), RbacError> {
        let policy = &principal.ai_policy;
        if !policy.ai_enabled || policy.ai_mode == AiMode::Disabled {
            return Err(RbacError::Forbidden(
                "akses AI Agent dinonaktifkan untuk akun ini".to_owned(),
            ));
        }
        if policy.blocked_tools.iter().any(|t| t == tool_name) {
            return Err(RbacError::Forbidden(format!(
                "alat AI '{tool_name}' diblokir oleh kebijakan Admin Server"
            )));
        }
        match policy.ai_mode {
            AiMode::Disabled => unreachable!(),
            AiMode::ReadOnly if is_mutating || is_submit => {
                return Err(RbacError::Forbidden(
                    "kebijakan AI akun berstatus read_only (semua mutasi ditolak)".to_owned(),
                ));
            }
            AiMode::DraftOnly if is_submit => {
                return Err(RbacError::Forbidden(
                    "kebijakan AI akun berstatus draft_only (Submit ditolak server)".to_owned(),
                ));
            }
            _ => {}
        }
        if let Some(amount) = monetary_amount
            && !principal.tier.is_admin_server()
            && policy.max_transaction_amount_ai > Decimal::ZERO
            && amount > policy.max_transaction_amount_ai
        {
            return Err(RbacError::Forbidden(format!(
                "nominal transaksi AI ({amount}) melebihi batas kebijakan akun ({})",
                policy.max_transaction_amount_ai
            )));
        }
        Ok(())
    }
}
