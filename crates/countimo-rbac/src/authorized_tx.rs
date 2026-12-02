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

        sqlx::query("SET LOCAL ROLE countimo_app")
            .execute(&mut *tx)
            .await
            .map_err(|err| RbacError::Storage(err.to_string()))?;

        sqlx::query("SELECT set_config('countimo.allowed_companies', $1, true)")
            .bind(companies)
            .execute(&mut *tx)
            .await
            .map_err(|err| RbacError::Storage(err.to_string()))?;

        sqlx::query("SELECT set_config('countimo.bypass_rls', $1, true)")
            .bind(bypass)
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
