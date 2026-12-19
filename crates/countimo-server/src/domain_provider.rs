use std::sync::Arc;

use countimo_agent_core::{BoxFuture, DomainProvider, StubDomainProvider};
use countimo_metadata::MetadataRegistry;
use countimo_types::{AuthPrincipal, CountimoError};
use sqlx::PgPool;

use crate::AppState;
use crate::mappers_routes::{self, MAPPER_SPECS, MapperRequest, MapperSpec};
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

/// Capabilities that are catalogued but do not have a draft-mapper spec.
/// All mapper actions are derived from [`MAPPER_SPECS`] so the catalog and the
/// executor cannot drift apart.
const NON_MAPPER_DOMAIN_ACTIONS: &[(&str, &str, &str, &str)] = &[
    (
        "make_work_order_from_bom",
        "BOM",
        "Work Order",
        "Petakan Bill of Materials menjadi draf Perintah Kerja produksi (Fase 2).",
    ),
    (
        "make_work_orders_from_production_plan",
        "Production Plan",
        "Work Order",
        "Buat draf Perintah Kerja untuk setiap item Rencana Produksi (idempoten per item).",
    ),
    (
        "export_coretax_xml_batch",
        "Sales Invoice",
        "Tax Invoice",
        "Ekspor batch faktur pajak XML CoreTax DJP (Fase 2/3).",
    ),
    (
        "make_subcontracting_order_from_purchase_order",
        "Purchase Order",
        "Subcontracting Order",
        "Petakan Pesanan Pembelian maklon menjadi draf Perintah Subkontrak beserta kebutuhan bahan baku (Fase 3).",
    ),
    (
        "make_subcontracting_receipt_from_subcontracting_order",
        "Subcontracting Order",
        "Subcontracting Receipt",
        "Petakan Perintah Subkontrak menjadi draf Penerimaan Barang Maklon (Fase 3).",
    ),
    (
        "upsert_contact",
        "Contact",
        "Contact",
        "Buat atau perbarui kontak beserta email, telepon, dan tautan dokumen (Fase 3).",
    ),
    (
        "validate_lower_deduction_certificate",
        "Lower Deduction Certificate",
        "Lower Deduction Certificate",
        "Validasi sertifikat potongan pajak lebih rendah terhadap tanggal dan batas nilai (Fase 3).",
    ),
    (
        "create_import_supplier_invoice",
        "Import Supplier Invoice",
        "Import Supplier Invoice",
        "Buat konfigurasi impor faktur pemasok daerah (Fase 3).",
    ),
    (
        "bulk_update_documents",
        "Bulk Update",
        "Bulk Transaction Log Detail",
        "Perbarui massal dokumen dan catat log transaksi massal (Fase 3).",
    ),
    (
        "sync_edi_code_list",
        "Code List",
        "Common Code",
        "Impor dan sinkronkan daftar kode EDI beserta kode umumnya (Fase 3).",
    ),
    (
        "lookup_common_code",
        "Common Code",
        "Common Code",
        "Cari kode umum EDI berdasarkan daftar kode (Fase 3).",
    ),
    (
        "ingest_knowledge_base",
        "Flow Knowledge Base",
        "Flow Knowledge Source",
        "Ingest dokumen/SOP UMKM ke basis pengetahuan Flow (Fase 3).",
    ),
    (
        "search_knowledge_base",
        "Flow Knowledge Base",
        "Flow Knowledge Chunk",
        "Cari potongan SOP lokal UMKM pada basis pengetahuan Flow (Fase 3).",
    ),
];

fn mapper_action_json(spec: &MapperSpec) -> Value {
    json!({
        "method": spec.action,
        "source_doctype": spec.source_doctype,
        "target_doctype": spec.target_doctype,
        "description_id": spec.description_id,
        "requires_confirmation": true,
        "risk": "draft_mapper",
        "phase1_live": true
    })
}

fn mapper_describe_json(spec: &MapperSpec, matched_by: &str) -> Value {
    json!({
        "method": spec.action,
        "source_doctype": spec.source_doctype,
        "target_doctype": spec.target_doctype,
        "description_id": spec.description_id,
        "requires_confirmation": true,
        "risk": "draft_mapper",
        "status": "phase_2_3_capability_metadata",
        "matched_by": matched_by,
        "parameters": [
            { "name": "source_name", "type": "string", "required": true },
            { "name": "posting_date", "type": "date", "required": false }
        ]
    })
}

fn non_mapper_describe_json(
    method: &str,
    source: &str,
    target: &str,
    description: &str,
    matched_by: &str,
) -> Value {
    json!({
        "method": method,
        "source_doctype": source,
        "target_doctype": target,
        "description_id": description,
        "requires_confirmation": true,
        "risk": if method == "export_coretax_xml_batch" { "final_action" } else { "draft_mapper" },
        "status": "phase_2_3_capability_metadata",
        "matched_by": matched_by,
        "parameters": [
            { "name": "source_name", "type": "string", "required": true },
            { "name": "posting_date", "type": "date", "required": false }
        ]
    })
}

fn action_matches(
    method: &str,
    source: &str,
    target: &str,
    description: &str,
    query: &str,
) -> bool {
    query.is_empty()
        || method.to_ascii_lowercase().contains(query)
        || source.to_ascii_lowercase().contains(query)
        || target.to_ascii_lowercase().contains(query)
        || description.to_ascii_lowercase().contains(query)
}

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
            let state = AppState::new(self.pool.clone(), self.registry.clone());
            if matches!(
                method,
                "upsert_contact"
                    | "validate_lower_deduction_certificate"
                    | "create_import_supplier_invoice"
                    | "import_supplier_invoices"
                    | "bulk_update_documents"
                    | "bulk_update"
                    | "sync_edi_code_list"
                    | "import_code_list"
                    | "lookup_common_code"
            ) {
                return crate::operational_extra_routes::call_domain_action(
                    &state, principal, method, args,
                )
                .await
                .map_err(|err| CountimoError::ValidationFailed(err.to_string()));
            }
            if matches!(
                method,
                "ingest_knowledge_base"
                    | "sync_knowledge_source"
                    | "search_knowledge_base"
                    | "retrieve_knowledge_base"
            ) {
                return crate::knowledge_base_routes::call_domain_action(
                    &state, principal, method, args,
                )
                .await
                .map_err(|err| CountimoError::ValidationFailed(err.to_string()));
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
            if method == "make_work_orders_from_production_plan" {
                return mappers_routes::make_work_orders_from_production_plan(
                    &state, principal, &body,
                )
                .await
                .map_err(|err| CountimoError::ValidationFailed(err.to_string()));
            }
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
            // Exact action names always win over a doctype match, across both
            // catalogs. The previous single-pass OR made an earlier spec that
            // merely shared the doctype shadow the exact action.
            if let Some(spec) = MAPPER_SPECS
                .iter()
                .copied()
                .find(|spec| spec.action.eq_ignore_ascii_case(target))
            {
                return Ok(mapper_describe_json(&spec, "action"));
            }
            if let Some((method, src, dst, desc)) = NON_MAPPER_DOMAIN_ACTIONS
                .iter()
                .copied()
                .find(|(method, _, _, _)| method.eq_ignore_ascii_case(target))
            {
                return Ok(non_mapper_describe_json(method, src, dst, desc, "action"));
            }

            // Doctype-only fallback, used by callers that know the document
            // type but not the exact action name. Surface ambiguity instead of
            // silently picking a different transition.
            if let Some(doctype) = doctype {
                let mut mapper_matches = MAPPER_SPECS.iter().copied().filter(|spec| {
                    spec.source_doctype.eq_ignore_ascii_case(doctype)
                        || spec.target_doctype.eq_ignore_ascii_case(doctype)
                });
                if let Some(spec) = mapper_matches.next() {
                    let ambiguous = mapper_matches.next().is_some();
                    let mut value = mapper_describe_json(&spec, "doctype");
                    if ambiguous {
                        value["ambiguous"] = json!(true);
                    }
                    return Ok(value);
                }

                let mut non_mapper_matches =
                    NON_MAPPER_DOMAIN_ACTIONS
                        .iter()
                        .copied()
                        .filter(|(_, src, dst, _)| {
                            src.eq_ignore_ascii_case(doctype) || dst.eq_ignore_ascii_case(doctype)
                        });
                if let Some((method, src, dst, desc)) = non_mapper_matches.next() {
                    let ambiguous = non_mapper_matches.next().is_some();
                    let mut value = non_mapper_describe_json(method, src, dst, desc, "doctype");
                    if ambiguous {
                        value["ambiguous"] = json!(true);
                    }
                    return Ok(value);
                }
            }

            Ok(json!({
                "target": target,
                "doctype": doctype,
                "status": "phase_2_3_capability_metadata",
                "parameters": []
            }))
        })
    }

    fn find_domain_actions<'a>(
        &'a self,
        _principal: &'a AuthPrincipal,
        query: &'a str,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let q = query.trim().to_ascii_lowercase();
            let mut actions: Vec<Value> = MAPPER_SPECS
                .iter()
                .filter(|spec| {
                    action_matches(
                        spec.action,
                        spec.source_doctype,
                        spec.target_doctype,
                        spec.description_id,
                        &q,
                    )
                })
                .map(mapper_action_json)
                .collect();
            actions.extend(
                NON_MAPPER_DOMAIN_ACTIONS
                    .iter()
                    .filter(|(m, src, dst, desc)| action_matches(m, src, dst, desc, &q))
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
                    }),
            );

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
                "manufacturing_cost" => {
                    reports_routes::manufacturing_cost(&state, principal, &request).await
                }
                "work_order_progress" => {
                    reports_routes::work_order_progress(&state, principal, &request).await
                }
                "project_cost_summary" | "timesheet_cost_summary" => {
                    reports_routes::project_cost_summary(&state, principal, &request).await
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
        principal: &'a AuthPrincipal,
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
            let state = AppState::new(self.pool.clone(), self.registry.clone());
            if let Ok(payload) =
                crate::knowledge_base_routes::search_knowledge(&state, principal, None, query, 10)
                    .await
                && let Some(chunk_matches) = payload.get("matches").and_then(Value::as_array)
            {
                for item in chunk_matches {
                    matches.push(item.clone());
                    if matches.len() >= 15 {
                        break;
                    }
                }
            }
            Ok(json!({
                "matches": matches,
                "status": "phase_3_knowledge_base_fts"
            }))
        })
    }
}
