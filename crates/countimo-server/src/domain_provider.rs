use std::sync::Arc;

use countimo_agent_core::{BoxFuture, DomainProvider, StubDomainProvider};
use countimo_metadata::MetadataRegistry;
use countimo_types::{AuthPrincipal, CountimoError};
use serde_json::{Value, json};

/// Sub-Milestone 1C slot: Server-side `DomainProvider` adapter wiring for Phase 2/3 Flow Tools.
pub fn default_domain_provider() -> StubDomainProvider {
    StubDomainProvider
}

/// Phase 1 server `DomainProvider` adapter serving structured metadata & FTS catalog
/// over `MetadataRegistry` for the 5 Phase 2/3 domain Flow Tools.
pub struct ServerDomainProvider {
    registry: Arc<MetadataRegistry>,
}

impl ServerDomainProvider {
    pub fn new(registry: Arc<MetadataRegistry>) -> Self {
        Self { registry }
    }
}

pub fn server_domain_provider(registry: Arc<MetadataRegistry>) -> Arc<dyn DomainProvider> {
    Arc::new(ServerDomainProvider::new(registry))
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
        _principal: &'a AuthPrincipal,
        method: &'a str,
        _args: Value,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            Err(CountimoError::ValidationFailed(format!(
                "aksi domain '{method}' dijadwalkan aktif penuh pada Fase 2/3 (DomainProvider seam)"
            )))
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
        _principal: &'a AuthPrincipal,
        report_name: &'a str,
        _filters: Value,
        _limit: usize,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            Err(CountimoError::ValidationFailed(format!(
                "laporan '{report_name}' dijadwalkan aktif penuh pada Fase 2/3 (DomainProvider seam)"
            )))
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
