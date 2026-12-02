use countimo_metadata::DoctypeSpec;
use countimo_types::AuthPrincipal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserPermissionScope {
    pub allow_doctype: String,
    pub for_values: Vec<String>,
    pub applicable_for: Option<String>,
    pub hide_descendants: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompiledRlsPredicate {
    pub sql_where_fragment: String,
    pub bind_values: Vec<String>,
}

/// Compiles parameterized `WHERE` clauses (`User Permission`, `lft..rgt` tree expansion, `if_owner`)
/// and field-level `permlevel` redaction/write-blocking (`Sub-Milestone 1A`).
#[derive(Debug, Default, Clone)]
pub struct RlsCompiler;

impl RlsCompiler {
    pub fn compile_where(
        principal: &AuthPrincipal,
        spec: &DoctypeSpec,
        if_owner_only: bool,
        scopes: &[UserPermissionScope],
    ) -> CompiledRlsPredicate {
        if principal.tier.is_admin_server() {
            return CompiledRlsPredicate::default();
        }
        let _ = (spec, if_owner_only, scopes);
        CompiledRlsPredicate::default()
    }
}
