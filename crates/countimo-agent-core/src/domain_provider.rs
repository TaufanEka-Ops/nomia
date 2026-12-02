use std::future::Future;
use std::pin::Pin;

use countimo_types::{AuthPrincipal, CountimoError};
use serde_json::Value;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, CountimoError>> + Send + 'a>>;

/// Extension seam for the 5 Phase 2/3 Domain Flow Tools (`panggil_aksi_domain`,
/// `deskripsi_aksi_domain`, `cari_aksi_domain`, `jalankan_laporan`, `cari_basis_pengetahuan`).
pub trait DomainProvider: Send + Sync {
    fn call_domain_action<'a>(
        &'a self,
        principal: &'a AuthPrincipal,
        method: &'a str,
        args: Value,
    ) -> BoxFuture<'a, Value>;

    fn describe_domain_action<'a>(
        &'a self,
        principal: &'a AuthPrincipal,
        target: &'a str,
        doctype: Option<&'a str>,
    ) -> BoxFuture<'a, Value>;

    fn find_domain_actions<'a>(
        &'a self,
        principal: &'a AuthPrincipal,
        query: &'a str,
    ) -> BoxFuture<'a, Value>;

    fn run_domain_report<'a>(
        &'a self,
        principal: &'a AuthPrincipal,
        report_name: &'a str,
        filters: Value,
        limit: usize,
    ) -> BoxFuture<'a, Value>;

    fn search_knowledge<'a>(
        &'a self,
        principal: &'a AuthPrincipal,
        query: &'a str,
    ) -> BoxFuture<'a, Value>;
}

/// Default Phase 1 stub implementation returning honest Phase 2/3 capability boundaries.
#[derive(Debug, Default, Clone, Copy)]
pub struct StubDomainProvider;

impl DomainProvider for StubDomainProvider {
    fn call_domain_action<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        method: &'a str,
        _args: Value,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            Err(CountimoError::ValidationFailed(format!(
                "aksi domain '{method}' dijadwalkan pada Fase 2/3"
            )))
        })
    }

    fn describe_domain_action<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        target: &'a str,
        _doctype: Option<&'a str>,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            Ok(serde_json::json!({
                "target": target,
                "status": "phase_2_3_stub",
                "parameters": []
            }))
        })
    }

    fn find_domain_actions<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        _query: &'a str,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            Ok(serde_json::json!({
                "actions": [],
                "status": "phase_2_3_stub"
            }))
        })
    }

    fn run_domain_report<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        report_name: &'a str,
        _filters: Value,
        _limit: usize,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            Err(CountimoError::ValidationFailed(format!(
                "laporan '{report_name}' dijadwalkan pada Fase 2/3"
            )))
        })
    }

    fn search_knowledge<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        _query: &'a str,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            Ok(serde_json::json!({
                "matches": [],
                "status": "phase_1_metadata_fts_stub"
            }))
        })
    }
}
