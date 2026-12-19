//! Subcontracting (maklon keluar) lifecycle and draft mappers (`Tahap 3-B`).
//!
//! `purchase_order` → `subcontracting_order` → `subcontracting_receipt`.
//! Submitting a subcontracting order transfers raw materials from the source
//! warehouse to the supplier warehouse. Submitting a receipt consumes those raw
//! materials at the supplier warehouse and receives finished goods valued at
//! FIFO/MA material cost plus the service fee, posting balanced GL entries via
//! `StockEngine` and `LedgerEngine`.

use chrono::{NaiveDate, Utc};
use countimo_ledger::{
    JournalEntryLine, JournalEntryVoucher, LedgerAccountKind, LedgerEngine, LedgerVoucherInput,
};
use countimo_manufacturing::ManufacturingEngine;
use countimo_rbac::AuthorizedTx;
use countimo_stock::{
    StockContext, StockEngine, StockEntryVoucher, StockLockKey, StockMovementLine,
    StockVoucherInput,
};
use countimo_types::{AuthPrincipal, CountimoError, Money, PermissionAction, StockEntryPurpose};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use std::collections::BTreeSet;

use crate::AppState;
use crate::ServerError;
use crate::ledger_lifecycle_routes::{
    PostingCounts, cancel_posting_artifacts, load_ledger_context,
};
use crate::lifecycle::{
    CancelOutcome, SubmitOutcome, acquire_locks, apply_bins, enqueue_repost,
    ensure_company_allowed, ensure_policy, ensure_serials_available, insert_sle, is_backdated,
    load_bins,
};
use crate::mappers_routes::{MapperRequest, load_bom_graph};
use crate::repost_worker::insert_gl_entry;

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

fn ledger_error(err: countimo_ledger::LedgerError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn stock_error(err: countimo_stock::StockError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn manufacturing_error(err: countimo_manufacturing::ManufacturingError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

pub(crate) fn is_subcontracting_voucher_slug(slug: &str) -> bool {
    matches!(slug, "subcontracting_order" | "subcontracting_receipt")
}

fn parent_table_for_slug(slug: &str) -> &'static str {
    match slug {
        "subcontracting_order" => "doc_subcontracting_order",
        "subcontracting_receipt" => "doc_subcontracting_receipt",
        other => panic!("slug subkontrak tidak dikenal: {other}"),
    }
}

fn voucher_type_for_slug(slug: &str) -> &'static str {
    match slug {
        "subcontracting_order" => "Subcontracting Order",
        "subcontracting_receipt" => "Subcontracting Receipt",
        other => panic!("slug subkontrak tidak dikenal: {other}"),
    }
}

fn date_expr_for_slug(slug: &str) -> &'static str {
    match slug {
        "subcontracting_order" => "transaction_date",
        "subcontracting_receipt" => "posting_date",
        other => panic!("slug subkontrak tidak dikenal: {other}"),
    }
}

async fn load_company_status(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
) -> Result<(String, Option<NaiveDate>, i16), ServerError> {
    let table = parent_table_for_slug(slug);
    let date_expr = date_expr_for_slug(slug);
    let row = sqlx::query(&format!(
        "SELECT company, {date_expr} AS doc_date, docstatus FROM \"{table}\" \
         WHERE name = $1 FOR UPDATE"
    ))
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
    let company: Option<String> = row.try_get("company")?;
    let company =
        company.ok_or_else(|| validation(format!("dokumen '{name}' tidak memiliki company")))?;
    Ok((company, row.try_get("doc_date")?, row.try_get("docstatus")?))
}

async fn set_docstatus(
    conn: &mut PgConnection,
    table: &str,
    name: &str,
    docstatus: i16,
    modified_by: &str,
) -> Result<(), ServerError> {
    sqlx::query(&format!(
        "UPDATE \"{table}\" SET docstatus = $2, modified = NOW(), modified_by = $3 WHERE name = $1"
    ))
    .bind(name)
    .bind(docstatus)
    .bind(modified_by)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

async fn plan_and_persist_stock(
    conn: &mut PgConnection,
    company: &str,
    voucher: &StockVoucherInput,
    ctx: &StockContext,
    gl_prefix: Option<&str>,
) -> Result<PostingCounts, ServerError> {
    let locks = StockEngine.lock_keys_for(std::slice::from_ref(voucher), company);
    if locks.is_empty() {
        return Err(validation(
            "dokumen subkontrak tidak menyentuh gudang mana pun",
        ));
    }
    acquire_locks(&mut *conn, &locks).await?;
    ensure_serials_available(&mut *conn, company, voucher).await?;
    let initial = load_bins(&mut *conn, company, &locks).await?;
    let backdated = is_backdated(&mut *conn, company, &locks, voucher.posting_date()).await?;
    let plan = StockEngine
        .plan_submit(voucher, ctx, &initial)
        .map_err(stock_error)?;
    for entry in &plan.stock_ledger_entries {
        insert_sle(&mut *conn, entry).await?;
    }
    apply_bins(&mut *conn, company, &locks, &plan.resulting_state).await?;
    let mut gl_entries = 0usize;
    if let (Some(prefix), Some(gl)) = (gl_prefix, &plan.ledger_posting_plan) {
        for (index, entry) in gl.gl_entries.iter().enumerate() {
            insert_gl_entry(&mut *conn, prefix, index, entry).await?;
            gl_entries += 1;
        }
    }
    let repost_queued = if backdated {
        enqueue_repost(&mut *conn, voucher, &locks).await?
    } else {
        0
    };
    Ok(PostingCounts {
        gl_entries,
        stock_ledger_entries: plan.stock_ledger_entries.len(),
        repost_queued,
    })
}

/// Submits a subcontracting order or receipt inside the caller's transaction.
pub(crate) async fn submit_subcontracting_voucher_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    let (company, doc_date, docstatus) = load_company_status(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &company)?;
    if docstatus != 0 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {docstatus} (harus draft)"
        )));
    }
    let voucher_type = voucher_type_for_slug(slug);
    let posting_date = doc_date.unwrap_or_else(|| Utc::now().date_naive());
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;
    let counts = match slug {
        "subcontracting_order" => {
            submit_subcontracting_order(&mut *conn, &company, name, posting_date, &ctx).await?
        }
        "subcontracting_receipt" => {
            submit_subcontracting_receipt(&mut *conn, &company, name, posting_date, &ctx).await?
        }
        _ => unreachable!("slug subkontrak sudah disaring"),
    };
    set_docstatus(
        &mut *conn,
        parent_table_for_slug(slug),
        name,
        1,
        &principal.user_id,
    )
    .await?;
    Ok(SubmitOutcome {
        voucher_type: voucher_type.to_owned(),
        voucher_no: name.to_owned(),
        stock_ledger_entries: counts.stock_ledger_entries,
        gl_entries: counts.gl_entries,
        repost_queued: counts.repost_queued,
    })
}

/// Cancels a subcontracting order or receipt inside the caller's transaction.
pub(crate) async fn cancel_subcontracting_voucher_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let (company, doc_date, docstatus) = load_company_status(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &company)?;
    if docstatus != 1 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {docstatus} (harus submitted)"
        )));
    }
    let voucher_type = voucher_type_for_slug(slug);
    let posting_date = doc_date.unwrap_or_else(|| Utc::now().date_naive());
    let ctx = load_ledger_context(&mut *conn, &company, posting_date, principal).await?;
    let prefix = format!("CANCEL-SUB-{name}");
    let artifacts = match slug {
        "subcontracting_order" => {
            let artifacts = cancel_posting_artifacts(
                &mut *conn,
                &company,
                &ctx,
                &[name.to_owned()],
                &[name.to_owned()],
                &[],
                &prefix,
                true,
            )
            .await?;
            sqlx::query(
                "UPDATE doc_subcontracting_order_supplied_item \
                 SET total_supplied_qty = 0, modified = NOW() WHERE parent = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
            sqlx::query(
                "UPDATE doc_subcontracting_order SET status = 'Cancelled', modified = NOW() \
                 WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
            artifacts
        }
        "subcontracting_receipt" => {
            let service_voucher = name.to_owned();
            let consume_sle = format!("{name}-CONSUME");
            let manufacture_sle = format!("{name}-MFG");
            let consume_gl = format!("STK-{name}-CONSUME");
            let manufacture_gl = format!("STK-{name}-MFG");
            let artifacts = cancel_posting_artifacts(
                &mut *conn,
                &company,
                &ctx,
                &[consume_sle, manufacture_sle],
                &[service_voucher, consume_gl, manufacture_gl],
                &[name.to_owned()],
                &prefix,
                false,
            )
            .await?;
            revert_receipt_order_progress(&mut *conn, name).await?;
            sqlx::query(
                "UPDATE doc_subcontracting_receipt SET status = 'Cancelled', modified = NOW() \
                 WHERE name = $1",
            )
            .bind(name)
            .execute(&mut *conn)
            .await?;
            artifacts
        }
        _ => unreachable!("slug subkontrak sudah disaring"),
    };
    set_docstatus(
        &mut *conn,
        parent_table_for_slug(slug),
        name,
        2,
        &principal.user_id,
    )
    .await?;
    Ok(CancelOutcome {
        voucher_type: voucher_type.to_owned(),
        voucher_no: name.to_owned(),
        cancelled_sle: artifacts.cancelled_sle,
        reversed_gl: artifacts.reversed_gl,
    })
}

async fn submit_subcontracting_order(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT supplier_warehouse, set_warehouse, cost_center, project \
         FROM doc_subcontracting_order WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| {
        ServerError::NotFound(format!("Subcontracting Order '{name}' tidak ditemukan"))
    })?;
    let supplier_warehouse = nonempty(header.try_get("supplier_warehouse")?)
        .ok_or_else(|| validation("supplier_warehouse Subcontracting Order wajib diisi"))?;
    let company_default_warehouse: Option<String> =
        sqlx::query_scalar("SELECT default_warehouse FROM doc_company WHERE name = $1")
            .bind(company)
            .fetch_optional(&mut *conn)
            .await?
            .flatten()
            .and_then(|value: String| nonempty(Some(value)));
    let header_warehouse = nonempty(header.try_get("set_warehouse")?).or(company_default_warehouse);
    let cost_center = nonempty(header.try_get("cost_center")?);
    let project = nonempty(header.try_get("project")?);

    let rows = sqlx::query(
        "SELECT name, rm_item_code, required_qty, supplied_qty, reserve_warehouse \
         FROM doc_subcontracting_order_supplied_item \
         WHERE parent = $1 ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let mut movements = Vec::new();
    let mut supplied_rows = Vec::new();
    for row in rows {
        let row_name: String = row.try_get("name")?;
        let rm_item_code = nonempty(row.try_get("rm_item_code")?).ok_or_else(|| {
            validation("supplied item Subcontracting Order wajib memiliki rm_item_code")
        })?;
        let supplied_qty: Decimal = row.try_get("supplied_qty")?;
        let required_qty: Decimal = row.try_get("required_qty")?;
        let qty = if supplied_qty > Decimal::ZERO {
            supplied_qty
        } else {
            required_qty
        };
        if qty <= Decimal::ZERO {
            continue;
        }
        let source_warehouse = nonempty(row.try_get("reserve_warehouse")?)
            .or_else(|| header_warehouse.clone())
            .ok_or_else(|| {
                validation(format!(
                    "bahan baku '{rm_item_code}' memerlukan reserve_warehouse atau set_warehouse"
                ))
            })?;
        let mut movement = StockMovementLine::new(&rm_item_code, qty);
        movement.source_warehouse = Some(source_warehouse);
        movement.target_warehouse = Some(supplier_warehouse.clone());
        movement.cost_center = cost_center.clone();
        movement.project = project.clone();
        movements.push(movement);
        supplied_rows.push((row_name, qty));
    }

    let mut counts = PostingCounts::default();
    if !movements.is_empty() {
        let voucher = StockVoucherInput::StockEntry(StockEntryVoucher {
            voucher_no: name.to_owned(),
            posting_date,
            purpose: StockEntryPurpose::MaterialTransfer,
            lines: movements,
        });
        counts = plan_and_persist_stock(conn, company, &voucher, ctx, None).await?;
    }
    for (row_name, qty) in supplied_rows {
        sqlx::query(
            "UPDATE doc_subcontracting_order_supplied_item \
             SET supplied_qty = $2, total_supplied_qty = $2, modified = NOW() \
             WHERE name = $1",
        )
        .bind(&row_name)
        .bind(qty)
        .execute(&mut *conn)
        .await?;
    }
    sqlx::query(
        "UPDATE doc_subcontracting_order SET status = 'Material Transferred', modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .execute(&mut *conn)
    .await?;
    Ok(counts)
}

struct ReceiptItem {
    name: String,
    item_code: String,
    qty: Decimal,
    service_cost_per_qty: Decimal,
    additional_cost_per_qty: Decimal,
    warehouse: String,
    service_expense_account: Option<String>,
    expense_account: Option<String>,
    subcontracting_order_item: Option<String>,
}

struct ReceiptSupplied {
    rm_item_code: String,
    consumed_qty: Decimal,
    reference_name: Option<String>,
}

async fn submit_subcontracting_receipt(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
    posting_date: NaiveDate,
    ctx: &StockContext,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT supplier_warehouse, set_warehouse, cost_center, project, is_return \
         FROM doc_subcontracting_receipt WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| {
        ServerError::NotFound(format!("Subcontracting Receipt '{name}' tidak ditemukan"))
    })?;
    if header.try_get::<bool, _>("is_return")? {
        return Err(validation(
            "retur Subcontracting Receipt belum didukung melalui lifecycle generik",
        ));
    }
    let supplier_warehouse = nonempty(header.try_get("supplier_warehouse")?)
        .ok_or_else(|| validation("supplier_warehouse Subcontracting Receipt wajib diisi"))?;
    let set_warehouse = nonempty(header.try_get("set_warehouse")?);
    let cost_center = nonempty(header.try_get("cost_center")?);
    let project = nonempty(header.try_get("project")?);

    let item_rows = sqlx::query(
        "SELECT name, item_code, received_qty, qty, service_cost_per_qty, \
                additional_cost_per_qty, warehouse, service_expense_account, expense_account, \
                subcontracting_order_item \
         FROM doc_subcontracting_receipt_item \
         WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    if item_rows.is_empty() {
        return Err(validation(
            "Subcontracting Receipt harus memiliki minimal satu item",
        ));
    }
    let mut items = Vec::with_capacity(item_rows.len());
    for row in item_rows {
        let item_code = nonempty(row.try_get("item_code")?).ok_or_else(|| {
            validation("baris item Subcontracting Receipt wajib memiliki item_code")
        })?;
        let received_qty: Decimal = row.try_get("received_qty")?;
        let qty: Decimal = row.try_get("qty")?;
        let fg_qty = if received_qty > Decimal::ZERO {
            received_qty
        } else {
            qty
        };
        if fg_qty <= Decimal::ZERO {
            return Err(validation(format!(
                "kuantitas barang jadi '{item_code}' harus lebih besar dari 0"
            )));
        }
        let warehouse = nonempty(row.try_get("warehouse")?)
            .or_else(|| set_warehouse.clone())
            .ok_or_else(|| validation(format!("item '{item_code}' memerlukan gudang tujuan")))?;
        let service_cost: Decimal = row.try_get("service_cost_per_qty")?;
        let additional_cost: Decimal = row.try_get("additional_cost_per_qty")?;
        items.push(ReceiptItem {
            name: row.try_get("name")?,
            item_code,
            qty: fg_qty,
            service_cost_per_qty: if service_cost > Decimal::ZERO {
                service_cost
            } else {
                Decimal::ZERO
            },
            additional_cost_per_qty: additional_cost.max(Decimal::ZERO),
            warehouse,
            service_expense_account: nonempty(row.try_get("service_expense_account")?),
            expense_account: nonempty(row.try_get("expense_account")?),
            subcontracting_order_item: nonempty(row.try_get("subcontracting_order_item")?),
        });
    }

    let supplied_rows = sqlx::query(
        "SELECT rm_item_code, consumed_qty, required_qty, reference_name \
         FROM doc_subcontracting_receipt_supplied_item \
         WHERE parent = $1 ORDER BY idx, name",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    let mut supplied = Vec::with_capacity(supplied_rows.len());
    for row in supplied_rows {
        let rm_item_code = nonempty(row.try_get("rm_item_code")?).ok_or_else(|| {
            validation("supplied item Subcontracting Receipt wajib memiliki rm_item_code")
        })?;
        let consumed_qty: Decimal = row.try_get("consumed_qty")?;
        let required_qty: Decimal = row.try_get("required_qty")?;
        let qty = if consumed_qty > Decimal::ZERO {
            consumed_qty
        } else {
            required_qty
        };
        if qty <= Decimal::ZERO {
            continue;
        }
        supplied.push(ReceiptSupplied {
            rm_item_code,
            consumed_qty: qty,
            reference_name: nonempty(row.try_get("reference_name")?),
        });
    }

    let service_account = items
        .iter()
        .find_map(|item| {
            item.service_expense_account
                .clone()
                .or_else(|| item.expense_account.clone())
        })
        .or_else(|| {
            ctx.ledger
                .accounts
                .values()
                .find(|meta| {
                    meta.kind == LedgerAccountKind::Expense && !meta.is_group && !meta.disabled
                })
                .map(|meta| meta.name.clone())
        })
        .ok_or_else(|| {
            validation(format!(
                "akun beban jasa maklon belum dikonfigurasi untuk company '{company}'"
            ))
        })?;

    let total_fg_qty: Decimal = items.iter().map(|item| item.qty).sum();
    let total_service_cost: Decimal = items
        .iter()
        .map(|item| item.qty * (item.service_cost_per_qty + item.additional_cost_per_qty))
        .sum();

    // Build raw-material consumption entry (at supplier warehouse).
    let mut consumption_lines = Vec::new();
    for (index, raw) in supplied.iter().enumerate() {
        let mut movement = StockMovementLine::new(&raw.rm_item_code, raw.consumed_qty);
        movement.source_warehouse = Some(supplier_warehouse.clone());
        movement.cost_center = cost_center.clone();
        movement.project = project.clone();
        let _ = index;
        consumption_lines.push(movement);
    }
    let consumption_voucher = (!consumption_lines.is_empty()).then(|| {
        StockVoucherInput::StockEntry(StockEntryVoucher {
            voucher_no: format!("{name}-CONSUME"),
            posting_date,
            purpose: StockEntryPurpose::MaterialConsumptionForManufacture,
            lines: consumption_lines,
        })
    });

    let mut locks: BTreeSet<StockLockKey> = BTreeSet::new();
    if let Some(voucher) = &consumption_voucher {
        locks.extend(StockEngine.lock_keys_for(std::slice::from_ref(voucher), company));
    }
    for item in &items {
        locks.insert(StockLockKey {
            company: company.to_owned(),
            item_code: item.item_code.clone(),
            warehouse: item.warehouse.clone(),
            serial_and_batch_bundle: None,
        });
    }
    if locks.is_empty() {
        return Err(validation(
            "Subcontracting Receipt tidak menyentuh gudang mana pun",
        ));
    }
    acquire_locks(&mut *conn, &locks).await?;
    if let Some(voucher) = &consumption_voucher {
        ensure_serials_available(&mut *conn, company, voucher).await?;
    }
    let initial = load_bins(&mut *conn, company, &locks).await?;
    let backdated = is_backdated(&mut *conn, company, &locks, posting_date).await?;

    let (consumption_plan, raw_total, after_consumption) =
        if let Some(voucher) = &consumption_voucher {
            let plan = StockEngine
                .plan_submit(voucher, ctx, &initial)
                .map_err(stock_error)?;
            let raw_total: Decimal = plan
                .stock_ledger_entries
                .iter()
                .filter(|entry| entry.actual_qty.as_decimal().is_sign_negative())
                .map(|entry| entry.stock_value_difference.as_decimal().abs())
                .sum();
            let state = plan.resulting_state.clone();
            (Some(plan), raw_total, state)
        } else {
            (None, Decimal::ZERO, initial.clone())
        };

    let unit_rate = (raw_total + total_service_cost) / total_fg_qty;
    let mut manufacture_lines = Vec::new();
    for item in &items {
        let mut movement = StockMovementLine::new(&item.item_code, item.qty);
        movement.target_warehouse = Some(item.warehouse.clone());
        movement.incoming_rate = Money::new(unit_rate);
        movement.is_finished_item = true;
        movement.cost_center = cost_center.clone();
        movement.project = project.clone();
        manufacture_lines.push(movement);
    }
    let manufacture_voucher = StockVoucherInput::StockEntry(StockEntryVoucher {
        voucher_no: format!("{name}-MFG"),
        posting_date,
        purpose: StockEntryPurpose::Manufacture,
        lines: manufacture_lines,
    });
    ensure_serials_available(&mut *conn, company, &manufacture_voucher).await?;
    let manufacture_plan = StockEngine
        .plan_submit(&manufacture_voucher, ctx, &after_consumption)
        .map_err(stock_error)?;
    let fg_value: Decimal = manufacture_plan
        .stock_ledger_entries
        .iter()
        .filter(|entry| entry.actual_qty.as_decimal().is_sign_positive())
        .map(|entry| entry.stock_value_difference.as_decimal())
        .sum();
    let service_absorption = fg_value - raw_total;

    let mut counts = PostingCounts::default();
    if let Some(plan) = &consumption_plan {
        for entry in &plan.stock_ledger_entries {
            insert_sle(&mut *conn, entry).await?;
            counts.stock_ledger_entries += 1;
        }
        if let Some(gl) = &plan.ledger_posting_plan {
            for (index, entry) in gl.gl_entries.iter().enumerate() {
                insert_gl_entry(&mut *conn, &format!("SUB-{name}-CONSUME"), index, entry).await?;
                counts.gl_entries += 1;
            }
        }
    }
    for entry in &manufacture_plan.stock_ledger_entries {
        insert_sle(&mut *conn, entry).await?;
        counts.stock_ledger_entries += 1;
    }
    if let Some(gl) = &manufacture_plan.ledger_posting_plan {
        for (index, entry) in gl.gl_entries.iter().enumerate() {
            insert_gl_entry(&mut *conn, &format!("SUB-{name}-MFG"), index, entry).await?;
            counts.gl_entries += 1;
        }
    }
    apply_bins(
        &mut *conn,
        company,
        &locks,
        &manufacture_plan.resulting_state,
    )
    .await?;

    if !service_absorption.is_zero() {
        let magnitude = service_absorption.abs();
        let (debit_account, credit_account) = if service_absorption > Decimal::ZERO {
            (ctx.gl.wip_account.clone(), service_account.clone())
        } else {
            (service_account.clone(), ctx.gl.wip_account.clone())
        };
        let voucher = JournalEntryVoucher {
            voucher_no: name.to_owned(),
            voucher_subtype: Some("Subcontracting Service".to_owned()),
            posting_date,
            transaction_date: None,
            due_date: None,
            lines: vec![
                JournalEntryLine {
                    detail_no: Some("MAKLON".to_owned()),
                    account: debit_account,
                    debit_in_account_currency: magnitude,
                    credit_in_account_currency: Decimal::ZERO,
                    exchange_rate: Decimal::ONE,
                    party_type: None,
                    party: None,
                    against_voucher_type: Some("Subcontracting Receipt".to_owned()),
                    against_voucher_no: Some(name.to_owned()),
                    cost_center: cost_center.clone(),
                    project: project.clone(),
                    is_advance: false,
                    remarks: Some(format!("Biaya jasa maklon {name}")),
                },
                JournalEntryLine {
                    detail_no: Some("MAKLON".to_owned()),
                    account: credit_account,
                    debit_in_account_currency: Decimal::ZERO,
                    credit_in_account_currency: magnitude,
                    exchange_rate: Decimal::ONE,
                    party_type: None,
                    party: None,
                    against_voucher_type: Some("Subcontracting Receipt".to_owned()),
                    against_voucher_no: Some(name.to_owned()),
                    cost_center: cost_center.clone(),
                    project: project.clone(),
                    is_advance: false,
                    remarks: Some(format!("Biaya jasa maklon {name}")),
                },
            ],
            finance_book: None,
            is_opening: false,
            remarks: Some(format!("Biaya jasa maklon {name}")),
        };
        let plan = LedgerEngine
            .plan_submit(&LedgerVoucherInput::JournalEntry(voucher), &ctx.ledger)
            .map_err(ledger_error)?;
        for (index, entry) in plan.gl_entries.iter().enumerate() {
            insert_gl_entry(&mut *conn, &format!("SUB-{name}"), index, entry).await?;
            counts.gl_entries += 1;
        }
    }

    if backdated {
        if let Some(voucher) = &consumption_voucher {
            counts.repost_queued += enqueue_repost(&mut *conn, voucher, &locks).await?;
        }
        counts.repost_queued += enqueue_repost(&mut *conn, &manufacture_voucher, &locks).await?;
    }

    for item in &items {
        sqlx::query(
            "UPDATE doc_subcontracting_receipt_item \
             SET rate = $2, amount = $3, modified = NOW() WHERE name = $1",
        )
        .bind(&item.name)
        .bind(unit_rate)
        .bind(item.qty * unit_rate)
        .execute(&mut *conn)
        .await?;
        if let Some(order_item) = &item.subcontracting_order_item {
            sqlx::query(
                "UPDATE doc_subcontracting_order_item \
                 SET received_qty = COALESCE(received_qty, 0) + $2, modified = NOW() \
                 WHERE name = $1",
            )
            .bind(order_item)
            .bind(item.qty)
            .execute(&mut *conn)
            .await?;
        }
    }
    for raw in &supplied {
        if let Some(reference) = &raw.reference_name {
            sqlx::query(
                "UPDATE doc_subcontracting_order_supplied_item \
                 SET consumed_qty = COALESCE(consumed_qty, 0) + $2, modified = NOW() \
                 WHERE name = $1",
            )
            .bind(reference)
            .bind(raw.consumed_qty)
            .execute(&mut *conn)
            .await?;
        }
    }
    sqlx::query(
        "UPDATE doc_subcontracting_receipt \
         SET total_qty = $2, total = $3, status = 'Completed', modified = NOW() \
         WHERE name = $1",
    )
    .bind(name)
    .bind(total_fg_qty)
    .bind(fg_value)
    .execute(&mut *conn)
    .await?;
    Ok(counts)
}

async fn revert_receipt_order_progress(
    conn: &mut PgConnection,
    name: &str,
) -> Result<(), ServerError> {
    let items = sqlx::query(
        "SELECT received_qty, qty, subcontracting_order_item \
         FROM doc_subcontracting_receipt_item WHERE parent = $1",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    for row in items {
        let received_qty: Decimal = row.try_get("received_qty")?;
        let qty: Decimal = row.try_get("qty")?;
        let fg_qty = if received_qty > Decimal::ZERO {
            received_qty
        } else {
            qty
        };
        if let Some(order_item) = nonempty(row.try_get("subcontracting_order_item")?) {
            sqlx::query(
                "UPDATE doc_subcontracting_order_item \
                 SET received_qty = GREATEST(0, COALESCE(received_qty, 0) - $2), \
                     modified = NOW() \
                 WHERE name = $1",
            )
            .bind(&order_item)
            .bind(fg_qty)
            .execute(&mut *conn)
            .await?;
        }
    }
    let supplied = sqlx::query(
        "SELECT consumed_qty, required_qty, reference_name \
         FROM doc_subcontracting_receipt_supplied_item WHERE parent = $1",
    )
    .bind(name)
    .fetch_all(&mut *conn)
    .await?;
    for row in supplied {
        let consumed: Decimal = row.try_get("consumed_qty")?;
        let required: Decimal = row.try_get("required_qty")?;
        let qty = if consumed > Decimal::ZERO {
            consumed
        } else {
            required
        };
        if let Some(reference) = nonempty(row.try_get("reference_name")?) {
            sqlx::query(
                "UPDATE doc_subcontracting_order_supplied_item \
                 SET consumed_qty = GREATEST(0, COALESCE(consumed_qty, 0) - $2), \
                     modified = NOW() \
                 WHERE name = $1",
            )
            .bind(&reference)
            .bind(qty)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

/// Custom mapper dispatch for subcontracting actions. Returns `Ok(None)` for other actions.
pub(crate) async fn try_map_document(
    state: &AppState,
    principal: &AuthPrincipal,
    action: &str,
    body: &MapperRequest,
) -> Result<Option<Value>, ServerError> {
    match action {
        "make_subcontracting_order_from_purchase_order" => {
            Ok(Some(map_po_to_order(state, principal, body).await?))
        }
        "make_subcontracting_receipt_from_subcontracting_order" => {
            Ok(Some(map_order_to_receipt(state, principal, body).await?))
        }
        _ => Ok(None),
    }
}

async fn map_po_to_order(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &MapperRequest,
) -> Result<Value, ServerError> {
    if !principal.tier.is_admin_server()
        && !principal
            .allowed_companies
            .iter()
            .any(|company| company == &body.company)
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{}'",
            body.company
        )));
    }
    ensure_policy(state, principal, "purchase_order", PermissionAction::Read).await?;
    ensure_policy(
        state,
        principal,
        "subcontracting_order",
        PermissionAction::Write,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();

    let header = sqlx::query(
        "SELECT supplier, supplier_name, transaction_date, schedule_date, supplier_warehouse, \
                set_warehouse, cost_center, project, docstatus \
         FROM doc_purchase_order WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(&body.source_name)
    .bind(&body.company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Purchase Order '{}'", body.source_name)))?;
    match header.try_get::<i16, _>("docstatus")? {
        1 => {}
        0 => {
            return Err(validation(format!(
                "sumber '{}' masih draft; submit dokumen sumber terlebih dahulu",
                body.source_name
            )));
        }
        _ => {
            return Err(validation(format!(
                "sumber '{}' sudah dibatalkan dan tidak bisa dipetakan",
                body.source_name
            )));
        }
    }
    let supplier = nonempty(header.try_get("supplier")?)
        .ok_or_else(|| validation("Purchase Order wajib memiliki supplier untuk maklon"))?;
    let supplier_name = nonempty(header.try_get("supplier_name")?);
    let set_warehouse = nonempty(header.try_get("set_warehouse")?);
    let supplier_warehouse = nonempty(header.try_get("supplier_warehouse")?)
        .or_else(|| set_warehouse.clone())
        .ok_or_else(|| validation("Purchase Order memerlukan supplier_warehouse untuk maklon"))?;
    let cost_center = nonempty(header.try_get("cost_center")?);
    let project = nonempty(header.try_get("project")?);
    let transaction_date: Option<NaiveDate> = header.try_get("transaction_date")?;
    let schedule_date: Option<NaiveDate> = header.try_get("schedule_date")?;

    let item_rows = sqlx::query(
        "SELECT name, item_code, item_name, bom, qty, rate, amount, warehouse, stock_uom, \
                expense_account, cost_center, project, schedule_date \
         FROM doc_purchase_order_item \
         WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
    )
    .bind(&body.source_name)
    .fetch_all(&mut *conn)
    .await?;
    if item_rows.is_empty() {
        return Err(validation(format!(
            "Purchase Order '{}' tidak memiliki item",
            body.source_name
        )));
    }
    let mut bom_roots = Vec::new();
    for row in &item_rows {
        let item_code = nonempty(row.try_get("item_code")?)
            .ok_or_else(|| validation("baris Purchase Order wajib memiliki item_code"))?;
        let bom: Option<String> = nonempty(row.try_get("bom")?);
        let resolved_bom = if bom.is_some() {
            bom
        } else {
            sqlx::query_scalar(
                "SELECT name FROM doc_bom WHERE item = $1 AND company = $2 \
                   AND COALESCE(is_active, FALSE) = TRUE \
                 ORDER BY is_default DESC, name LIMIT 1",
            )
            .bind(&item_code)
            .bind(&body.company)
            .fetch_optional(&mut *conn)
            .await?
        };
        if let Some(bom_no) = resolved_bom {
            bom_roots.push(bom_no);
        }
    }
    let boms = load_bom_graph(&mut *conn, &body.company, bom_roots).await?;

    let new_name: String = format!("{}-SCO-{}", body.source_name, Utc::now().timestamp_micros())
        .chars()
        .take(140)
        .collect();
    let mut total_qty = Decimal::ZERO;
    let mut total_amount = Decimal::ZERO;
    let mut supplied_counter = 0usize;
    let mut item_index = 0usize;
    let mut prepared_items = Vec::new();
    for row in &item_rows {
        let item_code = nonempty(row.try_get("item_code")?).unwrap_or_default();
        let item_name = nonempty(row.try_get("item_name")?).unwrap_or_else(|| item_code.clone());
        let bom: Option<String> = nonempty(row.try_get("bom")?);
        let bom_filtered = bom.clone();
        let resolved_bom = if bom.is_some() {
            bom
        } else {
            sqlx::query_scalar(
                "SELECT name FROM doc_bom WHERE item = $1 AND company = $2 \
                   AND COALESCE(is_active, FALSE) = TRUE \
                 ORDER BY is_default DESC, name LIMIT 1",
            )
            .bind(&item_code)
            .bind(&body.company)
            .fetch_optional(&mut *conn)
            .await?
        };
        let qty: Decimal = row.try_get("qty")?;
        if qty <= Decimal::ZERO {
            continue;
        }
        item_index += 1;
        let rate_raw: Decimal = row.try_get("rate")?;
        let amount_raw: Decimal = row.try_get("amount")?;
        let rate = if rate_raw > Decimal::ZERO {
            rate_raw
        } else {
            Decimal::ZERO
        };
        let amount = if amount_raw > Decimal::ZERO {
            amount_raw
        } else {
            qty * rate
        };
        let warehouse = nonempty(row.try_get("warehouse")?).or_else(|| set_warehouse.clone());
        let mut rm_cost_per_qty = Decimal::ZERO;
        let mut supplied_for_item = Vec::new();
        if let Some(bom_no) = resolved_bom.as_deref()
            && let Some(bom) = boms.get(bom_no)
        {
            let explosion = ManufacturingEngine
                .validate_and_explode_bom(bom_no, &boms, qty)
                .map_err(manufacturing_error)?;
            let _ = bom;
            for line in explosion
                .lines
                .iter()
                .filter(|line| !line.is_scrap_item && line.include_item_in_manufacturing)
            {
                let reserve_warehouse = line
                    .source_warehouse
                    .clone()
                    .or_else(|| set_warehouse.clone())
                    .or_else(|| warehouse.clone());
                supplied_counter += 1;
                rm_cost_per_qty += line.rate.as_decimal() * line.qty.as_decimal();
                supplied_for_item.push((
                    format!("{new_name}-SUP-{supplied_counter}"),
                    supplied_counter as i32,
                    line.item_code.clone(),
                    line.qty.as_decimal(),
                    line.rate.as_decimal(),
                    reserve_warehouse,
                    Some(bom_no.to_owned()),
                ));
            }
            if qty > Decimal::ZERO {
                rm_cost_per_qty /= qty;
            }
        }
        total_qty += qty;
        total_amount += amount;
        prepared_items.push((
            format!("{new_name}-ITM-{item_index}"),
            item_index as i32,
            item_code,
            item_name,
            resolved_bom.or_else(|| bom_filtered.clone()),
            qty,
            rate,
            amount,
            rm_cost_per_qty,
            rate,
            warehouse,
            nonempty(row.try_get("stock_uom")?),
            nonempty(row.try_get("expense_account")?),
            nonempty(row.try_get("cost_center")?).or_else(|| cost_center.clone()),
            nonempty(row.try_get("project")?).or_else(|| project.clone()),
            row.try_get::<Option<NaiveDate>, _>("schedule_date")?,
            row.try_get::<String, _>("name")?,
            supplied_for_item,
        ));
    }
    if prepared_items.is_empty() {
        return Err(validation(format!(
            "Purchase Order '{}' tidak memiliki item dengan qty valid",
            body.source_name
        )));
    }

    sqlx::query(
        "INSERT INTO doc_subcontracting_order \
            (name, naming_series, purchase_order, supplier, supplier_name, supplier_warehouse, \
             conversion_rate, company, transaction_date, schedule_date, cost_center, project, \
             set_warehouse, set_reserve_warehouse, reserve_stock, total_qty, total, status, \
             docstatus) \
         VALUES ($1, 'SC-ORD-.YYYY.-', $2, $3, $4, $5, 1, $6, $7, $8, $9, $10, $11, $11, FALSE, \
                 $12, $13, 'Draft', 0)",
    )
    .bind(&new_name)
    .bind(&body.source_name)
    .bind(&supplier)
    .bind(&supplier_name)
    .bind(&supplier_warehouse)
    .bind(&body.company)
    .bind(transaction_date.unwrap_or_else(|| Utc::now().date_naive()))
    .bind(schedule_date)
    .bind(&cost_center)
    .bind(&project)
    .bind(&set_warehouse)
    .bind(total_qty)
    .bind(total_amount)
    .execute(&mut *conn)
    .await?;

    for (
        item_row_name,
        idx,
        item_code,
        item_name,
        bom,
        qty,
        rate,
        amount,
        rm_cost_per_qty,
        service_cost_per_qty,
        warehouse,
        stock_uom,
        expense_account,
        item_cost_center,
        item_project,
        schedule_date,
        purchase_order_item,
        supplied_for_item,
    ) in prepared_items
    {
        sqlx::query(
            "INSERT INTO doc_subcontracting_order_item \
                (name, parent, parenttype, parentfield, idx, item_code, item_name, bom, qty, \
                 stock_uom, conversion_factor, rate, amount, rm_cost_per_qty, \
                 service_cost_per_qty, additional_cost_per_qty, warehouse, expense_account, \
                 cost_center, project, purchase_order_item, schedule_date, \
                 include_exploded_items, subcontracting_conversion_factor) \
             VALUES ($1, $2, 'Subcontracting Order', 'items', $3, $4, $5, $6, $7, $8, 1, $9, \
                     $10, $11, $12, 0, $13, $14, $15, $16, $17, $18, FALSE, 1)",
        )
        .bind(&item_row_name)
        .bind(&new_name)
        .bind(idx)
        .bind(&item_code)
        .bind(&item_name)
        .bind(&bom)
        .bind(qty)
        .bind(&stock_uom)
        .bind(rate)
        .bind(amount)
        .bind(rm_cost_per_qty)
        .bind(service_cost_per_qty)
        .bind(&warehouse)
        .bind(&expense_account)
        .bind(&item_cost_center)
        .bind(&item_project)
        .bind(&purchase_order_item)
        .bind(schedule_date)
        .execute(&mut *conn)
        .await?;
        for (sup_name, sup_idx, rm_item_code, required_qty, rm_rate, reserve_warehouse, bom_no) in
            supplied_for_item
        {
            sqlx::query(
                "INSERT INTO doc_subcontracting_order_supplied_item \
                    (name, parent, parenttype, parentfield, idx, main_item_code, rm_item_code, \
                     conversion_factor, reserve_warehouse, reference_name, rate, amount, \
                     required_qty, supplied_qty, total_supplied_qty) \
                 VALUES ($1, $2, 'Subcontracting Order', 'supplied_items', $3, $4, $5, 1, $6, \
                         $7, $8, $9, $10, $10, 0)",
            )
            .bind(&sup_name)
            .bind(&new_name)
            .bind(sup_idx)
            .bind(&item_code)
            .bind(&rm_item_code)
            .bind(&reserve_warehouse)
            .bind(&bom_no)
            .bind(rm_rate)
            .bind(required_qty * rm_rate)
            .bind(required_qty)
            .execute(&mut *conn)
            .await?;
        }
    }
    tx.commit().await?;

    Ok(json!({
        "action": "make_subcontracting_order_from_purchase_order",
        "source": body.source_name,
        "target_doctype": "subcontracting_order",
        "target_name": new_name,
        "supplied_items": supplied_counter,
        "total_qty": total_qty.to_string(),
        "total": total_amount.to_string(),
    }))
}

async fn map_order_to_receipt(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &MapperRequest,
) -> Result<Value, ServerError> {
    if !principal.tier.is_admin_server()
        && !principal
            .allowed_companies
            .iter()
            .any(|company| company == &body.company)
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{}'",
            body.company
        )));
    }
    ensure_policy(
        state,
        principal,
        "subcontracting_order",
        PermissionAction::Read,
    )
    .await?;
    ensure_policy(
        state,
        principal,
        "subcontracting_receipt",
        PermissionAction::Write,
    )
    .await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let conn: &mut PgConnection = tx.tx_mut();

    let header = sqlx::query(
        "SELECT supplier, supplier_name, supplier_warehouse, set_warehouse, cost_center, \
                project, docstatus \
         FROM doc_subcontracting_order WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(&body.source_name)
    .bind(&body.company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Subcontracting Order '{}'", body.source_name)))?;
    match header.try_get::<i16, _>("docstatus")? {
        1 => {}
        0 => {
            return Err(validation(format!(
                "sumber '{}' masih draft; submit dokumen sumber terlebih dahulu",
                body.source_name
            )));
        }
        _ => {
            return Err(validation(format!(
                "sumber '{}' sudah dibatalkan dan tidak bisa dipetakan",
                body.source_name
            )));
        }
    }
    let supplier = nonempty(header.try_get("supplier")?)
        .ok_or_else(|| validation("Subcontracting Order wajib memiliki supplier"))?;
    let supplier_name = nonempty(header.try_get("supplier_name")?);
    let supplier_warehouse = nonempty(header.try_get("supplier_warehouse")?)
        .ok_or_else(|| validation("Subcontracting Order memerlukan supplier_warehouse"))?;
    let set_warehouse = nonempty(header.try_get("set_warehouse")?);
    let cost_center = nonempty(header.try_get("cost_center")?);
    let project = nonempty(header.try_get("project")?);

    let item_rows = sqlx::query(
        "SELECT name, item_code, item_name, bom, qty, received_qty, rate, \
                service_cost_per_qty, rm_cost_per_qty, warehouse, stock_uom, cost_center, project \
         FROM doc_subcontracting_order_item \
         WHERE parent = $1 AND parentfield = 'items' ORDER BY idx, name",
    )
    .bind(&body.source_name)
    .fetch_all(&mut *conn)
    .await?;
    if item_rows.is_empty() {
        return Err(validation(format!(
            "Subcontracting Order '{}' tidak memiliki item",
            body.source_name
        )));
    }
    let new_name: String = format!("{}-SCR-{}", body.source_name, Utc::now().timestamp_micros())
        .chars()
        .take(140)
        .collect();
    let mut remaining_by_item = std::collections::BTreeMap::new();
    let mut ratio_by_main = std::collections::BTreeMap::new();
    let mut prepared_items = Vec::new();
    let mut total_qty = Decimal::ZERO;
    let mut total_amount = Decimal::ZERO;
    let mut idx = 0usize;
    for row in &item_rows {
        let item_code = nonempty(row.try_get("item_code")?).unwrap_or_default();
        let item_name = nonempty(row.try_get("item_name")?).unwrap_or_else(|| item_code.clone());
        let qty: Decimal = row.try_get("qty")?;
        let received: Decimal = row.try_get("received_qty")?;
        let remaining = qty - received;
        if remaining <= Decimal::ZERO {
            continue;
        }
        idx += 1;
        let warehouse = nonempty(row.try_get("warehouse")?)
            .or_else(|| set_warehouse.clone())
            .ok_or_else(|| validation(format!("item '{item_code}' memerlukan gudang tujuan")))?;
        let rate: Decimal = row.try_get("rate")?;
        let service_cost: Decimal = row.try_get("service_cost_per_qty")?;
        let service = if service_cost > Decimal::ZERO {
            service_cost
        } else {
            rate
        };
        let rm_cost: Decimal = row.try_get("rm_cost_per_qty")?;
        let amount = remaining * service;
        total_qty += remaining;
        total_amount += amount;
        remaining_by_item.insert(item_code.clone(), remaining);
        if qty > Decimal::ZERO {
            ratio_by_main.insert(item_code.clone(), remaining / qty);
        }
        prepared_items.push((
            format!("{new_name}-ITM-{idx}"),
            idx as i32,
            item_code,
            item_name,
            nonempty(row.try_get("bom")?),
            remaining,
            service,
            amount,
            rm_cost,
            warehouse,
            nonempty(row.try_get("stock_uom")?),
            nonempty(row.try_get("cost_center")?).or_else(|| cost_center.clone()),
            nonempty(row.try_get("project")?).or_else(|| project.clone()),
            row.try_get::<String, _>("name")?,
        ));
    }
    if prepared_items.is_empty() {
        return Err(validation(format!(
            "Subcontracting Order '{}' tidak memiliki sisa qty untuk diterima",
            body.source_name
        )));
    }
    let first_warehouse: Option<String> = prepared_items.first().and_then(|item| item.10.clone());
    let receipt_set_warehouse = set_warehouse.or(first_warehouse);

    sqlx::query(
        "INSERT INTO doc_subcontracting_receipt \
            (name, naming_series, supplier, supplier_name, company, posting_date, posting_time, \
             set_posting_time, is_return, supplier_warehouse, set_warehouse, cost_center, project, \
             total_qty, total, status, docstatus) \
         VALUES ($1, 'MAT-SCR-.YYYY.-', $2, $3, $4, $5, '08:00', FALSE, FALSE, $6, $7, $8, $9, \
                 $10, $11, 'Draft', 0)",
    )
    .bind(&new_name)
    .bind(&supplier)
    .bind(&supplier_name)
    .bind(&body.company)
    .bind(Utc::now().date_naive())
    .bind(&supplier_warehouse)
    .bind(&receipt_set_warehouse)
    .bind(&cost_center)
    .bind(&project)
    .bind(total_qty)
    .bind(total_amount)
    .execute(&mut *conn)
    .await?;

    for (
        row_name,
        row_idx,
        item_code,
        item_name,
        bom,
        remaining,
        service,
        amount,
        rm_cost,
        warehouse,
        stock_uom,
        item_cost_center,
        item_project,
        order_item,
    ) in prepared_items
    {
        sqlx::query(
            "INSERT INTO doc_subcontracting_receipt_item \
                (name, parent, parenttype, parentfield, idx, item_code, item_name, bom, \
                 received_qty, qty, rejected_qty, stock_uom, conversion_factor, rate, amount, \
                 rm_cost_per_qty, service_cost_per_qty, additional_cost_per_qty, warehouse, \
                 subcontracting_order, subcontracting_order_item, cost_center, project, \
                 include_exploded_items) \
             VALUES ($1, $2, 'Subcontracting Receipt', 'items', $3, $4, $5, $6, $7, $7, 0, $8, \
                     1, $9, $10, $11, $9, 0, $12, $13, $14, $15, $16, FALSE)",
        )
        .bind(&row_name)
        .bind(&new_name)
        .bind(row_idx)
        .bind(&item_code)
        .bind(&item_name)
        .bind(&bom)
        .bind(remaining)
        .bind(&stock_uom)
        .bind(service)
        .bind(amount)
        .bind(rm_cost)
        .bind(&warehouse)
        .bind(&body.source_name)
        .bind(&order_item)
        .bind(&item_cost_center)
        .bind(&item_project)
        .execute(&mut *conn)
        .await?;
    }

    let supplied_rows = sqlx::query(
        "SELECT name, main_item_code, rm_item_code, stock_uom, conversion_factor, \
                rate, amount, required_qty, supplied_qty \
         FROM doc_subcontracting_order_supplied_item \
         WHERE parent = $1 ORDER BY idx, name",
    )
    .bind(&body.source_name)
    .fetch_all(&mut *conn)
    .await?;
    let mut supplied_index = 0usize;
    for row in supplied_rows {
        let main_item = nonempty(row.try_get("main_item_code")?).unwrap_or_default();
        let ratio = ratio_by_main
            .get(&main_item)
            .copied()
            .unwrap_or(Decimal::ONE);
        if ratio <= Decimal::ZERO {
            continue;
        }
        let rm_item_code = nonempty(row.try_get("rm_item_code")?)
            .ok_or_else(|| validation("supplied item wajib memiliki rm_item_code"))?;
        let supplied_qty: Decimal = row.try_get("supplied_qty")?;
        let required_qty: Decimal = row.try_get("required_qty")?;
        let base_qty = if supplied_qty > Decimal::ZERO {
            supplied_qty
        } else {
            required_qty
        };
        let consumed = base_qty * ratio;
        if consumed <= Decimal::ZERO {
            continue;
        }
        let rate: Decimal = row.try_get("rate")?;
        supplied_index += 1;
        sqlx::query(
            "INSERT INTO doc_subcontracting_receipt_supplied_item \
                (name, parent, parenttype, parentfield, idx, main_item_code, rm_item_code, \
                 item_name, stock_uom, conversion_factor, reference_name, rate, amount, \
                 required_qty, consumed_qty, subcontracting_order, cost_center) \
             VALUES ($1, $2, 'Subcontracting Receipt', 'supplied_items', $3, $4, $5, $6, $7, 1, \
                     $8, $9, $10, $11, $12, $13, $14)",
        )
        .bind(format!("{new_name}-SUP-{supplied_index}"))
        .bind(&new_name)
        .bind(supplied_index as i32)
        .bind(&main_item)
        .bind(&rm_item_code)
        .bind(Option::<String>::None)
        .bind(nonempty(row.try_get("stock_uom")?))
        .bind(Option::<String>::None)
        .bind(rate)
        .bind(consumed * rate)
        .bind(required_qty * ratio)
        .bind(consumed)
        .bind(&body.source_name)
        .bind(cost_center.clone())
        .execute(&mut *conn)
        .await?;
    }
    let _ = remaining_by_item;
    tx.commit().await?;

    Ok(json!({
        "action": "make_subcontracting_receipt_from_subcontracting_order",
        "source": body.source_name,
        "target_doctype": "subcontracting_receipt",
        "target_name": new_name,
        "supplied_items": supplied_index,
        "total_qty": total_qty.to_string(),
        "total": total_amount.to_string(),
    }))
}
