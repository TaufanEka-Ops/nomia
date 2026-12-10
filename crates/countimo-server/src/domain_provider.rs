use std::sync::Arc;

use countimo_agent_core::{BoxFuture, DomainProvider, StubDomainProvider};
use countimo_metadata::MetadataRegistry;
use countimo_types::{AuthPrincipal, CountimoError};
use sqlx::PgPool;

use crate::AppState;
use crate::mappers_routes::{self, MapperRequest};
use crate::reports_routes::{self, RunReportRequest};
use serde_json::{Value, json};

/// Sub-Milestone 1C slot: Server-side `DomainProvider` adapter wiring for Phase 2/3 Flow Tools.
pub fn default_domain_provider() -> StubDomainProvider {
    StubDomainProvider
}

/// Phase 1 server `DomainProvider` adapter serving structured metadata & FTS catalog
/// over `MetadataRegistry` for the 5 Phase 2/3 domain Flow Tools.
pub struct ServerDomainProvider {
    registry: Arc<MetadataRegistry>,
    pool: PgPool,
}

impl ServerDomainProvider {
    pub fn new(registry: Arc<MetadataRegistry>, pool: PgPool) -> Self {
        Self { registry, pool }
    }
}

pub fn server_domain_provider(
    registry: Arc<MetadataRegistry>,
    pool: PgPool,
) -> Arc<dyn DomainProvider> {
    Arc::new(ServerDomainProvider::new(registry, pool))
}

const PHASE2_DOMAIN_ACTIONS: &[(&str, &str, &str, &str)] = &[
    (
        "make_sales_invoice_from_sales_order",
        "Sales Order",
        "Sales Invoice",
        "Petakan Pesanan Penjualan menjadi draf Faktur Penjualan (Fase 2).",
    ),
    (
        "make_delivery_note_from_sales_order",
        "Sales Order",
        "Delivery Note",
        "Petakan Pesanan Penjualan menjadi draf Surat Jalan (Fase 2).",
    ),
    (
        "make_purchase_receipt_from_purchase_order",
        "Purchase Order",
        "Purchase Receipt",
        "Petakan Pesanan Pembelian menjadi draf Penerimaan Barang (Fase 2).",
    ),
    (
        "make_work_order_from_bom",
        "BOM",
        "Work Order",
        "Petakan Bill of Materials menjadi draf Perintah Kerja produksi (Fase 2).",
    ),
    (
        "export_coretax_xml_batch",
        "Sales Invoice",
        "Tax Invoice",
        "Ekspor batch faktur pajak XML CoreTax DJP (Fase 2/3).",
    ),
];

impl DomainProvider for ServerDomainProvider {
    fn call_domain_action<'a>(
        &'a self,
        principal: &'a AuthPrincipal,
        method: &'a str,
        args: Value,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            if method == "export_coretax_xml_batch" {
                return Err(CountimoError::ValidationFailed(
                    "export CoreTax adalah final action; wajib konfirmasi penuh".to_owned(),
                ));
            }
            let company = args
                .get("company")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| principal.allowed_companies.first().cloned())
                .ok_or_else(|| CountimoError::ValidationFailed("company wajib diisi".to_owned()))?;
            let source_name = args
                .get("source_name")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    CountimoError::ValidationFailed("source_name wajib diisi".to_owned())
                })?;
            let body = MapperRequest {
                company,
                source_name: source_name.to_owned(),
            };
            let state = AppState::new(self.pool.clone(), self.registry.clone());
            mappers_routes::map_document(&state, principal, method, &body)
                .await
                .map_err(|err| CountimoError::ValidationFailed(err.to_string()))
        })
    }

    fn describe_domain_action<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        target: &'a str,
        doctype: Option<&'a str>,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let needle = target.to_ascii_lowercase();
            let found = PHASE2_DOMAIN_ACTIONS.iter().find(|(m, src, dst, _)| {
                m.to_ascii_lowercase() == needle
                    || doctype
                        .is_some_and(|d| src.eq_ignore_ascii_case(d) || dst.eq_ignore_ascii_case(d))
            });
            if let Some((method, src, dst, desc)) = found {
                Ok(json!({
                    "method": method,
                    "source_doctype": src,
                    "target_doctype": dst,
                    "description_id": desc,
                    "requires_confirmation": true,
                    "risk": if *method == "export_coretax_xml_batch" { "final_action" } else { "draft_mapper" },
                    "status": "phase_2_3_capability_metadata",
                    "parameters": [
                        { "name": "source_name", "type": "string", "required": true },
                        { "name": "posting_date", "type": "date", "required": false }
                    ]
                }))
            } else {
                Ok(json!({
                    "target": target,
                    "doctype": doctype,
                    "status": "phase_2_3_capability_metadata",
                    "parameters": []
                }))
            }
        })
    }

    fn find_domain_actions<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        query: &'a str,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let q = query.trim().to_ascii_lowercase();
            let actions: Vec<Value> = PHASE2_DOMAIN_ACTIONS
                .iter()
                .filter(|(m, src, dst, desc)| {
                    q.is_empty()
                        || m.to_ascii_lowercase().contains(&q)
                        || src.to_ascii_lowercase().contains(&q)
                        || dst.to_ascii_lowercase().contains(&q)
                        || desc.to_ascii_lowercase().contains(&q)
                })
                .map(|(m, src, dst, desc)| {
                    json!({
                        "method": m,
                        "source_doctype": src,
                        "target_doctype": dst,
                        "description_id": desc,
                        "requires_confirmation": true,
                        "risk": if *m == "export_coretax_xml_batch" { "final_action" } else { "draft_mapper" },
                        "phase1_live": *m != "export_coretax_xml_batch"
                    })
                })
                .collect();

            Ok(json!({
                "actions": actions,
                "status": "phase_2_3_capability_metadata"
            }))
        })
    }

    fn run_domain_report<'a>(
        &'a self,
        principal: &'a AuthPrincipal,
        report_name: &'a str,
        filters: Value,
        _limit: usize,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let company = filters
                .get("company")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| principal.allowed_companies.first().cloned())
                .ok_or_else(|| CountimoError::ValidationFailed("company wajib diisi".to_owned()))?;
            let date = |key: &str| {
                filters
                    .get(key)
                    .and_then(Value::as_str)
                    .and_then(|raw| chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok())
            };
            let request = RunReportRequest {
                company,
                from_date: date("from_date"),
                to_date: date("to_date"),
            };
            let state = AppState::new(self.pool.clone(), self.registry.clone());
            let result = match report_name {
                "trial_balance" => reports_routes::trial_balance(&state, principal, &request).await,
                "general_ledger" => {
                    reports_routes::general_ledger(&state, principal, &request).await
                }
                "profit_and_loss" => {
                    reports_routes::profit_and_loss(&state, principal, &request).await
                }
                "balance_sheet" => reports_routes::balance_sheet(&state, principal, &request).await,
                "cash_flow" => reports_routes::cash_flow(&state, principal, &request).await,
                "accounts_aging" => {
                    reports_routes::accounts_aging(&state, principal, &request).await
                }
                other => Err(crate::ServerError::Validation(format!(
                    "laporan '{other}' tidak dikenal"
                ))),
            };
            result.map_err(|err| CountimoError::ValidationFailed(err.to_string()))
        })
    }

    fn search_knowledge<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        query: &'a str,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let q = query.trim().to_ascii_lowercase();
            let mut matches = Vec::new();
            for term in &self.registry.glossary_file().terms {
                if q.is_empty()
                    || term.label_id.to_ascii_lowercase().contains(&q)
                    || term.istilah_en.to_ascii_lowercase().contains(&q)
                    || term.hint_awam.to_ascii_lowercase().contains(&q)
                {
                    matches.push(json!({
                        "kind": "glossary",
                        "key": term.glossary_key,
                        "title": term.label_id,
                        "snippet": term.hint_awam,
                        "citation": format!("glossary:{}", term.glossary_key)
                    }));
                    if matches.len() >= 15 {
                        break;
                    }
                }
            }
            Ok(json!({
                "matches": matches,
                "status": "phase_1_metadata_fts"
            }))
        })
    }
}
