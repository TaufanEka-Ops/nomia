use countimo_types::AuthPrincipal;
use sqlx::{PgPool, Postgres, Transaction};

use crate::RbacError;

/// Scoped PostgreSQL transaction enforcing `SET LOCAL ROLE countimo_app` and RLS session GUCs
/// (`countimo.allowed_companies`, `countimo.bypass_rls`) per Decision 2B.
pub struct AuthorizedTx<'a> {
    tx: Transaction<'a, Postgres>,
}

impl<'a> AuthorizedTx<'a> {
    pub async fn begin(pool: &'a PgPool, principal: &AuthPrincipal) -> Result<Self, RbacError> {
        let mut tx = pool
            .begin()
            .await
            .map_err(|err| RbacError::Storage(err.to_string()))?;

        let bypass = if principal.tier.is_admin_server() {
            "on"
        } else {
            "off"
        };
        let companies = principal.allowed_companies.join(",");
        let companies_json = serde_json::to_string(&principal.allowed_companies)
            .map_err(|err| RbacError::Storage(err.to_string()))?;
        let default_company = principal
            .allowed_companies
            .first()
            .cloned()
            .unwrap_or_default();

        sqlx::query("SET LOCAL ROLE countimo_app")
            .execute(&mut *tx)
            .await
            .map_err(|err| RbacError::Storage(err.to_string()))?;

        sqlx::query(
            "SELECT set_config('countimo.allowed_companies', $1, true), \
                    set_config('countimo.allowed_companies_json', $2, true), \
                    set_config('countimo.default_company', $3, true), \
                    set_config('countimo.bypass_rls', $4, true)",
        )
        .bind(companies)
        .bind(companies_json)
        .bind(default_company)
        .bind(bypass)
        .execute(&mut *tx)
        .await
        .map_err(|err| RbacError::Storage(err.to_string()))?;

        Ok(Self { tx })
    }

    /// Opens a company-scoped transaction for background workers: `countimo_app`, a single
    /// allowed company, and `bypass_rls = 'off'` (ADR-0001 / ADR-0005). Never call this for
    /// interactive Tier 0 requests; use [`AuthorizedTx::begin`] with the principal instead.
    pub async fn begin_company_scoped(pool: &'a PgPool, company: &str) -> Result<Self, RbacError> {
        let mut tx = pool
            .begin()
            .await
            .map_err(|err| RbacError::Storage(err.to_string()))?;

        sqlx::query("SET LOCAL ROLE countimo_app")
            .execute(&mut *tx)
            .await
            .map_err(|err| RbacError::Storage(err.to_string()))?;
        let companies_json =
            serde_json::to_string(&[company]).map_err(|err| RbacError::Storage(err.to_string()))?;
        sqlx::query(
            "SELECT set_config('countimo.allowed_companies', $1, true), \
                    set_config('countimo.allowed_companies_json', $2, true), \
                    set_config('countimo.default_company', $1, true), \
                    set_config('countimo.bypass_rls', 'off', true)",
        )
        .bind(company)
        .bind(companies_json)
        .execute(&mut *tx)
        .await
        .map_err(|err| RbacError::Storage(err.to_string()))?;

        Ok(Self { tx })
    }

    pub fn tx_mut(&mut self) -> &mut Transaction<'a, Postgres> {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), RbacError> {
        self.tx
            .commit()
            .await
            .map_err(|err| RbacError::Storage(err.to_string()))
    }
}
