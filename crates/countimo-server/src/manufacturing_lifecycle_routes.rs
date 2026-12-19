//! Generic lifecycle submit/cancel for manufacturing posting vouchers.
//!
//! Wires `work_order` and `job_card` into the generic document lifecycle:
//! - `work_order`: `ManufacturingEngine::plan_work_order` produces the chained
//!   `Material Transfer for Manufacture` → `Manufacture` stock entries plus the
//!   operation-cost absorption journal. SLE/Bin/GL rows persist atomically.
//! - `job_card`: `ManufacturingEngine::plan_job_card` validates and prices the
//!   execution against its Work Order and workstation rates.

use std::collections::{BTreeMap, BTreeSet};

use countimo_manufacturing::{
    Bom, JobCard, ManufacturingContext, ManufacturingEngine, WorkOrder, Workstation,
};
use countimo_stock::{StockEntryVoucher, StockLockKey, StockVoucherInput};
use countimo_types::{AuthPrincipal, CountimoError, Money, Quantity, StockEntryPurpose};
use rust_decimal::Decimal;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use crate::ServerError;
use crate::ledger_lifecycle_routes::{
    PostingCounts, cancel_posting_artifacts, load_ledger_context,
};
use crate::lifecycle::{
    CancelOutcome, SubmitOutcome, acquire_locks, apply_bins, enqueue_repost,
    ensure_company_allowed, insert_sle, is_backdated, load_bins,
};
use crate::mappers_routes::load_bom_graph;
use crate::repost_worker::{insert_gl_entry, insert_payment_ledger_entry};

/// Whether the generic lifecycle should dispatch `slug` to this module.
pub(crate) fn is_manufacturing_voucher_slug(slug: &str) -> bool {
    matches!(slug, "work_order" | "job_card")
}

fn manufacturing_error(err: countimo_manufacturing::ManufacturingError) -> ServerError {
    ServerError::from(CountimoError::from(err))
}

fn nonempty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn parent_table_for_slug(slug: &str) -> &'static str {
    match slug {
        "work_order" => "doc_work_order",
        "job_card" => "doc_job_card",
        other => panic!("slug manufaktur tidak dikenal: {other}"),
    }
}

fn voucher_type_for_slug(slug: &str) -> &'static str {
    match slug {
        "work_order" => "Work Order",
        "job_card" => "Job Card",
        other => panic!("slug manufaktur tidak dikenal: {other}"),
    }
}

async fn load_company_status(
    conn: &mut PgConnection,
    slug: &str,
    name: &str,
) -> Result<(String, i16), ServerError> {
    let table = parent_table_for_slug(slug);
    let row = sqlx::query(&format!(
        "SELECT company, docstatus FROM \"{table}\" WHERE name = $1 FOR UPDATE"
    ))
    .bind(name)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("dokumen '{name}' tidak ditemukan")))?;
    let company: Option<String> = row.try_get("company")?;
    let company = company.ok_or_else(|| {
        ServerError::Validation(format!("dokumen '{name}' tidak memiliki company"))
    })?;
    Ok((company, row.try_get("docstatus")?))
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

async fn load_workstations(
    conn: &mut PgConnection,
) -> Result<BTreeMap<String, Workstation>, ServerError> {
    let rows = sqlx::query(
        "SELECT w.name, w.hour_rate, \
                COALESCE((SELECT SUM(c.operating_cost) FROM doc_workstation_cost c \
                          WHERE c.parent = w.name), 0) AS overhead_rate \
         FROM doc_workstation w ORDER BY w.name",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut workstations = BTreeMap::new();
    for row in rows {
        let name: String = row.try_get("name")?;
        let hour_rate: Decimal = row.try_get("hour_rate")?;
        let overhead_rate: Decimal = row.try_get("overhead_rate")?;
        workstations.insert(
            name.clone(),
            Workstation {
                name,
                hourly_rate: Money::new(hour_rate),
                overhead_rate: Money::new(overhead_rate),
            },
        );
    }
    Ok(workstations)
}

async fn map_job_card(conn: &mut PgConnection, row: &PgRow) -> Result<JobCard, ServerError> {
    let name: String = row.try_get("name")?;
    let work_order = nonempty(row.try_get("work_order")?).unwrap_or_default();
    let operation = nonempty(row.try_get("operation")?).unwrap_or_default();
    let workstation = nonempty(row.try_get("workstation")?).unwrap_or_default();
    let mut qty_passed: Decimal = row.try_get("total_completed_qty")?;
    let mut qty_rejected: Decimal = row.try_get("process_loss_qty")?;
    let mut time_in_mins: Decimal = row.try_get("total_time_in_mins")?;

    let logs = sqlx::query(
        "SELECT COALESCE(SUM(time_in_mins), 0) AS time_in_mins, \
                COALESCE(SUM(completed_qty), 0) AS completed_qty, \
                COALESCE(SUM(process_loss_qty), 0) AS process_loss_qty \
         FROM doc_job_card_time_log WHERE parent = $1",
    )
    .bind(&name)
    .fetch_one(&mut *conn)
    .await?;
    let log_time: Decimal = logs.try_get("time_in_mins")?;
    let log_qty: Decimal = logs.try_get("completed_qty")?;
    let log_loss: Decimal = logs.try_get("process_loss_qty")?;
    if time_in_mins.is_zero() && !log_time.is_zero() {
        time_in_mins = log_time;
    }
    if qty_passed.is_zero() && !log_qty.is_zero() {
        qty_passed = log_qty;
    }
    if qty_rejected.is_zero() && !log_loss.is_zero() {
        qty_rejected = log_loss;
    }

    let hour_rate_raw: Decimal = row.try_get("hour_rate")?;
    let hour_rate = (hour_rate_raw > Decimal::ZERO).then(|| Money::new(hour_rate_raw));
    Ok(JobCard {
        name,
        work_order,
        operation,
        workstation,
        operator: None,
        start_time: None,
        end_time: None,
        qty_passed: Quantity::new(qty_passed),
        qty_rejected: Quantity::new(qty_rejected),
        time_in_mins,
        hour_rate,
    })
}

async fn load_job_cards_for_work_order(
    conn: &mut PgConnection,
    company: &str,
    work_order: &str,
) -> Result<Vec<JobCard>, ServerError> {
    let rows = sqlx::query(
        "SELECT name, work_order, operation, workstation, total_completed_qty, \
                process_loss_qty, total_time_in_mins, hour_rate \
         FROM doc_job_card \
         WHERE company = $1 AND work_order = $2 AND docstatus < 2 ORDER BY name",
    )
    .bind(company)
    .bind(work_order)
    .fetch_all(&mut *conn)
    .await?;
    let mut cards = Vec::with_capacity(rows.len());
    for row in &rows {
        cards.push(map_job_card(conn, row).await?);
    }
    Ok(cards)
}

/// Submits a stored manufacturing voucher inside the caller's transaction.
pub(crate) async fn submit_manufacturing_voucher_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<SubmitOutcome, ServerError> {
    let (company, docstatus) = load_company_status(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &company)?;
    if docstatus != 0 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {docstatus} (harus draft)"
        )));
    }
    let voucher_type = voucher_type_for_slug(slug);
    let counts = match slug {
        "work_order" => submit_work_order(&mut *conn, principal, &company, name).await?,
        "job_card" => submit_job_card(&mut *conn, &company, name).await?,
        _ => unreachable!("slug manufaktur sudah disaring"),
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

/// Cancels a stored manufacturing voucher inside the caller's transaction.
pub(crate) async fn cancel_manufacturing_voucher_in_tx(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    slug: &str,
    name: &str,
) -> Result<CancelOutcome, ServerError> {
    let (company, docstatus) = load_company_status(&mut *conn, slug, name).await?;
    ensure_company_allowed(principal, &company)?;
    if docstatus != 1 {
        return Err(ServerError::Conflict(format!(
            "dokumen '{name}' berstatus {docstatus} (harus submitted)"
        )));
    }
    let voucher_type = voucher_type_for_slug(slug);
    let ctx = load_ledger_context(
        &mut *conn,
        &company,
        chrono::Utc::now().date_naive(),
        principal,
    )
    .await?;

    let (sle_vouchers, gl_vouchers): (Vec<String>, Vec<String>) = match slug {
        "work_order" => (
            vec![
                format!("WO-{name}-TRANSFER"),
                format!("WO-{name}-MANUFACTURE"),
            ],
            vec![
                format!("WO-{name}-TRANSFER"),
                format!("WO-{name}-MANUFACTURE"),
                format!("WO-{name}-ABSORPTION"),
                format!("STK-WO-{name}-TRANSFER"),
                format!("STK-WO-{name}-MANUFACTURE"),
            ],
        ),
        "job_card" => (Vec::new(), vec![format!("JC-{name}-ABSORPTION")]),
        _ => unreachable!("slug manufaktur sudah disaring"),
    };
    let artifacts = cancel_posting_artifacts(
        &mut *conn,
        &company,
        &ctx,
        &sle_vouchers,
        &gl_vouchers,
        &[],
        &format!("CANCEL-MFG-{name}"),
        true,
    )
    .await?;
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

async fn submit_work_order(
    conn: &mut PgConnection,
    principal: &AuthPrincipal,
    company: &str,
    name: &str,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT production_item, bom_no, qty, produced_qty, source_warehouse, wip_warehouse, \
                fg_warehouse \
         FROM doc_work_order WHERE name = $1 AND company = $2",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Work Order '{name}' tidak ditemukan")))?;
    let production_item = nonempty(header.try_get("production_item")?).ok_or_else(|| {
        ServerError::Validation("production_item Work Order wajib diisi".to_owned())
    })?;
    let bom_no = nonempty(header.try_get("bom_no")?)
        .ok_or_else(|| ServerError::Validation("bom_no Work Order wajib diisi".to_owned()))?;
    let qty: Decimal = header.try_get("qty")?;
    if qty <= Decimal::ZERO {
        return Err(ServerError::Validation(
            "jumlah barang jadi harus lebih besar dari nol".to_owned(),
        ));
    }
    let produced_qty: Decimal = header.try_get("produced_qty")?;
    let work_order = WorkOrder {
        name: name.to_owned(),
        item_code: production_item,
        bom_no: bom_no.clone(),
        qty: Quantity::new(qty),
        produced_qty: Quantity::new(produced_qty),
    };

    let company_config = sqlx::query(
        "SELECT default_warehouse, default_wip_warehouse, default_fg_warehouse, \
                default_operating_cost_account, default_expense_account \
         FROM doc_company WHERE name = $1",
    )
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("company '{company}'")))?;
    let default_warehouse = nonempty(company_config.try_get("default_warehouse")?);
    let default_wip_warehouse = nonempty(company_config.try_get("default_wip_warehouse")?);
    let default_fg_warehouse = nonempty(company_config.try_get("default_fg_warehouse")?);

    let source_warehouse = nonempty(header.try_get("source_warehouse")?)
        .or(default_warehouse)
        .ok_or_else(|| {
            ServerError::Validation(
                "Work Order memerlukan source_warehouse atau default_warehouse perusahaan"
                    .to_owned(),
            )
        })?;
    let wip_warehouse = nonempty(header.try_get("wip_warehouse")?)
        .or(default_wip_warehouse)
        .unwrap_or_else(|| source_warehouse.clone());
    let fg_warehouse = nonempty(header.try_get("fg_warehouse")?)
        .or(default_fg_warehouse)
        .ok_or_else(|| {
            ServerError::Validation(
                "Work Order memerlukan fg_warehouse atau default_fg_warehouse perusahaan"
                    .to_owned(),
            )
        })?;
    let operation_expense_account =
        nonempty(company_config.try_get("default_operating_cost_account")?)
            .or(nonempty(company_config.try_get("default_expense_account")?))
            .or({
                sqlx::query_scalar::<_, String>(
                    "SELECT name FROM doc_account \
                 WHERE company = $1 AND root_type = 'Expense' \
                   AND COALESCE(is_group, FALSE) = FALSE AND COALESCE(disabled, FALSE) = FALSE \
                 ORDER BY name LIMIT 1",
                )
                .bind(company)
                .fetch_optional(&mut *conn)
                .await?
                .and_then(|value| nonempty(Some(value)))
            })
            .unwrap_or_default();

    let posting_date = chrono::Utc::now().date_naive();
    let ctx = load_ledger_context(&mut *conn, company, posting_date, principal).await?;
    let boms: BTreeMap<String, Bom> = load_bom_graph(&mut *conn, company, [bom_no.clone()]).await?;
    let workstations = load_workstations(&mut *conn).await?;
    let job_cards = load_job_cards_for_work_order(&mut *conn, company, name).await?;

    let explosion = ManufacturingEngine
        .validate_and_explode_bom(&bom_no, &boms, qty)
        .map_err(manufacturing_error)?;
    let mut keys: BTreeSet<StockLockKey> = BTreeSet::new();
    let mut push_key = |item_code: &str, warehouse: &str| {
        if !item_code.is_empty() && !warehouse.is_empty() {
            keys.insert(StockLockKey {
                company: company.to_owned(),
                item_code: item_code.to_owned(),
                warehouse: warehouse.to_owned(),
                serial_and_batch_bundle: None,
            });
        }
    };
    for line in &explosion.lines {
        if !line.include_item_in_manufacturing {
            continue;
        }
        if line.is_scrap_item {
            push_key(&line.item_code, &fg_warehouse);
        } else {
            push_key(&line.item_code, &source_warehouse);
            push_key(&line.item_code, &wip_warehouse);
        }
    }
    push_key(&work_order.item_code, &fg_warehouse);
    acquire_locks(&mut *conn, &keys).await?;
    let initial_state = load_bins(&mut *conn, company, &keys).await?;

    let manufacturing_ctx = ManufacturingContext {
        company: company.to_owned(),
        posting_date,
        source_warehouse,
        wip_warehouse,
        target_warehouse: fg_warehouse,
        stock: ctx.clone(),
        stock_state: initial_state,
        operation_expense_account,
        workstations,
        job_cards,
    };
    let plan = ManufacturingEngine
        .plan_work_order(&work_order, &boms, &manufacturing_ctx)
        .map_err(manufacturing_error)?;

    let backdated = is_backdated(&mut *conn, company, &keys, posting_date).await?;
    let mut counts = PostingCounts::default();
    for stock_plan in &plan.stock_plans {
        for entry in &stock_plan.stock_ledger_entries {
            insert_sle(&mut *conn, entry).await?;
        }
        counts.stock_ledger_entries += stock_plan.stock_ledger_entries.len();
        if let Some(gl) = &stock_plan.ledger_posting_plan {
            for (index, entry) in gl.gl_entries.iter().enumerate() {
                insert_gl_entry(&mut *conn, &gl.voucher_no, index, entry).await?;
                counts.gl_entries += 1;
            }
        }
    }
    apply_bins(&mut *conn, company, &keys, &plan.final_stock_state).await?;

    let stock_gl_vouchers: BTreeSet<String> = plan
        .stock_plans
        .iter()
        .filter_map(|stock_plan| {
            stock_plan
                .ledger_posting_plan
                .as_ref()
                .map(|gl| gl.voucher_no.clone())
        })
        .collect();
    for ledger_plan in &plan.ledger_plans {
        if stock_gl_vouchers.contains(&ledger_plan.voucher_no) {
            continue;
        }
        let prefix = format!("LGR-{}", ledger_plan.voucher_no);
        for (index, entry) in ledger_plan.gl_entries.iter().enumerate() {
            insert_gl_entry(&mut *conn, &prefix, index, entry).await?;
            counts.gl_entries += 1;
        }
        for (index, entry) in ledger_plan.payment_ledger_entries.iter().enumerate() {
            insert_payment_ledger_entry(&mut *conn, &prefix, index, entry).await?;
        }
    }

    if backdated {
        for stock_plan in &plan.stock_plans {
            let dummy = StockVoucherInput::StockEntry(StockEntryVoucher {
                voucher_no: stock_plan.voucher_no.clone(),
                posting_date,
                purpose: StockEntryPurpose::MaterialTransferForManufacture,
                lines: Vec::new(),
            });
            counts.repost_queued += enqueue_repost(&mut *conn, &dummy, &keys).await?;
        }
    }
    Ok(counts)
}

async fn submit_job_card(
    conn: &mut PgConnection,
    company: &str,
    name: &str,
) -> Result<PostingCounts, ServerError> {
    let header = sqlx::query(
        "SELECT name, work_order, operation, workstation, total_completed_qty, \
                process_loss_qty, total_time_in_mins, hour_rate \
         FROM doc_job_card WHERE name = $1 AND company = $2",
    )
    .bind(name)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Job Card '{name}' tidak ditemukan")))?;
    let job_card = map_job_card(&mut *conn, &header).await?;
    if job_card.work_order.trim().is_empty() {
        return Err(ServerError::Validation(
            "Job Card wajib merujuk Work Order".to_owned(),
        ));
    }
    let wo_row = sqlx::query(
        "SELECT production_item, bom_no, qty, produced_qty \
         FROM doc_work_order WHERE name = $1 AND company = $2",
    )
    .bind(&job_card.work_order)
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| {
        ServerError::NotFound(format!(
            "Work Order '{}' tidak ditemukan",
            job_card.work_order
        ))
    })?;
    let work_order = WorkOrder {
        name: job_card.work_order.clone(),
        item_code: nonempty(wo_row.try_get("production_item")?).unwrap_or_default(),
        bom_no: nonempty(wo_row.try_get("bom_no")?).unwrap_or_default(),
        qty: Quantity::new(wo_row.try_get("qty")?),
        produced_qty: Quantity::new(wo_row.try_get("produced_qty")?),
    };
    let workstations = load_workstations(&mut *conn).await?;
    ManufacturingEngine
        .plan_job_card(&job_card, &work_order, &workstations)
        .map_err(manufacturing_error)?;
    Ok(PostingCounts::default())
}
