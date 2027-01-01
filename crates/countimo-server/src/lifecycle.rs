//! Company-scoped stock document lifecycle: validated submit with deterministic lock ordering.
//!
//! 5B scope: interactive `POST /api/v1/stock/vouchers/submit` persists SLE/Bin/GL atomically and
//! enqueues a `Repost Item Valuation` when the posting date is backdated (`TC-STK-01/02`).

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::post;
use chrono::{NaiveDate, NaiveTime};
use countimo_ledger::{ExistingGlEntry, PlannedGlEntry, YesNoFlag};
use countimo_rbac::AuthorizedTx;
use countimo_stock::{
    DeliveryNoteVoucher, LandedCostLine, LandedCostVoucher, PurchaseReceiptVoucher, StockBin,
    StockEngine, StockEntryVoucher, StockLedgerEntry, StockLockKey, StockMovementLine,
    StockQueueLayer, StockReconciliationLine, StockReconciliationVoucher, StockState,
    StockVoucherInput, empty_state,
};
use countimo_types::{
    AuthPrincipal, DoctypeSlug, Money, PermissionAction, Quantity, StockEntryPurpose,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Row};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::authz;
use crate::repost_worker::{insert_gl_entry, load_events, load_stock_context};

/// Result of one successful stock submit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubmitOutcome {
    pub voucher_type: String,
    pub voucher_no: String,
    pub stock_ledger_entries: usize,
    pub gl_entries: usize,
    pub repost_queued: usize,
}

/// Result of one successful stock cancellation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CancelOutcome {
    pub voucher_type: String,
    pub voucher_no: String,
    pub cancelled_sle: usize,
    pub reversed_gl: usize,
}

/// ERPNext-style stock document payload accepted by the generic lifecycle routes.
#[derive(Debug, Clone, Deserialize)]
pub struct StockDocPayload {
    pub company: String,
    #[serde(default)]
    pub posting_date: Option<NaiveDate>,
    #[serde(default)]
    pub posting_time: Option<String>,
    #[serde(default)]
    pub purpose: Option<String>,
    #[serde(default)]
    pub stock_entry_type: Option<String>,
    #[serde(default)]
    pub set_warehouse: Option<String>,
    pub items: Vec<StockDocItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StockDocItem {
    pub item_code: String,
    pub qty: rust_decimal::Decimal,
    #[serde(default)]
    pub rate: Option<rust_decimal::Decimal>,
    #[serde(default)]
    pub warehouse: Option<String>,
    #[serde(default)]
    pub s_warehouse: Option<String>,
    #[serde(default)]
    pub t_warehouse: Option<String>,
    #[serde(default)]
    pub is_finished_item: Option<bool>,
    #[serde(default)]
    pub serial_no: Option<String>,
    #[serde(default)]
    pub batch_no: Option<String>,
    #[serde(default)]
    pub serial_and_batch_bundle: Option<String>,
}

/// Maps a generic document payload to the typed engine voucher for the three stock doctypes.
pub fn map_stock_payload(
    slug: &str,
    voucher_no: &str,
    payload: &StockDocPayload,
) -> Result<StockVoucherInput, ServerError> {
    let posting_date = payload
        .posting_date
        .unwrap_or_else(|| chrono::Utc::now().date_naive());
    if payload.items.is_empty() {
        return Err(ServerError::Validation(
            "dokumen stok harus memiliki minimal satu item".to_owned(),
        ));
    }
    if slug == "stock_reconciliation" {
        let mut lines = Vec::with_capacity(payload.items.len());
        for item in &payload.items {
            let has_trace = [
                item.serial_no.as_deref(),
                item.batch_no.as_deref(),
                item.serial_and_batch_bundle.as_deref(),
            ]
            .into_iter()
            .flatten()
            .any(|value| !value.trim().is_empty());
            if has_trace {
                return Err(ServerError::Validation(format!(
                    "rekonsiliasi stok belum mendukung item ber-serial/batch '{}'",
                    item.item_code
                )));
            }
            let warehouse = item
                .warehouse
                .clone()
                .or_else(|| payload.set_warehouse.clone())
                .ok_or_else(|| {
                    ServerError::Validation(format!("baris {} memerlukan gudang", item.item_code))
                })?;
            lines.push(StockReconciliationLine {
                detail_no: None,
                item_code: item.item_code.clone(),
                warehouse,
                target_qty: Quantity::new(item.qty),
                valuation_rate: Money::new(item.rate.unwrap_or_default()),
            });
        }
        return Ok(StockVoucherInput::StockReconciliation(
            StockReconciliationVoucher {
                voucher_no: voucher_no.to_owned(),
                posting_date,
                lines,
            },
        ));
    }
    if slug == "landed_cost_voucher" {
        let mut lines = Vec::with_capacity(payload.items.len());
        for item in &payload.items {
            let warehouse = item
                .warehouse
                .clone()
                .or_else(|| payload.set_warehouse.clone())
                .ok_or_else(|| {
                    ServerError::Validation(format!(
                        "baris {} memerlukan gudang alokasi",
                        item.item_code
                    ))
                })?;
            lines.push(LandedCostLine {
                detail_no: None,
                item_code: item.item_code.clone(),
                warehouse,
                amount: Money::new(item.rate.unwrap_or_default()),
            });
        }
        return Ok(StockVoucherInput::LandedCostVoucher(LandedCostVoucher {
            voucher_no: voucher_no.to_owned(),
            posting_date,
            lines,
        }));
    }
    let mut lines = Vec::with_capacity(payload.items.len());
    for item in &payload.items {
        if item.item_code.trim().is_empty() {
            return Err(ServerError::Validation("item_code wajib diisi".to_owned()));
        }
        let fallback = item
            .warehouse
            .clone()
            .or_else(|| payload.set_warehouse.clone());
        let mut line = StockMovementLine::new(&item.item_code, item.qty);
        line.incoming_rate = Money::new(item.rate.unwrap_or_default());
        line.is_finished_item = item.is_finished_item.unwrap_or(false);
        line.serial_no = item.serial_no.clone();
        line.batch_no = item.batch_no.clone();
        line.serial_and_batch_bundle = item.serial_and_batch_bundle.clone();
        match slug {
            "purchase_receipt" => {
                line.target_warehouse = item.t_warehouse.clone().or(fallback);
            }
            "delivery_note" => {
                line.source_warehouse = item.s_warehouse.clone().or(fallback);
            }
            "stock_entry" => {
                line.source_warehouse = item.s_warehouse.clone();
                line.target_warehouse = item.t_warehouse.clone().or(fallback);
            }
            other => {
                return Err(ServerError::Validation(format!(
                    "slug '{other}' bukan dokumen stok yang didukung lifecycle"
                )));
            }
        }
        lines.push(line);
    }
    let voucher = match slug {
        "purchase_receipt" => StockVoucherInput::PurchaseReceipt(PurchaseReceiptVoucher {
            voucher_no: voucher_no.to_owned(),
            posting_date,
            lines,
        }),
        "delivery_note" => StockVoucherInput::DeliveryNote(DeliveryNoteVoucher {
            voucher_no: voucher_no.to_owned(),
            posting_date,
            lines,
        }),
        _ => {
            let purpose_raw = payload
                .purpose
                .clone()
                .or_else(|| payload.stock_entry_type.clone())
                .unwrap_or_else(|| "Material Transfer".to_owned());
            let purpose = StockEntryPurpose::from_str(&purpose_raw)
                .map_err(|err| ServerError::Validation(err.to_string()))?;
            StockVoucherInput::StockEntry(StockEntryVoucher {
                voucher_no: voucher_no.to_owned(),
                posting_date,
                purpose,
                lines,
            })
        }
    };
    Ok(voucher)
}

fn voucher_type_for_slug(slug: &str) -> Result<&'static str, ServerError> {
    match slug {
        "purchase_receipt" => Ok("Purchase Receipt"),
        "delivery_note" => Ok("Delivery Note"),
        "stock_entry" => Ok("Stock Entry"),
        "stock_reconciliation" => Ok("Stock Reconciliation"),
        "landed_cost_voucher" => Ok("Landed Cost Voucher"),
        other => Err(ServerError::Validation(format!(
            "slug '{other}' bukan dokumen stok"
        ))),
    }
}

/// Loaded stored document + its current `docstatus`.
#[derive(Debug, Clone)]
pub struct StoredStockDoc {
    pub payload: StockDocPayload,
    pub docstatus: i16,
}

fn stock_tables_for_slug(slug: &str) -> Result<(&'static str, &'static str), ServerError> {
    match slug {
        "delivery_note" => Ok(("doc_delivery_note", "doc_delivery_note_item")),
        "purchase_receipt" => Ok(("doc_purchase_receipt", "doc_purchase_receipt_item")),
        "stock_entry" => Ok(("doc_stock_entry", "doc_stock_entry_detail")),
        "stock_reconciliation" => Ok(("doc_stock_reconciliation", "doc_stock_reconciliation_item")),
        "landed_cost_voucher" => Ok(("doc_landed_cost_voucher", "doc_landed_cost_item")),
        other => Err(ServerError::Validation(format!(
            "slug '{other}' bukan dokumen stok"
        ))),
    }
}

/// Reads a stored stock document and its `items` child rows into the mapper payload shape.
pub async fn load_stored_document(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
) -> Result<StoredStockDoc, ServerError> {
    load_stored_document_inner(conn, slug, name, false).await
}

async fn load_stored_document_for_update(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
) -> Result<StoredStockDoc, ServerError> {
    load_stored_document_inner(conn, slug, name, true).await
}

async fn load_stored_document_inner(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
    for_update: bool,
) -> Result<StoredStockDoc, ServerError> {
    let (parent_table, child_table) = stock_tables_for_slug(slug)?;
    let lock = if for_update { " FOR UPDATE" } else { "" };
    let parent_sql = match slug {
        "stock_entry" => format!(
            "SELECT company, posting_date, to_warehouse AS set_warehouse, docstatus, purpose \
             FROM \"{parent_table}\" WHERE name = $1{lock}"
        ),
        "stock_reconciliation" => format!(
            "SELECT company, posting_date, set_warehouse, docstatus, purpose \
             FROM \"{parent_table}\" WHERE name = $1{lock}"
        ),
        "landed_cost_voucher" => format!(
            "SELECT company, posting_date, docstatus \
             FROM \"{parent_table}\" WHERE name = $1{lock}"
        ),
        _ => format!(
            "SELECT company, posting_date, set_warehouse, docstatus \
             FROM \"{parent_table}\" WHERE name = $1{lock}"
        ),
    };
    let parent = sqlx::query(&parent_sql)
        .bind(name)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
    let company: Option<String> = parent.try_get("company")?;
    let company = company.ok_or_else(|| {
        ServerError::Validation(format!("dokumen '{name}' tidak memiliki company"))
    })?;
    let posting_date: Option<NaiveDate> = parent.try_get("posting_date")?;
    let set_warehouse: Option<String> = if slug == "landed_cost_voucher" {
        None
    } else {
        parent.try_get("set_warehouse")?
    };
    let purpose: Option<String> = if matches!(slug, "stock_entry" | "stock_reconciliation") {
        parent.try_get("purpose")?
    } else {
        None
    };

    let child_sql = match slug {
        "delivery_note" => format!(
            "SELECT item_code, qty, rate, warehouse, target_warehouse, serial_no, batch_no, \
                    serial_and_batch_bundle FROM \"{child_table}\" \
             WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name"
        ),
        "purchase_receipt" => format!(
            "SELECT item_code, qty, rate, warehouse, serial_no, batch_no, \
                    serial_and_batch_bundle FROM \"{child_table}\" \
             WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name"
        ),
        "stock_reconciliation" => format!(
            "SELECT item_code, qty, valuation_rate AS rate, warehouse, serial_no, batch_no, \
                    serial_and_batch_bundle FROM \"{child_table}\" \
             WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name"
        ),
        "landed_cost_voucher" => format!(
            "SELECT lci.item_code, lci.qty, lci.amount AS rate, pri.warehouse AS warehouse \
             FROM \"{child_table}\" lci \
             LEFT JOIN doc_purchase_receipt_item pri ON pri.name = lci.purchase_receipt_item \
             WHERE lci.parent = $1 AND lci.parentfield = 'items' \
             ORDER BY lci.idx, lci.name"
        ),
        _ => format!(
            "SELECT item_code, qty, basic_rate AS rate, s_warehouse, t_warehouse, \
                    is_finished_item, serial_no, batch_no, serial_and_batch_bundle \
             FROM \"{child_table}\" \
             WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name"
        ),
    };
    let rows = sqlx::query(&child_sql)
        .bind(name)
        .fetch_all(&mut *conn)
        .await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let item_code: Option<String> = row.try_get("item_code")?;
        let item_code = item_code.unwrap_or_default();
        let (warehouse, source, target, finished) = match slug {
            "delivery_note" => (
                row.try_get::<Option<String>, _>("warehouse")?,
                row.try_get::<Option<String>, _>("warehouse")?,
                row.try_get::<Option<String>, _>("target_warehouse")?,
                false,
            ),
            "purchase_receipt" => (
                row.try_get::<Option<String>, _>("warehouse")?,
                None,
                row.try_get::<Option<String>, _>("warehouse")?,
                false,
            ),
            "stock_reconciliation" | "landed_cost_voucher" => (
                row.try_get::<Option<String>, _>("warehouse")?,
                None,
                None,
                false,
            ),
            _ => (
                None,
                row.try_get::<Option<String>, _>("s_warehouse")?,
                row.try_get::<Option<String>, _>("t_warehouse")?,
                row.try_get("is_finished_item")?,
            ),
        };
        let serial_no: Option<String> = row.try_get("serial_no").unwrap_or_default();
        let batch_no: Option<String> = row.try_get("batch_no").unwrap_or_default();
        let bundle: Option<String> = row.try_get("serial_and_batch_bundle").unwrap_or_default();
        items.push(StockDocItem {
            item_code,
            qty: row
                .try_get::<Option<Decimal>, _>("qty")?
                .unwrap_or_default(),
            rate: Some(row.try_get("rate")?),
            warehouse,
            s_warehouse: source,
            t_warehouse: target,
            is_finished_item: Some(finished),
            serial_no,
            batch_no,
            serial_and_batch_bundle: bundle,
        });
    }

    Ok(StoredStockDoc {
        payload: StockDocPayload {
            company,
            posting_date,
            posting_time: None,
            purpose,
            stock_entry_type: None,
            set_warehouse,
            items,
        },
        docstatus: parent.try_get("docstatus")?,
    })
}

pub(crate) fn is_stock_voucher_slug(slug: &str) -> bool {
    matches!(
        slug,
        "delivery_note"
            | "purchase_receipt"
            | "stock_entry"
            | "stock_reconciliation"
            | "landed_cost_voucher"
    )
}

pub(crate) fn is_non_posting_submittable_slug(slug: &str) -> bool {
    matches!(
        slug,
        "quotation"
            | "sales_order"
            | "proforma_invoice"
            | "installation_note"
            | "request_for_quotation"
            | "supplier_quotation"
            | "purchase_order"
            | "supplier_scorecard_period"
            | "material_request"
            | "pick_list"
            | "packing_slip"
            | "quality_inspection"
            | "delivery_trip"
            | "shipment"
            | "bom"
            | "production_plan"
            | "blanket_order"
            | "sales_forecast"
            | "bank_transaction"
            | "budget"
            | "payment_request"
            | "payment_order"
            | "bank_guarantee"
            | "dunning"
            | "cost_center_allocation"
            | "cashier_closing"
            | "pos_closing_entry"
            | "pos_invoice_merge_log"
            | "pos_opening_entry"
            | "invoice_discounting"
            | "process_deferred_accounting"
            | "process_period_closing_voucher"
            | "process_subscription"
            | "share_transfer"
            | "coretax_xml_exporter"
            | "tax_invoice_exporter"
            | "bom_creator"
            | "bom_update_log"
            | "transaction_deletion_record"
            | "serial_and_batch_bundle"
            | "stock_closing_entry"
            | "asset_depreciation_schedule"
            | "asset_maintenance_log"
            | "asset_shift_allocation"
            | "contract"
            | "duckdb_sync"
            | "project_update"
            | "subcontracting_inward_order"
    )
}

async fn update_stock_docstatus_in_tx(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
    docstatus: i16,
    modified_by: &str,
) -> Result<(), ServerError> {
    let (parent_table, _) = stock_tables_for_slug(slug)?;
    sqlx::query(&format!(
        "UPDATE \"{parent_table}\" SET docstatus = $2, modified = NOW(), modified_by = $3 WHERE name = $1"
    ))
    .bind(name)
    .bind(docstatus)
    .bind(modified_by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub(crate) fn ensure_company_allowed(
    principal: &AuthPrincipal,
    company: &str,
) -> Result<(), ServerError> {
    if principal.tier.is_admin_server() && principal.allowed_companies.is_empty() {
        return Ok(());
    }
    if !principal
        .allowed_companies
        .iter()
        .any(|allowed| allowed == company)
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{company}'"
        )));
    }
    Ok(())
}

async fn verify_doc_authz_in_tx(
    conn: &mut PgConnection,
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
    action: PermissionAction,
) -> Result<
    (
        countimo_metadata::DoctypeSpec,
        serde_json::Map<String, Value>,
    ),
    ServerError,
> {
    let parsed =
        DoctypeSlug::parse(slug).map_err(|err| ServerError::Validation(err.to_string()))?;
    let spec = state
        .registry
        .get(parsed.as_str())
        .ok_or_else(|| ServerError::NotFound(format!("DocType '{slug}' tidak ditemukan")))?
        .clone();
    if spec.kind != countimo_metadata::EntityKind::Submittable {
        return Err(ServerError::Validation(format!(
            "'{}' bukan dokumen Submittable",
            spec.name
        )));
    }
    let perm = authz::authorize_doctype_action(state, principal, &spec, action).await?;
    let scopes = authz::load_user_permission_scopes(state, principal).await?;
    let table = format!("doc_{}", spec.slug);
    let cols = crate::crud::select_column_list(&spec);
    let row = sqlx::query(&format!(
        "SELECT {cols} FROM \"{table}\" WHERE \"name\" = $1 FOR UPDATE"
    ))
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("{} '{name}' tidak ditemukan", spec.label_id)))?;

    if spec.fields.iter().any(|f| f.fieldname == "company") {
        let company: Option<String> = row.try_get("company")?;
        if let Some(c) = company.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            ensure_company_allowed(principal, c)?;
        }
    }

    authz::verify_row_rls_access_on(
        conn,
        principal,
        &spec,
        name,
        perm.if_owner_only,
        &scopes,
        "hanya pemilik atau pengguna dalam cakupan User Permission yang dapat mengubah status dokumen ini",
    )
    .await?;

    let existing_doc = crate::crud::row_to_json(&row, &spec)?;
    authz::enforce_authorization_rules(
        state,
        principal,
        &spec,
        &serde_json::Map::new(),
        Some(&existing_doc),
    )
    .await?;
    Ok((spec, existing_doc))
}

pub(crate) async fn submit_stock_doc_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    let doc = load_stored_document_for_update(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &doc.payload.company)?;
    if doc.docstatus != 0 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {} (harus draft)",
            doc.docstatus
        )));
    }
    let voucher = map_stock_payload(slug, name, &doc.payload)?;
    let outcome = post_stock_in_tx(&mut *conn, &doc.payload.company, &voucher).await?;
    update_stock_docstatus_in_tx(&mut *conn, slug, name, 1, &principal.user_id).await?;
    Ok(outcome)
}

pub(crate) async fn cancel_stock_doc_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let doc = load_stored_document_for_update(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &doc.payload.company)?;
    if doc.docstatus != 1 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {} (harus submitted)",
            doc.docstatus
        )));
    }
    let outcome = cancel_stock_in_tx(&mut *conn, &doc.payload.company, slug, name).await?;
    update_stock_docstatus_in_tx(&mut *conn, slug, name, 2, &principal.user_id).await?;
    Ok(outcome)
}

/// Submits a stored stock document atomically: row lock -> engine post -> `docstatus = 1`.
pub async fn submit_stored_document(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    let _ = stock_tables_for_slug(slug)?;
    ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let _ = verify_doc_authz_in_tx(
        tx.tx_mut(),
        state,
        principal,
        slug,
        name,
        PermissionAction::Submit,
    )
    .await?;
    let outcome = submit_stock_doc_in_tx(tx.tx_mut(), principal, slug, name).await?;
    tx.commit().await?;
    crate::authz::record_erp_audit_event(state, principal, "DOC_SUBMIT", slug, name).await;
    crate::messaging_routes::emit_lifecycle_webhook(state, principal, slug, "on_submit", name)
        .await;
    Ok(outcome)
}

/// Cancels a submitted stock document atomically: row lock -> engine dual-mark -> `docstatus = 2`.
pub async fn cancel_stored_document(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let _ = stock_tables_for_slug(slug)?;
    ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let _ = verify_doc_authz_in_tx(
        tx.tx_mut(),
        state,
        principal,
        slug,
        name,
        PermissionAction::Cancel,
    )
    .await?;
    let outcome = cancel_stock_doc_in_tx(tx.tx_mut(), principal, slug, name).await?;
    tx.commit().await?;
    crate::authz::record_erp_audit_event(state, principal, "DOC_CANCEL", slug, name).await;
    crate::messaging_routes::emit_lifecycle_webhook(state, principal, slug, "on_cancel", name)
        .await;
    Ok(outcome)
}

/// Dispatches generic submit inside an existing transaction (used by `/docs/.../submit` and
/// workflow transitions so both run atomically).
pub(crate) async fn submit_generic_document_in_tx(
    conn: &mut PgConnection,
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    if is_stock_voucher_slug(slug) {
        let _ = stock_tables_for_slug(slug)?;
        ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
                .await?;
        return submit_stock_doc_in_tx(conn, principal, slug, name).await;
    }
    if slug == "pos_invoice" {
        ensure_policy(state, principal, "pos_invoice", PermissionAction::Submit).await?;
        let pos = crate::pos_routes::submit_pos_invoice_in_tx(conn, principal, name).await?;
        return Ok(SubmitOutcome {
            voucher_type: "POS Invoice".to_owned(),
            voucher_no: pos.voucher_no,
            stock_ledger_entries: pos.stock_ledger_entries,
            gl_entries: pos.gl_entries,
            repost_queued: pos.repost_queued,
        });
    }
    if crate::ledger_lifecycle_routes::is_ledger_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
                .await?;
        return crate::ledger_lifecycle_routes::submit_ledger_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::manufacturing_lifecycle_routes::is_manufacturing_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
                .await?;
        return crate::manufacturing_lifecycle_routes::submit_manufacturing_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::assets_lifecycle_routes::is_asset_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
                .await?;
        return crate::assets_lifecycle_routes::submit_asset_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::subcontracting_lifecycle_routes::is_subcontracting_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
                .await?;
        return crate::subcontracting_lifecycle_routes::submit_subcontracting_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::operational_lifecycle_routes::is_operational_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
                .await?;
        return crate::operational_lifecycle_routes::submit_operational_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::extended_accounting_lifecycle_routes::is_extended_accounting_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
                .await?;
        return crate::extended_accounting_lifecycle_routes::submit_extended_accounting_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::quality_management_routes::is_quality_lifecycle_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Submit).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
                .await?;
        return crate::quality_management_routes::submit_quality_inspection_in_tx(
            conn, principal, name,
        )
        .await;
    }
    if !is_non_posting_submittable_slug(slug) {
        let parsed =
            DoctypeSlug::parse(slug).map_err(|err| ServerError::Validation(err.to_string()))?;
        let spec = state
            .registry
            .get(parsed.as_str())
            .ok_or_else(|| ServerError::NotFound(format!("DocType '{slug}' tidak ditemukan")))?;
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Submit).await?;
        return Err(ServerError::Validation(format!(
            "submit untuk voucher posting '{slug}' belum atau tidak didukung melalui lifecycle generik"
        )));
    }
    let (spec, existing_doc) =
        verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Submit)
            .await?;
    let ds = existing_doc
        .get("docstatus")
        .and_then(Value::as_i64)
        .unwrap_or(0) as i16;
    if ds != 0 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {ds} (harus draft)"
        )));
    }
    let table = format!("doc_{}", spec.slug);
    sqlx::query(&format!(
        "UPDATE \"{table}\" SET \"docstatus\" = 1, \"modified\" = NOW(), \"modified_by\" = $2 WHERE \"name\" = $1"
    ))
    .bind(name)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    Ok(SubmitOutcome {
        voucher_type: spec.name,
        voucher_no: name.to_owned(),
        stock_ledger_entries: 0,
        gl_entries: 0,
        repost_queued: 0,
    })
}

/// Dispatches generic `POST /api/v1/docs/{slug}/{name}/submit` across stock vouchers,
/// POS invoices, validated non-posting Submittables, and rejects unwired posting vouchers.
pub async fn submit_generic_document(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let outcome = submit_generic_document_in_tx(tx.tx_mut(), state, principal, slug, name).await?;
    tx.commit().await?;
    crate::authz::record_erp_audit_event(state, principal, "DOC_SUBMIT", slug, name).await;
    crate::messaging_routes::emit_lifecycle_webhook(state, principal, slug, "on_submit", name)
        .await;
    Ok(outcome)
}

/// Dispatches generic cancel inside an existing transaction.
pub(crate) async fn cancel_generic_document_in_tx(
    conn: &mut PgConnection,
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    if is_stock_voucher_slug(slug) {
        let _ = stock_tables_for_slug(slug)?;
        ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return cancel_stock_doc_in_tx(conn, principal, slug, name).await;
    }
    if slug == "pos_invoice" {
        ensure_policy(state, principal, "pos_invoice", PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return crate::pos_routes::cancel_pos_invoice_in_tx(conn, principal, name).await;
    }
    if crate::ledger_lifecycle_routes::is_ledger_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return crate::ledger_lifecycle_routes::cancel_ledger_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::manufacturing_lifecycle_routes::is_manufacturing_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return crate::manufacturing_lifecycle_routes::cancel_manufacturing_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::assets_lifecycle_routes::is_asset_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return crate::assets_lifecycle_routes::cancel_asset_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::subcontracting_lifecycle_routes::is_subcontracting_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return crate::subcontracting_lifecycle_routes::cancel_subcontracting_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::operational_lifecycle_routes::is_operational_voucher_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return crate::operational_lifecycle_routes::cancel_operational_voucher_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::extended_accounting_lifecycle_routes::is_extended_accounting_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return crate::extended_accounting_lifecycle_routes::cancel_extended_accounting_in_tx(
            conn, principal, slug, name,
        )
        .await;
    }
    if crate::quality_management_routes::is_quality_lifecycle_slug(slug) {
        ensure_policy(state, principal, slug, PermissionAction::Cancel).await?;
        let _ =
            verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
                .await?;
        return crate::quality_management_routes::cancel_quality_inspection_in_tx(
            conn, principal, name,
        )
        .await;
    }
    if !is_non_posting_submittable_slug(slug) {
        let parsed =
            DoctypeSlug::parse(slug).map_err(|err| ServerError::Validation(err.to_string()))?;
        let spec = state
            .registry
            .get(parsed.as_str())
            .ok_or_else(|| ServerError::NotFound(format!("DocType '{slug}' tidak ditemukan")))?;
        authz::authorize_doctype_action(state, principal, spec, PermissionAction::Cancel).await?;
        return Err(ServerError::Validation(format!(
            "cancel untuk voucher posting '{slug}' belum atau tidak didukung melalui lifecycle generik"
        )));
    }
    let (spec, existing_doc) =
        verify_doc_authz_in_tx(conn, state, principal, slug, name, PermissionAction::Cancel)
            .await?;
    let ds = existing_doc
        .get("docstatus")
        .and_then(Value::as_i64)
        .unwrap_or(0) as i16;
    if ds != 1 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {ds} (harus submitted)"
        )));
    }
    let table = format!("doc_{}", spec.slug);
    sqlx::query(&format!(
        "UPDATE \"{table}\" SET \"docstatus\" = 2, \"modified\" = NOW(), \"modified_by\" = $2 WHERE \"name\" = $1"
    ))
    .bind(name)
    .bind(&principal.user_id)
    .execute(&mut *conn)
    .await?;
    Ok(CancelOutcome {
        voucher_type: spec.name,
        voucher_no: name.to_owned(),
        cancelled_sle: 0,
        reversed_gl: 0,
    })
}

/// Dispatches generic `POST /api/v1/docs/{slug}/{name}/cancel` across stock vouchers,
/// validated non-posting Submittables, and rejects unwired posting vouchers.
pub async fn cancel_generic_document(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let outcome = cancel_generic_document_in_tx(tx.tx_mut(), state, principal, slug, name).await?;
    tx.commit().await?;
    crate::authz::record_erp_audit_event(state, principal, "DOC_CANCEL", slug, name).await;
    crate::messaging_routes::emit_lifecycle_webhook(state, principal, slug, "on_cancel", name)
        .await;
    Ok(outcome)
}

/// Creates a new draft copy of any cancelled submittable document (`docstatus = 0`, `amended_from`).
pub async fn amend_stored_document(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<Value, ServerError> {
    ensure_policy(state, principal, slug, PermissionAction::Amend).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let (spec, existing_doc) = verify_doc_authz_in_tx(
        tx.tx_mut(),
        state,
        principal,
        slug,
        name,
        PermissionAction::Amend,
    )
    .await?;
    let ds = existing_doc
        .get("docstatus")
        .and_then(Value::as_i64)
        .unwrap_or(0) as i16;
    if ds != 2 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {ds} (amend hanya untuk dokumen yang dibatalkan)"
        )));
    }

    let parent_table = format!("doc_{}", spec.slug);
    let was_already_amended = existing_doc
        .get("amended_from")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty());
    let new_name =
        next_amended_doc_name(tx.tx_mut(), &parent_table, name, was_already_amended).await?;
    let mut child_tables = Vec::new();
    for field in &spec.fields {
        if !field.fieldtype.is_child_table() {
            continue;
        }
        if let Some(ref child_name) = field.options.child_doctype
            && let Some(child_spec) = state.registry.get_by_name(child_name)
        {
            let table_name = format!("doc_{}", child_spec.slug);
            if !child_tables.contains(&table_name) {
                child_tables.push(table_name);
            }
        }
    }

    clone_document(
        tx.tx_mut(),
        &parent_table,
        &child_tables,
        name,
        &new_name,
        &principal.user_id,
    )
    .await?;
    tx.commit().await?;
    Ok(json!({
        "source": name,
        "amended_from": name,
        "new_name": new_name,
        "docstatus": 0,
    }))
}

fn strip_amend_suffix(name: &str) -> &str {
    if let Some((base, tail)) = name.rsplit_once('-')
        && !base.is_empty()
        && !tail.is_empty()
        && tail.chars().all(|c| c.is_ascii_digit())
    {
        return base;
    }
    name
}

async fn next_amended_doc_name(
    conn: &mut PgConnection,
    parent_table: &str,
    source_name: &str,
    was_already_amended: bool,
) -> Result<String, ServerError> {
    let base = if was_already_amended {
        strip_amend_suffix(source_name)
    } else {
        source_name
    };
    let trimmed_base: String = base.chars().take(120).collect();
    for seq in 1..=999u32 {
        let candidate = format!("{trimmed_base}-{seq}");
        let exists: bool = sqlx::query_scalar(&format!(
            "SELECT EXISTS(SELECT 1 FROM \"{parent_table}\" WHERE name = $1)"
        ))
        .bind(&candidate)
        .fetch_one(&mut *conn)
        .await?;
        if !exists {
            return Ok(candidate);
        }
    }
    Ok(format!(
        "{trimmed_base}-AMD-{}",
        chrono::Utc::now().timestamp_millis()
    ))
}

async fn clone_document(
    conn: &mut PgConnection,
    parent_table: &str,
    child_tables: &[String],
    old_name: &str,
    new_name: &str,
    actor_user_id: &str,
) -> Result<(), ServerError> {
    let excluded_parent = [
        "name",
        "docstatus",
        "amended_from",
        "creation",
        "modified",
        "modified_by",
        "owner",
        "idx",
    ];
    let parent_cols: Vec<String> = sqlx::query_scalar(
        "SELECT column_name FROM information_schema.columns \
         WHERE table_schema = 'public' AND table_name = $1 \
           AND NOT (column_name = ANY($2)) ORDER BY ordinal_position",
    )
    .bind(parent_table)
    .bind(&excluded_parent[..])
    .fetch_all(&mut *conn)
    .await?;
    let has_amended: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM information_schema.columns \
         WHERE table_schema = 'public' AND table_name = $1 AND column_name = 'amended_from')",
    )
    .bind(parent_table)
    .fetch_one(&mut *conn)
    .await?;
    let quoted: Vec<String> = parent_cols
        .iter()
        .map(|column| format!("\"{column}\""))
        .collect();
    let columns = quoted.join(", ");
    let (insert_cols, select_cols) = if has_amended {
        (
            format!(
                "\"name\", \"docstatus\", \"amended_from\", \"owner\", \"modified_by\", {columns}"
            ),
            format!("$1, 0, $2, $4, $4, {columns}"),
        )
    } else {
        (
            format!("\"name\", \"docstatus\", \"owner\", \"modified_by\", {columns}"),
            format!("$1, 0, $4, $4, {columns}"),
        )
    };
    sqlx::query(&format!(
        "INSERT INTO \"{parent_table}\" ({insert_cols}) \
         SELECT {select_cols} FROM \"{parent_table}\" WHERE name = $3"
    ))
    .bind(new_name)
    .bind(old_name)
    .bind(old_name)
    .bind(actor_user_id)
    .execute(&mut *conn)
    .await?;

    for child_table in child_tables {
        let child_cols: Vec<String> = sqlx::query_scalar(
            "SELECT column_name FROM information_schema.columns \
             WHERE table_schema = 'public' AND table_name = $1 \
               AND NOT (column_name = ANY($2)) ORDER BY ordinal_position",
        )
        .bind(child_table)
        .bind(
            &[
                "name",
                "parent",
                "parenttype",
                "parentfield",
                "idx",
                "docstatus",
                "creation",
                "modified",
                "modified_by",
                "owner",
            ][..],
        )
        .fetch_all(&mut *conn)
        .await?;
        let child_quoted: Vec<String> = child_cols
            .iter()
            .map(|column| format!("\"{column}\""))
            .collect();
        if !child_quoted.is_empty() {
            let child_columns = child_quoted.join(", ");
            sqlx::query(&format!(
                "INSERT INTO \"{child_table}\" \
                    (\"name\", \"parent\", \"parenttype\", \"parentfield\", \"idx\", \"docstatus\", \
                     \"owner\", \"modified_by\", {child_columns}) \
                 SELECT $1 || '-' || COALESCE(NULLIF(parentfield, ''), 'itm') || '-' || \
                        (row_number() OVER (PARTITION BY parentfield ORDER BY idx, name))::text, \
                        $1, parenttype, parentfield, idx, 0, $3, $3, {child_columns} \
                 FROM \"{child_table}\" WHERE parent = $2"
            ))
            .bind(new_name)
            .bind(old_name)
            .bind(actor_user_id)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

/// Interactive document lifecycle engine for typed stock vouchers.
#[derive(Debug, Clone)]
pub struct DocumentLifecycleEngine {
    pool: PgPool,
}

impl DocumentLifecycleEngine {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Posts a stock voucher atomically under the caller's RLS transaction.
    ///
    /// Order: validate company -> advisory locks (`lock_keys_for`, sorted) -> bins `FOR UPDATE`
    /// -> engine plan -> SLE/Bin/GL persistence -> backdated repost enqueue -> commit.
    pub async fn submit_stock(
        &self,
        principal: &AuthPrincipal,
        company: &str,
        voucher: &StockVoucherInput,
    ) -> Result<SubmitOutcome, ServerError> {
        ensure_company_allowed(principal, company)?;
        let mut tx = AuthorizedTx::begin(&self.pool, principal).await?;
        let outcome = post_stock_in_tx(tx.tx_mut(), company, voucher).await?;
        tx.commit().await?;
        Ok(outcome)
    }

    /// Cancels a posted stock voucher: dual-mark SLE + symmetric GL reversal, then replays the
    /// remaining chain to restore `doc_bin` state.
    pub async fn cancel_stock(
        &self,
        principal: &AuthPrincipal,
        company: &str,
        slug: &str,
        voucher_no: &str,
    ) -> Result<CancelOutcome, ServerError> {
        ensure_company_allowed(principal, company)?;
        let mut tx = AuthorizedTx::begin(&self.pool, principal).await?;
        let outcome = cancel_stock_in_tx(tx.tx_mut(), company, slug, voucher_no).await?;
        tx.commit().await?;
        Ok(outcome)
    }
}

/// Posts SLE/Bin/GL rows inside an already-open transaction without committing.
pub(crate) async fn post_stock_in_tx(
    conn: &mut PgConnection,
    company: &str,
    voucher: &StockVoucherInput,
) -> Result<SubmitOutcome, ServerError> {
    let locks = StockEngine.lock_keys_for(std::slice::from_ref(voucher), company);
    if locks.is_empty() {
        return Err(ServerError::Validation(
            "voucher tidak menyentuh gudang mana pun".to_owned(),
        ));
    }
    let ctx = load_stock_context(&mut *conn, company).await?;
    acquire_locks(&mut *conn, &locks).await?;
    ensure_serials_available(&mut *conn, company, voucher).await?;
    let initial = load_bins(&mut *conn, company, &locks).await?;
    let plan = StockEngine
        .plan_submit(voucher, &ctx, &initial)
        .map_err(|err| ServerError::Validation(err.to_string()))?;
    let backdated = is_backdated(&mut *conn, company, &locks, voucher.posting_date()).await?;

    for entry in &plan.stock_ledger_entries {
        insert_sle(&mut *conn, entry).await?;
    }
    apply_bins(&mut *conn, company, &locks, &plan.resulting_state).await?;

    let gl_entries = plan
        .ledger_posting_plan
        .as_ref()
        .map(|gl| gl.gl_entries.len())
        .unwrap_or(0);
    if let Some(gl) = &plan.ledger_posting_plan {
        for (index, entry) in gl.gl_entries.iter().enumerate() {
            insert_gl_entry(
                &mut *conn,
                &format!("{}-{}", voucher.voucher_no(), voucher.voucher_type()),
                index,
                entry,
            )
            .await?;
        }
    }

    let repost_queued = if backdated {
        enqueue_repost(&mut *conn, voucher, &locks).await?
    } else {
        0
    };

    Ok(SubmitOutcome {
        voucher_type: voucher.voucher_type().to_owned(),
        voucher_no: voucher.voucher_no().to_owned(),
        stock_ledger_entries: plan.stock_ledger_entries.len(),
        gl_entries,
        repost_queued,
    })
}

/// Cancels a posted stock voucher inside an already-open transaction without committing.
pub(crate) async fn cancel_stock_in_tx(
    conn: &mut PgConnection,
    company: &str,
    slug: &str,
    voucher_no: &str,
) -> Result<CancelOutcome, ServerError> {
    let voucher_type = voucher_type_for_slug(slug)?;
    let sles = load_sles_for_voucher(&mut *conn, company, voucher_no).await?;
    if sles.is_empty() {
        return Err(ServerError::NotFound(format!(
            "voucher stok '{voucher_no}' tidak ditemukan"
        )));
    }
    let keys: BTreeSet<(String, String)> = sles
        .iter()
        .map(|sle| (sle.item_code.clone(), sle.warehouse.clone()))
        .collect();
    for (item, warehouse) in &keys {
        let lock = format!("{company}|{item}|{warehouse}");
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
            .bind(lock)
            .execute(&mut *conn)
            .await?;
        sqlx::query(
            "SELECT 1 FROM doc_bin WHERE company = $1 AND item_code = $2 AND warehouse = $3 \
             FOR UPDATE",
        )
        .bind(company)
        .bind(item)
        .bind(warehouse)
        .execute(&mut *conn)
        .await?;
    }

    let existing_gl = load_existing_gl(&mut *conn, company, voucher_no).await?;
    let ctx = load_stock_context(&mut *conn, company).await?;
    let plan = StockEngine
        .plan_cancel(&sles, &existing_gl, &ctx)
        .map_err(|err| ServerError::Validation(err.to_string()))?;

    sqlx::query(
        "UPDATE doc_stock_ledger_entry SET is_cancelled = TRUE, modified = NOW() \
         WHERE name = ANY($1)",
    )
    .bind(&plan.cancelled_sle_names)
    .execute(&mut *conn)
    .await?;

    let mut reversed_gl = 0usize;
    if let Some(ledger) = &plan.ledger_cancel_plan {
        if !ledger.mark_cancelled_gl_ids.is_empty() {
            sqlx::query(
                "UPDATE doc_gl_entry SET is_cancelled = TRUE, modified = NOW() \
                 WHERE name = ANY($1)",
            )
            .bind(&ledger.mark_cancelled_gl_ids)
            .execute(&mut *conn)
            .await?;
        }
        for (index, entry) in ledger.reverse_gl_entries.iter().enumerate() {
            insert_gl_entry(&mut *conn, &format!("CANCEL-{voucher_no}"), index, entry).await?;
            reversed_gl += 1;
        }
    }

    for (item, warehouse) in &keys {
        let events = load_events(&mut *conn, company, item, warehouse).await?;
        let replay = StockEngine
            .recompute_valuation_chain(&events, &empty_state(), &ctx)
            .map_err(|err| ServerError::Validation(err.to_string()))?;
        let bin = replay
            .final_state
            .get(&(item.clone(), warehouse.clone()))
            .cloned()
            .unwrap_or_else(|| StockBin::new(item, warehouse));
        apply_single_bin(&mut *conn, company, item, warehouse, &bin).await?;
    }

    Ok(CancelOutcome {
        voucher_type: voucher_type.to_owned(),
        voucher_no: voucher_no.to_owned(),
        cancelled_sle: plan.cancelled_sle_names.len(),
        reversed_gl,
    })
}

pub(crate) async fn acquire_locks(
    conn: &mut PgConnection,
    locks: &BTreeSet<StockLockKey>,
) -> Result<(), ServerError> {
    for key in locks {
        let lock = format!("{}|{}|{}", key.company, key.item_code, key.warehouse);
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
            .bind(lock)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

pub(crate) async fn load_bins(
    conn: &mut PgConnection,
    company: &str,
    locks: &BTreeSet<StockLockKey>,
) -> Result<StockState, ServerError> {
    let mut state = StockState::new();
    for key in locks {
        let row = sqlx::query(
            "SELECT actual_qty, stock_value, valuation_rate FROM doc_bin \
             WHERE company = $1 AND item_code = $2 AND warehouse = $3 FOR UPDATE",
        )
        .bind(company)
        .bind(&key.item_code)
        .bind(&key.warehouse)
        .fetch_optional(&mut *conn)
        .await?;
        let queue = latest_queue(conn, company, &key.item_code, &key.warehouse).await?;
        let mut bin = match row {
            Some(row) => StockBin {
                item_code: key.item_code.clone(),
                warehouse: key.warehouse.clone(),
                qty: Quantity::new(row.try_get("actual_qty")?),
                stock_value: Money::new(row.try_get("stock_value")?),
                valuation_rate: Money::new(row.try_get("valuation_rate")?),
                queue,
            },
            None => {
                let mut bin = StockBin::new(&key.item_code, &key.warehouse);
                bin.queue = queue;
                bin
            }
        };
        bin.item_code = key.item_code.clone();
        bin.warehouse = key.warehouse.clone();
        state.insert((key.item_code.clone(), key.warehouse.clone()), bin);
    }
    Ok(state)
}

async fn latest_queue(
    conn: &mut PgConnection,
    company: &str,
    item_code: &str,
    warehouse: &str,
) -> Result<Vec<StockQueueLayer>, ServerError> {
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT stock_queue FROM doc_stock_ledger_entry \
         WHERE company = $1 AND item_code = $2 AND warehouse = $3 AND is_cancelled = FALSE \
         ORDER BY posting_date DESC, posting_time DESC, creation DESC, name DESC LIMIT 1",
    )
    .bind(company)
    .bind(item_code)
    .bind(warehouse)
    .fetch_optional(&mut *conn)
    .await?
    .flatten();
    Ok(raw
        .and_then(|text| serde_json::from_str::<Vec<StockQueueLayer>>(&text).ok())
        .unwrap_or_default())
}

pub(crate) async fn is_backdated(
    conn: &mut PgConnection,
    company: &str,
    locks: &BTreeSet<StockLockKey>,
    posting_date: chrono::NaiveDate,
) -> Result<bool, ServerError> {
    for key in locks {
        let latest: Option<chrono::NaiveDate> = sqlx::query_scalar(
            "SELECT MAX(posting_date) FROM doc_stock_ledger_entry \
             WHERE company = $1 AND item_code = $2 AND warehouse = $3 AND is_cancelled = FALSE",
        )
        .bind(company)
        .bind(&key.item_code)
        .bind(&key.warehouse)
        .fetch_one(&mut *conn)
        .await?;
        if latest.is_some_and(|latest| posting_date < latest) {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) async fn insert_sle(
    conn: &mut PgConnection,
    entry: &countimo_stock::StockLedgerEntry,
) -> Result<(), ServerError> {
    sqlx::query(
        "INSERT INTO doc_stock_ledger_entry \
            (name, posting_date, posting_time, item_code, warehouse, voucher_type, voucher_no, \
             voucher_detail_no, actual_qty, qty_after_transaction, incoming_rate, outgoing_rate, \
             valuation_rate, stock_value, stock_value_difference, stock_queue, company, \
             serial_no, batch_no, serial_and_batch_bundle, is_cancelled) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
                 $18, $19, $20, FALSE)",
    )
    .bind(&entry.name)
    .bind(entry.posting_date)
    .bind(entry.posting_time)
    .bind(&entry.item_code)
    .bind(&entry.warehouse)
    .bind(&entry.voucher_type)
    .bind(&entry.voucher_no)
    .bind(&entry.voucher_detail_no)
    .bind(entry.actual_qty.as_decimal())
    .bind(entry.qty_after_transaction.as_decimal())
    .bind(entry.incoming_rate.as_decimal())
    .bind(entry.outgoing_rate.as_decimal())
    .bind(entry.valuation_rate.as_decimal())
    .bind(entry.stock_value.as_decimal())
    .bind(entry.stock_value_difference.as_decimal())
    .bind(serde_json::to_string(&entry.stock_queue).unwrap_or_default())
    .bind(&entry.company)
    .bind(&entry.serial_no)
    .bind(&entry.batch_no)
    .bind(&entry.serial_and_batch_bundle)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Enforces item-master tracking flags before any stock posting: items flagged
/// `has_serial_no` / `has_batch_no` must carry their trace fields (or an opaque
/// serial/batch bundle), and stock reconciliation cannot silently adjust tracked items.
async fn ensure_tracked_items_have_traces(
    conn: &mut PgConnection,
    voucher: &StockVoucherInput,
) -> Result<(), ServerError> {
    let movement_lines: &[StockMovementLine] = match voucher {
        StockVoucherInput::PurchaseReceipt(voucher) => &voucher.lines,
        StockVoucherInput::DeliveryNote(voucher) => &voucher.lines,
        StockVoucherInput::StockEntry(voucher) => &voucher.lines,
        StockVoucherInput::StockReconciliation(_) | StockVoucherInput::LandedCostVoucher(_) => &[],
    };
    let recon_lines: &[StockReconciliationLine] = match voucher {
        StockVoucherInput::StockReconciliation(voucher) => &voucher.lines,
        _ => &[],
    };
    if movement_lines.is_empty() && recon_lines.is_empty() {
        return Ok(());
    }

    let mut item_codes: BTreeSet<String> = movement_lines
        .iter()
        .map(|line| line.item_code.clone())
        .collect();
    item_codes.extend(recon_lines.iter().map(|line| line.item_code.clone()));
    let item_codes: Vec<String> = item_codes.into_iter().collect();

    let rows =
        sqlx::query("SELECT name, has_serial_no, has_batch_no FROM doc_item WHERE name = ANY($1)")
            .bind(&item_codes)
            .fetch_all(&mut *conn)
            .await?;
    let mut tracked: BTreeMap<String, (bool, bool)> = BTreeMap::new();
    for row in rows {
        let name: String = row.try_get("name")?;
        tracked.insert(
            name,
            (row.try_get("has_serial_no")?, row.try_get("has_batch_no")?),
        );
    }

    for line in movement_lines {
        let Some((has_serial_no, has_batch_no)) = tracked.get(&line.item_code) else {
            continue;
        };
        let bundle = line
            .serial_and_batch_bundle
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        let has_serial = bundle
            || line.serial_no.as_deref().is_some_and(|raw| {
                raw.split([',', '\n', '\r'])
                    .any(|serial| !serial.trim().is_empty())
            });
        let has_batch = bundle
            || line
                .batch_no
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty());
        if *has_serial_no && !has_serial {
            return Err(ServerError::Validation(format!(
                "item '{}' wajib memiliki nomor seri (serial_no) sebelum diposting",
                line.item_code
            )));
        }
        if *has_batch_no && !has_batch {
            return Err(ServerError::Validation(format!(
                "item '{}' wajib memiliki nomor batch (batch_no) sebelum diposting",
                line.item_code
            )));
        }
    }

    for line in recon_lines {
        if let Some((has_serial_no, has_batch_no)) = tracked.get(&line.item_code)
            && (*has_serial_no || *has_batch_no)
        {
            return Err(ServerError::Validation(format!(
                "rekonsiliasi stok belum mendukung item ber-serial/batch '{}'",
                line.item_code
            )));
        }
    }
    Ok(())
}

/// Validates trace availability against the net ledger, not row existence.
///
/// Incoming serials must have zero net quantity in the destination warehouse, so a serial
/// delivered earlier can be legitimately received again. Outgoing serials and batches are
/// aggregated per `(item, warehouse, trace)` across all voucher lines before being compared
/// with `SUM(actual_qty)` of non-cancelled SLEs. The caller has already acquired the
/// deterministic warehouse locks, so these checks share the submit transaction's scope.
pub(crate) async fn ensure_serials_available(
    conn: &mut PgConnection,
    company: &str,
    voucher: &StockVoucherInput,
) -> Result<(), ServerError> {
    ensure_tracked_items_have_traces(&mut *conn, voucher).await?;
    let all_lines: &[StockMovementLine] = match voucher {
        StockVoucherInput::PurchaseReceipt(voucher) => &voucher.lines,
        StockVoucherInput::DeliveryNote(voucher) => &voucher.lines,
        StockVoucherInput::StockEntry(voucher) => &voucher.lines,
        StockVoucherInput::StockReconciliation(_) | StockVoucherInput::LandedCostVoucher(_) => &[],
    };

    let mut serial_locks: BTreeSet<(String, String)> = BTreeSet::new();
    for line in all_lines {
        if let Some(raw) = line.serial_no.as_deref() {
            for serial in raw
                .split([',', '\n', '\r'])
                .map(str::trim)
                .filter(|serial| !serial.is_empty())
            {
                serial_locks.insert((line.item_code.clone(), serial.to_owned()));
            }
        }
    }
    for (item_code, serial) in &serial_locks {
        let lock = format!("serial|{company}|{item_code}|{serial}");
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
            .bind(lock)
            .execute(&mut *conn)
            .await?;
    }

    let mut seen_incoming_serials: BTreeSet<(String, String)> = BTreeSet::new();
    let mut batch_requests: BTreeMap<(String, String, String), Decimal> = BTreeMap::new();
    let mut serial_requests: BTreeMap<(String, String, String), Decimal> = BTreeMap::new();

    for line in all_lines {
        let src = line
            .source_warehouse
            .as_deref()
            .filter(|warehouse| !warehouse.is_empty());
        let dst = line
            .target_warehouse
            .as_deref()
            .filter(|warehouse| !warehouse.is_empty());

        if let Some(warehouse) = src {
            if let Some(batch_no) = line.batch_no.as_deref().filter(|batch| !batch.is_empty()) {
                *batch_requests
                    .entry((
                        line.item_code.clone(),
                        warehouse.to_owned(),
                        batch_no.to_owned(),
                    ))
                    .or_insert(Decimal::ZERO) += line.qty.as_decimal();
            }
            if let Some(raw) = line.serial_no.as_deref() {
                for serial in raw
                    .split([',', '\n', '\r'])
                    .map(str::trim)
                    .filter(|serial| !serial.is_empty())
                {
                    *serial_requests
                        .entry((
                            line.item_code.clone(),
                            warehouse.to_owned(),
                            serial.to_owned(),
                        ))
                        .or_insert(Decimal::ZERO) += Decimal::ONE;
                }
            }
        } else if let Some(raw) = line.serial_no.as_deref() {
            for serial in raw
                .split([',', '\n', '\r'])
                .map(str::trim)
                .filter(|serial| !serial.is_empty())
            {
                if !seen_incoming_serials.insert((line.item_code.clone(), serial.to_owned())) {
                    return Err(ServerError::Validation(format!(
                        "serial '{serial}' duplikat pada voucher yang sama"
                    )));
                }
                let Some(warehouse) = dst else {
                    continue;
                };
                let held: Decimal = sqlx::query_scalar(
                    "SELECT COALESCE(SUM(actual_qty), 0) FROM doc_stock_ledger_entry \
                     WHERE company = $1 AND item_code = $2 AND serial_no = $3 \
                       AND is_cancelled = FALSE",
                )
                .bind(company)
                .bind(&line.item_code)
                .bind(serial)
                .fetch_one(&mut *conn)
                .await?;
                if !held.is_zero() {
                    return Err(ServerError::Validation(format!(
                        "serial '{serial}' masih memiliki stok aktif di perusahaan ini (termasuk gudang {warehouse})"
                    )));
                }
            }
        }
    }
    for ((item_code, warehouse, batch_no), requested) in batch_requests {
        let available: Decimal = sqlx::query_scalar(
            "SELECT COALESCE(SUM(actual_qty), 0) FROM doc_stock_ledger_entry \
             WHERE company = $1 AND item_code = $2 AND warehouse = $3 AND batch_no = $4 \
               AND is_cancelled = FALSE",
        )
        .bind(company)
        .bind(&item_code)
        .bind(&warehouse)
        .bind(&batch_no)
        .fetch_one(&mut *conn)
        .await?;
        if available < requested {
            return Err(ServerError::Validation(format!(
                "batch '{batch_no}' untuk {item_code} di gudang {warehouse} tidak mencukupi: \
                 diminta {requested}, tersedia {available}"
            )));
        }
    }
    for ((item_code, warehouse, serial_no), requested) in serial_requests {
        let available: Decimal = sqlx::query_scalar(
            "SELECT COALESCE(SUM(actual_qty), 0) FROM doc_stock_ledger_entry \
             WHERE company = $1 AND item_code = $2 AND warehouse = $3 AND serial_no = $4 \
               AND is_cancelled = FALSE",
        )
        .bind(company)
        .bind(&item_code)
        .bind(&warehouse)
        .bind(&serial_no)
        .fetch_one(&mut *conn)
        .await?;
        if available < requested {
            return Err(ServerError::Validation(format!(
                "serial '{serial_no}' untuk {item_code} di gudang {warehouse} tidak mencukupi: \
                 diminta {requested}, tersedia {available}"
            )));
        }
    }
    Ok(())
}

pub(crate) async fn apply_bins(
    conn: &mut PgConnection,
    company: &str,
    locks: &BTreeSet<StockLockKey>,
    state: &StockState,
) -> Result<(), ServerError> {
    for key in locks {
        let Some(bin) = state.get(&(key.item_code.clone(), key.warehouse.clone())) else {
            continue;
        };
        let updated = sqlx::query(
            "UPDATE doc_bin SET actual_qty = $1, valuation_rate = $2, stock_value = $3, \
                    modified = NOW() \
             WHERE company = $4 AND item_code = $5 AND warehouse = $6",
        )
        .bind(bin.qty.as_decimal())
        .bind(bin.valuation_rate.as_decimal())
        .bind(bin.stock_value.as_decimal())
        .bind(company)
        .bind(&key.item_code)
        .bind(&key.warehouse)
        .execute(&mut *conn)
        .await?;
        if updated.rows_affected() == 0 {
            let name: String = format!("BIN-{}-{}-{}", company, key.item_code, key.warehouse)
                .chars()
                .take(140)
                .collect();
            sqlx::query(
                "INSERT INTO doc_bin \
                    (name, company, item_code, warehouse, actual_qty, valuation_rate, stock_value) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(name)
            .bind(company)
            .bind(&key.item_code)
            .bind(&key.warehouse)
            .bind(bin.qty.as_decimal())
            .bind(bin.valuation_rate.as_decimal())
            .bind(bin.stock_value.as_decimal())
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

pub(crate) async fn enqueue_repost(
    conn: &mut PgConnection,
    voucher: &StockVoucherInput,
    locks: &BTreeSet<StockLockKey>,
) -> Result<usize, ServerError> {
    let mut queued = 0;
    for (index, key) in locks.iter().enumerate() {
        let name: String = format!("RIV-{}-{index}", voucher.voucher_no())
            .chars()
            .take(140)
            .collect();
        sqlx::query(
            "INSERT INTO doc_repost_item_valuation \
                (name, company, item_code, warehouse, posting_date, posting_time, status, \
                 based_on, voucher_type, voucher_no, creation) \
             VALUES ($1, $2, $3, $4, $5, '08:00'::time, 'Queued', 'Item and Warehouse', $6, $7, \
                     NOW())",
        )
        .bind(name)
        .bind(&key.company)
        .bind(&key.item_code)
        .bind(&key.warehouse)
        .bind(voucher.posting_date())
        .bind(voucher.voucher_type())
        .bind(voucher.voucher_no())
        .execute(&mut *conn)
        .await?;
        queued += 1;
    }
    Ok(queued)
}

async fn load_sles_for_voucher(
    conn: &mut PgConnection,
    company: &str,
    voucher_no: &str,
) -> Result<Vec<StockLedgerEntry>, ServerError> {
    let rows = sqlx::query(
        "SELECT name, company, item_code, warehouse, posting_date, posting_time, \
                (EXTRACT(EPOCH FROM creation) * 1000000)::bigint AS creation_us, voucher_type, \
                voucher_no, voucher_detail_no, actual_qty, qty_after_transaction, incoming_rate, \
                outgoing_rate, valuation_rate, stock_value, stock_value_difference, stock_queue, \
                project, serial_no, batch_no, serial_and_batch_bundle, is_cancelled \
         FROM doc_stock_ledger_entry \
         WHERE company = $1 AND voucher_no = $2 AND is_cancelled = FALSE \
         ORDER BY posting_date, posting_time, creation, name",
    )
    .bind(company)
    .bind(voucher_no)
    .fetch_all(&mut *conn)
    .await?;
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(posting_date) = row.try_get::<Option<NaiveDate>, _>("posting_date")? else {
            continue;
        };
        let queue: Option<String> = row.try_get("stock_queue")?;
        entries.push(StockLedgerEntry {
            name: row.try_get("name")?,
            company: row.try_get("company")?,
            item_code: row.try_get("item_code")?,
            warehouse: row.try_get("warehouse")?,
            posting_date,
            posting_time: row
                .try_get::<Option<NaiveTime>, _>("posting_time")?
                .unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap()),
            creation: row.try_get::<i64, _>("creation_us")?.max(0) as u64,
            voucher_type: row
                .try_get::<Option<String>, _>("voucher_type")?
                .unwrap_or_default(),
            voucher_no: row
                .try_get::<Option<String>, _>("voucher_no")?
                .unwrap_or_default(),
            voucher_detail_no: row.try_get("voucher_detail_no")?,
            purpose: None,
            actual_qty: Quantity::new(row.try_get("actual_qty")?),
            qty_after_transaction: Quantity::new(row.try_get("qty_after_transaction")?),
            incoming_rate: Money::new(row.try_get("incoming_rate")?),
            outgoing_rate: Money::new(row.try_get("outgoing_rate")?),
            valuation_rate: Money::new(row.try_get("valuation_rate")?),
            stock_value: Money::new(row.try_get("stock_value")?),
            stock_value_difference: Money::new(row.try_get("stock_value_difference")?),
            stock_queue: queue
                .and_then(|text| serde_json::from_str::<Vec<StockQueueLayer>>(&text).ok())
                .unwrap_or_default(),
            cost_center: None,
            project: row.try_get("project")?,
            serial_no: row.try_get("serial_no")?,
            batch_no: row.try_get("batch_no")?,
            serial_and_batch_bundle: row.try_get("serial_and_batch_bundle")?,
            is_cancelled: row.try_get("is_cancelled")?,
        });
    }
    Ok(entries)
}

async fn load_existing_gl(
    conn: &mut PgConnection,
    company: &str,
    voucher_no: &str,
) -> Result<Vec<ExistingGlEntry>, ServerError> {
    let rows = sqlx::query(
        "SELECT name, posting_date, transaction_date, fiscal_year, due_date, company, account, \
                account_currency, against, party_type, party, voucher_type, voucher_no, \
                voucher_subtype, voucher_detail_no, against_voucher_type, against_voucher, \
                transaction_currency, transaction_exchange_rate, \
                reporting_currency_exchange_rate, debit, credit, \
                debit_in_account_currency, credit_in_account_currency, \
                debit_in_transaction_currency, credit_in_transaction_currency, \
                debit_in_reporting_currency, credit_in_reporting_currency, cost_center, project, \
                finance_book, is_opening, is_advance, is_cancelled, remarks \
         FROM doc_gl_entry \
         WHERE company = $1 AND against_voucher = $2 AND is_cancelled = FALSE \
         ORDER BY name",
    )
    .bind(company)
    .bind(voucher_no)
    .fetch_all(&mut *conn)
    .await?;
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(posting_date) = row.try_get::<Option<NaiveDate>, _>("posting_date")? else {
            continue;
        };
        let id: String = row.try_get("name")?;
        entries.push(ExistingGlEntry {
            id,
            entry: PlannedGlEntry {
                posting_date,
                transaction_date: row.try_get("transaction_date")?,
                fiscal_year: row.try_get("fiscal_year")?,
                due_date: row.try_get("due_date")?,
                company: row.try_get("company")?,
                account: row.try_get("account")?,
                account_currency: row
                    .try_get::<Option<String>, _>("account_currency")?
                    .unwrap_or_else(|| "IDR".to_owned()),
                against: row.try_get("against")?,
                party_type: row.try_get("party_type")?,
                party: row.try_get("party")?,
                voucher_type: row
                    .try_get::<Option<String>, _>("voucher_type")?
                    .unwrap_or_default(),
                voucher_no: row
                    .try_get::<Option<String>, _>("voucher_no")?
                    .unwrap_or_default(),
                voucher_subtype: row.try_get("voucher_subtype")?,
                voucher_detail_no: row.try_get("voucher_detail_no")?,
                against_voucher_type: row.try_get("against_voucher_type")?,
                against_voucher: row.try_get("against_voucher")?,
                transaction_currency: row
                    .try_get::<Option<String>, _>("transaction_currency")?
                    .unwrap_or_else(|| "IDR".to_owned()),
                transaction_exchange_rate: row.try_get("transaction_exchange_rate")?,
                reporting_currency_exchange_rate: row
                    .try_get("reporting_currency_exchange_rate")?,
                debit: row.try_get("debit")?,
                credit: row.try_get("credit")?,
                debit_in_account_currency: row.try_get("debit_in_account_currency")?,
                credit_in_account_currency: row.try_get("credit_in_account_currency")?,
                debit_in_transaction_currency: row.try_get("debit_in_transaction_currency")?,
                credit_in_transaction_currency: row.try_get("credit_in_transaction_currency")?,
                debit_in_reporting_currency: row.try_get("debit_in_reporting_currency")?,
                credit_in_reporting_currency: row.try_get("credit_in_reporting_currency")?,
                cost_center: row.try_get("cost_center")?,
                project: row.try_get("project")?,
                finance_book: row.try_get("finance_book")?,
                is_opening: yes_no(row.try_get::<Option<String>, _>("is_opening")?),
                is_advance: yes_no(row.try_get::<Option<String>, _>("is_advance")?),
                is_cancelled: row.try_get("is_cancelled")?,
                remarks: row.try_get("remarks")?,
            },
        });
    }
    Ok(entries)
}

fn yes_no(value: Option<String>) -> YesNoFlag {
    match value.as_deref() {
        Some("Yes") => YesNoFlag::Yes,
        _ => YesNoFlag::No,
    }
}

pub(crate) async fn apply_single_bin(
    conn: &mut PgConnection,
    company: &str,
    item_code: &str,
    warehouse: &str,
    bin: &StockBin,
) -> Result<(), ServerError> {
    let updated = sqlx::query(
        "UPDATE doc_bin SET actual_qty = $1, valuation_rate = $2, stock_value = $3, \
                modified = NOW() \
         WHERE company = $4 AND item_code = $5 AND warehouse = $6",
    )
    .bind(bin.qty.as_decimal())
    .bind(bin.valuation_rate.as_decimal())
    .bind(bin.stock_value.as_decimal())
    .bind(company)
    .bind(item_code)
    .bind(warehouse)
    .execute(&mut *conn)
    .await?;
    if updated.rows_affected() == 0 {
        let name: String = format!("BIN-{}-{item_code}-{warehouse}", company)
            .chars()
            .take(140)
            .collect();
        sqlx::query(
            "INSERT INTO doc_bin \
                (name, company, item_code, warehouse, actual_qty, valuation_rate, stock_value) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(name)
        .bind(company)
        .bind(item_code)
        .bind(warehouse)
        .bind(bin.qty.as_decimal())
        .bind(bin.valuation_rate.as_decimal())
        .bind(bin.stock_value.as_decimal())
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// `POST /api/v1/stock/vouchers/submit` body.
#[derive(Debug, Clone, Deserialize)]
pub struct SubmitStockRequest {
    pub company: String,
    pub voucher: StockVoucherInput,
}

/// Router for interactive stock lifecycle (typed + generic document paths).
pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/stock/vouchers/submit", post(submit_stock))
        .route("/api/v1/docs/{slug}/{name}/submit", post(submit_document))
        .route("/api/v1/docs/{slug}/{name}/cancel", post(cancel_document))
        .route("/api/v1/docs/{slug}/{name}/amend", post(amend_document))
        .route(
            "/api/v1/bank-transactions/{name}/reconcile",
            post(reconcile_bank_transaction_handler),
        )
}

pub(crate) async fn ensure_policy(
    state: &AppState,
    principal: &AuthPrincipal,
    slug: &str,
    action: PermissionAction,
) -> Result<(), ServerError> {
    let parsed =
        DoctypeSlug::parse(slug).map_err(|err| ServerError::Validation(err.to_string()))?;
    let spec = state
        .registry
        .get(parsed.as_str())
        .ok_or_else(|| ServerError::NotFound(format!("DocType '{slug}' tidak ditemukan")))?;
    authz::authorize_doctype_action(state, principal, spec, action).await?;
    Ok(())
}

/// `POST /api/v1/docs/{slug}/{name}/submit` — reads stored rows, posts, sets `docstatus=1`.
async fn submit_document(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let outcome = submit_generic_document(&state, &principal, &slug, &name).await?;
    Ok(Json(json!(outcome)))
}

/// `POST /api/v1/docs/{slug}/{name}/cancel` — dual-mark postings and sets `docstatus=2`.
async fn cancel_document(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let outcome = cancel_generic_document(&state, &principal, &slug, &name).await?;
    Ok(Json(json!(outcome)))
}

/// `POST /api/v1/docs/{slug}/{name}/amend` — clone a cancelled doc into a new draft.
async fn amend_document(
    State(state): State<AppState>,
    Path((slug, name)): Path<(String, String)>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(
        amend_stored_document(&state, &principal, &slug, &name).await?,
    ))
}

async fn submit_stock(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<SubmitStockRequest>,
) -> Result<Json<Value>, ServerError> {
    let engine = DocumentLifecycleEngine::new(state.pool.clone());
    let outcome = engine
        .submit_stock(&principal, &body.company, &body.voucher)
        .await?;
    Ok(Json(json!(outcome)))
}

#[derive(Debug, Clone, Deserialize)]
pub struct BankReconcileRequest {
    pub status: String,
}

/// Updates reconciliation state (`Reconciled` / `Unreconciled`) on a draft or submitted
/// `Bank Transaction`, keeping `allocated_amount` and `unallocated_amount` consistent.
pub async fn reconcile_bank_transaction(
    state: &AppState,
    principal: &AuthPrincipal,
    name: &str,
    status: &str,
) -> Result<Value, ServerError> {
    if status != "Reconciled" && status != "Unreconciled" {
        return Err(ServerError::Validation(format!(
            "status rekonsiliasi '{status}' tidak valid (harus Reconciled atau Unreconciled)"
        )));
    }
    ensure_policy(
        state,
        principal,
        "bank_transaction",
        PermissionAction::Write,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let row = sqlx::query(
        "SELECT company, docstatus, deposit, withdrawal \
         FROM doc_bank_transaction WHERE name = $1 FOR UPDATE",
    )
    .bind(name)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Transaksi Bank '{name}' tidak ditemukan")))?;

    let company: Option<String> = row.try_get("company")?;
    if let Some(c) = company.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
        ensure_company_allowed(principal, c)?;
    }
    let docstatus: i16 = row.try_get("docstatus")?;
    if docstatus == 2 {
        return Err(ServerError::Conflict(format!(
            "Transaksi Bank '{name}' sudah dibatalkan dan tidak dapat direkonsiliasi"
        )));
    }
    let deposit: Decimal = row.try_get("deposit")?;
    let withdrawal: Decimal = row.try_get("withdrawal")?;
    let magnitude = deposit + withdrawal;
    let (allocated, unallocated) = if status == "Reconciled" {
        (magnitude, Decimal::ZERO)
    } else {
        (Decimal::ZERO, magnitude)
    };
    sqlx::query(
        "UPDATE doc_bank_transaction \
         SET status = $2, allocated_amount = $3, unallocated_amount = $4, \
             modified = NOW(), modified_by = $5 \
         WHERE name = $1",
    )
    .bind(name)
    .bind(status)
    .bind(allocated)
    .bind(unallocated)
    .bind(&principal.user_id)
    .execute(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    Ok(json!({
        "name": name,
        "status": status,
        "allocated_amount": allocated.to_string(),
        "unallocated_amount": unallocated.to_string(),
    }))
}

async fn reconcile_bank_transaction_handler(
    State(state): State<AppState>,
    Path(name): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<BankReconcileRequest>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(
        reconcile_bank_transaction(&state, &principal, &name, body.status.trim()).await?,
    ))
}
