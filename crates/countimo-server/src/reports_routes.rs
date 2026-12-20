//! Financial report routes backed by `doc_gl_entry` (trial balance & general ledger).

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use chrono::NaiveDate;
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, PermissionAction};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::ensure_policy;

fn dec_add(left: Decimal, right: Decimal, context: &str) -> Result<Decimal, ServerError> {
    left.checked_add(right)
        .ok_or_else(|| ServerError::Internal(format!("overflow {context}")))
}

fn dec_sub(left: Decimal, right: Decimal, context: &str) -> Result<Decimal, ServerError> {
    left.checked_sub(right)
        .ok_or_else(|| ServerError::Internal(format!("overflow {context}")))
}

fn dec_mul(left: Decimal, right: Decimal, context: &str) -> Result<Decimal, ServerError> {
    left.checked_mul(right)
        .ok_or_else(|| ServerError::Internal(format!("overflow {context}")))
}

fn dec_div(left: Decimal, right: Decimal, context: &str) -> Result<Decimal, ServerError> {
    left.checked_div(right)
        .ok_or_else(|| ServerError::Internal(format!("overflow {context}")))
}

#[derive(Debug, Clone, Deserialize)]
pub struct RunReportRequest {
    pub company: String,
    #[serde(default)]
    pub from_date: Option<NaiveDate>,
    #[serde(default)]
    pub to_date: Option<NaiveDate>,
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/v1/reports", get(catalog))
        .route("/api/v1/reports/{id}/run", post(run))
}

const CATALOG: &[(&str, &str)] = &[
    ("general_ledger", "Buku Besar"),
    ("trial_balance", "Neraca Saldo"),
    ("profit_and_loss", "Laba Rugi"),
    ("balance_sheet", "Neraca"),
    ("cash_flow", "Arus Kas"),
    ("accounts_aging", "Umur Piutang/Utang"),
    ("manufacturing_cost", "Biaya Manufaktur"),
    ("work_order_progress", "Progres Perintah Kerja"),
    ("project_cost_summary", "Ringkasan Biaya Jam Kerja Proyek"),
];

async fn catalog(
    State(_state): State<AppState>,
    ApiV1Principal(_principal): ApiV1Principal,
) -> Json<Value> {
    let mut items: Vec<Value> = CATALOG
        .iter()
        .map(|(id, label)| {
            json!({
                "id": id,
                "label": label,
                "available": true,
            })
        })
        .collect();
    for spec in crate::report_engine::all_specs() {
        items.push(json!({
            "id": spec.id,
            "label": spec.label,
            "module": spec.module,
            "available": true,
        }));
    }
    Json(json!({ "items": items, "total": items.len() }))
}

pub(crate) fn ensure_report_company(
    principal: &AuthPrincipal,
    company: &str,
) -> Result<(), ServerError> {
    if !principal.tier.is_admin_server()
        && !principal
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

async fn ensure_financial_report_access(
    state: &AppState,
    principal: &AuthPrincipal,
    company: &str,
) -> Result<(), ServerError> {
    ensure_report_company(principal, company)?;
    ensure_policy(state, principal, "gl_entry", PermissionAction::Report).await
}

async fn run(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<RunReportRequest>,
) -> Result<Json<Value>, ServerError> {
    ensure_report_company(&principal, &body.company)?;
    match id.as_str() {
        "trial_balance" => Ok(Json(trial_balance(&state, &principal, &body).await?)),
        "general_ledger" => Ok(Json(general_ledger(&state, &principal, &body).await?)),
        "profit_and_loss" => Ok(Json(profit_and_loss(&state, &principal, &body).await?)),
        "balance_sheet" => Ok(Json(balance_sheet(&state, &principal, &body).await?)),
        "cash_flow" => Ok(Json(cash_flow(&state, &principal, &body).await?)),
        "accounts_aging" => Ok(Json(accounts_aging(&state, &principal, &body).await?)),
        "manufacturing_cost" => Ok(Json(manufacturing_cost(&state, &principal, &body).await?)),
        "work_order_progress" => Ok(Json(work_order_progress(&state, &principal, &body).await?)),
        "project_cost_summary" | "timesheet_cost_summary" => {
            Ok(Json(project_cost_summary(&state, &principal, &body).await?))
        }
        other => {
            if let Some(spec) = crate::report_engine::spec_for(other) {
                Ok(Json(
                    crate::report_engine::run_grouped_report(&state, &principal, &body, spec)
                        .await?,
                ))
            } else {
                Err(ServerError::Validation(format!(
                    "laporan '{other}' belum tersedia pada server (catalog available=false)"
                )))
            }
        }
    }
}

pub async fn trial_balance(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    ensure_financial_report_access(state, principal, &body.company).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT account, COALESCE(SUM(debit),0) AS debit, COALESCE(SUM(credit),0) AS credit \
         FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE \
           AND ($2::date IS NULL OR posting_date >= $2) \
           AND ($3::date IS NULL OR posting_date <= $3) \
         GROUP BY account ORDER BY account",
    )
    .bind(&body.company)
    .bind(body.from_date)
    .bind(body.to_date)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let mut total_debit = Decimal::ZERO;
    let mut total_credit = Decimal::ZERO;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let debit: Decimal = row.try_get("debit")?;
        let credit: Decimal = row.try_get("credit")?;
        total_debit = dec_add(total_debit, debit, "total_debit")?;
        total_credit = dec_add(total_credit, credit, "total_credit")?;
        items.push(json!({
            "account": row.try_get::<Option<String>, _>("account")?,
            "debit": debit,
            "credit": credit,
            "balance": dec_sub(debit, credit, "balance")?,
        }));
    }
    Ok(json!({
        "report": "trial_balance",
        "company": body.company,
        "items": items,
        "total_debit": total_debit,
        "total_credit": total_credit,
        "balanced": total_debit == total_credit,
    }))
}

pub async fn general_ledger(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    ensure_financial_report_access(state, principal, &body.company).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT posting_date, account, voucher_type, voucher_no, debit, credit, remarks \
         FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE \
           AND ($2::date IS NULL OR posting_date >= $2) \
           AND ($3::date IS NULL OR posting_date <= $3) \
         ORDER BY posting_date, voucher_no, name LIMIT 500",
    )
    .bind(&body.company)
    .bind(body.from_date)
    .bind(body.to_date)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "posting_date": row.try_get::<Option<NaiveDate>, _>("posting_date").ok().flatten(),
                "account": row.try_get::<Option<String>, _>("account").ok().flatten(),
                "voucher_type": row.try_get::<Option<String>, _>("voucher_type").ok().flatten(),
                "voucher_no": row.try_get::<Option<String>, _>("voucher_no").ok().flatten(),
                "debit": row.try_get::<Decimal, _>("debit").unwrap_or_default(),
                "credit": row.try_get::<Decimal, _>("credit").unwrap_or_default(),
                "remarks": row.try_get::<Option<String>, _>("remarks").ok().flatten(),
            })
        })
        .collect();
    Ok(json!({
        "report": "general_ledger",
        "company": body.company,
        "items": items,
        "total": items.len(),
    }))
}

pub async fn profit_and_loss(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    let totals = root_totals(state, principal, body).await?;
    let mut income = Decimal::ZERO;
    let mut expense = Decimal::ZERO;
    for (root, debit, credit) in totals {
        match root.as_str() {
            "Income" => income = dec_add(income, dec_sub(credit, debit, "income")?, "income")?,
            "Expense" => expense = dec_add(expense, dec_sub(debit, credit, "expense")?, "expense")?,
            _ => {}
        }
    }
    Ok(json!({
        "report": "profit_and_loss",
        "company": body.company,
        "income": income,
        "expense": expense,
        "net_profit": dec_sub(income, expense, "net_profit")?,
    }))
}

pub async fn balance_sheet(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    let totals = root_totals(state, principal, body).await?;
    let mut assets = Decimal::ZERO;
    let mut liabilities = Decimal::ZERO;
    let mut equity = Decimal::ZERO;
    let mut income = Decimal::ZERO;
    let mut expense = Decimal::ZERO;
    for (root, debit, credit) in totals {
        match root.as_str() {
            "Asset" => {
                assets = dec_add(assets, dec_sub(debit, credit, "assets")?, "assets")?;
            }
            "Liability" => {
                liabilities = dec_add(
                    liabilities,
                    dec_sub(credit, debit, "liabilities")?,
                    "liabilities",
                )?;
            }
            "Equity" => {
                equity = dec_add(equity, dec_sub(credit, debit, "equity")?, "equity")?;
            }
            "Income" => {
                income = dec_add(income, dec_sub(credit, debit, "income")?, "income")?;
            }
            "Expense" => {
                expense = dec_add(expense, dec_sub(debit, credit, "expense")?, "expense")?;
            }
            _ => {}
        }
    }
    let net_profit = dec_sub(income, expense, "net_profit")?;
    let equity_with_profit = dec_add(equity, net_profit, "equity_with_profit")?;
    let liabilities_and_equity = dec_add(liabilities, equity_with_profit, "liabilities+equity")?;
    Ok(json!({
        "report": "balance_sheet",
        "company": body.company,
        "assets": assets,
        "liabilities": liabilities,
        "equity": equity,
        "provisional_profit_or_loss": net_profit,
        "balanced": assets == liabilities_and_equity,
    }))
}

async fn root_totals(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Vec<(String, Decimal, Decimal)>, ServerError> {
    ensure_financial_report_access(state, principal, &body.company).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT a.root_type, COALESCE(SUM(g.debit),0) AS debit, \
                COALESCE(SUM(g.credit),0) AS credit \
         FROM doc_gl_entry g JOIN doc_account a ON a.name = g.account \
         WHERE g.company = $1 AND g.is_cancelled = FALSE \
           AND ($2::date IS NULL OR g.posting_date >= $2) \
           AND ($3::date IS NULL OR g.posting_date <= $3) \
         GROUP BY a.root_type",
    )
    .bind(&body.company)
    .bind(body.from_date)
    .bind(body.to_date)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let mut totals = Vec::with_capacity(rows.len());
    for row in rows {
        totals.push((
            row.try_get::<Option<String>, _>("root_type")?
                .unwrap_or_default(),
            row.try_get("debit")?,
            row.try_get("credit")?,
        ));
    }
    Ok(totals)
}

pub async fn cash_flow(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    ensure_financial_report_access(state, principal, &body.company).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let operating: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(g.debit - g.credit), 0)          FROM doc_gl_entry g JOIN doc_account a ON a.name = g.account          WHERE g.company = $1 AND g.is_cancelled = FALSE            AND a.account_type IN ('Cash', 'Bank')            AND ($2::date IS NULL OR g.posting_date >= $2)            AND ($3::date IS NULL OR g.posting_date <= $3)",
    )
    .bind(&body.company)
    .bind(body.from_date)
    .bind(body.to_date)
    .fetch_one(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    Ok(json!({
        "report": "cash_flow",
        "company": body.company,
        "operating": operating,
        "investing": 0,
        "financing": 0,
        "net_change": operating,
    }))
}

pub async fn accounts_aging(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    ensure_financial_report_access(state, principal, &body.company).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT party_type, party, account,             COALESCE(SUM(CASE WHEN CURRENT_DATE - posting_date <= 30 THEN debit - credit ELSE 0 END),0) AS b0,             COALESCE(SUM(CASE WHEN CURRENT_DATE - posting_date BETWEEN 31 AND 60 THEN debit - credit ELSE 0 END),0) AS b31,             COALESCE(SUM(CASE WHEN CURRENT_DATE - posting_date BETWEEN 61 AND 90 THEN debit - credit ELSE 0 END),0) AS b61,             COALESCE(SUM(CASE WHEN CURRENT_DATE - posting_date BETWEEN 91 AND 120 THEN debit - credit ELSE 0 END),0) AS b91,             COALESCE(SUM(CASE WHEN CURRENT_DATE - posting_date > 120 THEN debit - credit ELSE 0 END),0) AS b120          FROM doc_gl_entry          WHERE company = $1 AND is_cancelled = FALSE AND party IS NOT NULL            AND ($2::date IS NULL OR posting_date >= $2)            AND ($3::date IS NULL OR posting_date <= $3)          GROUP BY party_type, party, account ORDER BY party_type, party, account",
    )
    .bind(&body.company)
    .bind(body.from_date)
    .bind(body.to_date)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let items: Vec<Value> = rows
        .iter()
        .map(|row| {
            json!({
                "party_type": row.try_get::<Option<String>, _>("party_type").ok().flatten(),
                "party": row.try_get::<Option<String>, _>("party").ok().flatten(),
                "account": row.try_get::<Option<String>, _>("account").ok().flatten(),
                "0_30": row.try_get::<Decimal, _>("b0").unwrap_or_default(),
                "31_60": row.try_get::<Decimal, _>("b31").unwrap_or_default(),
                "61_90": row.try_get::<Decimal, _>("b61").unwrap_or_default(),
                "91_120": row.try_get::<Decimal, _>("b91").unwrap_or_default(),
                "over_120": row.try_get::<Decimal, _>("b120").unwrap_or_default(),
            })
        })
        .collect();
    Ok(json!({
        "report": "accounts_aging",
        "company": body.company,
        "items": items,
        "total": items.len(),
    }))
}

/// Material + operation cost per Work Order, with per-unit HPP.
pub async fn manufacturing_cost(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    ensure_report_company(principal, &body.company)?;
    ensure_policy(state, principal, "bom", PermissionAction::Report).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT wo.name, wo.production_item, wo.qty, wo.produced_qty, \
                COALESCE((SELECT SUM(i.required_qty * i.rate) FROM doc_work_order_item i \
                          WHERE i.parent = wo.name \
                            AND i.include_item_in_manufacturing), 0) AS material_cost, \
                COALESCE((SELECT SUM((CASE WHEN o.hour_rate IS NOT NULL THEN o.hour_rate \
                                           ELSE COALESCE(w.hour_rate, 0) \
                                                + COALESCE((SELECT SUM(c.operating_cost) \
                                                            FROM doc_workstation_cost c \
                                                            WHERE c.parent = w.name), 0) END) \
                                  * o.time_in_mins / 60) \
                          FROM doc_work_order_operation o \
                          LEFT JOIN doc_workstation w ON w.name = o.workstation \
                          WHERE o.parent = wo.name), 0) AS operation_cost, \
                COALESCE(wo.additional_operating_cost, 0) AS additional_cost, \
                COALESCE(wo.corrective_operation_cost, 0) AS corrective_cost \
         FROM doc_work_order wo \
         WHERE wo.company = $1 \
           AND wo.docstatus = 1 \
           AND ($2::date IS NULL OR COALESCE(wo.planned_start_date, wo.creation)::date >= $2) \
           AND ($3::date IS NULL OR COALESCE(wo.planned_start_date, wo.creation)::date <= $3) \
         ORDER BY wo.name",
    )
    .bind(&body.company)
    .bind(body.from_date)
    .bind(body.to_date)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;

    let mut total_material = Decimal::ZERO;
    let mut total_operation = Decimal::ZERO;
    let mut total_additional = Decimal::ZERO;
    let mut total_corrective = Decimal::ZERO;
    let mut total_cost = Decimal::ZERO;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let qty: Decimal = row.try_get("qty")?;
        let material: Decimal = row.try_get("material_cost")?;
        let operation: Decimal = row.try_get("operation_cost")?;
        let additional: Decimal = row.try_get("additional_cost")?;
        let corrective: Decimal = row.try_get("corrective_cost")?;
        let cost = dec_add(
            dec_add(dec_add(material, operation, "cost")?, additional, "cost")?,
            corrective,
            "cost",
        )?;
        total_material = dec_add(total_material, material, "total_material")?;
        total_operation = dec_add(total_operation, operation, "total_operation")?;
        total_additional = dec_add(total_additional, additional, "total_additional")?;
        total_corrective = dec_add(total_corrective, corrective, "total_corrective")?;
        total_cost = dec_add(total_cost, cost, "total_cost")?;
        let hpp_per_unit = if qty.is_zero() {
            Decimal::ZERO
        } else {
            dec_div(cost, qty, "hpp_per_unit")?
        };
        items.push(json!({
            "work_order": row.try_get::<String, _>("name")?,
            "production_item": row.try_get::<Option<String>, _>("production_item")?,
            "qty": qty,
            "produced_qty": row.try_get::<Decimal, _>("produced_qty")?,
            "material_cost": material,
            "operation_cost": operation,
            "additional_cost": additional,
            "corrective_cost": corrective,
            "total_cost": cost,
            "hpp_per_unit": hpp_per_unit,
        }));
    }
    Ok(json!({
        "report": "manufacturing_cost",
        "company": body.company,
        "items": items,
        "total_material_cost": total_material,
        "total_operation_cost": total_operation,
        "total_additional_cost": total_additional,
        "total_corrective_cost": total_corrective,
        "total_cost": total_cost,
        "total": items.len(),
    }))
}

/// Executed quantity and realized operation cost per Work Order.
pub async fn work_order_progress(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    ensure_report_company(principal, &body.company)?;
    ensure_policy(state, principal, "work_order", PermissionAction::Report).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT wo.name, wo.production_item, wo.status, wo.qty, wo.produced_qty, \
                CASE \
                    WHEN EXISTS (SELECT 1 FROM doc_work_order_operation o WHERE o.parent = wo.name) THEN \
                        COALESCE(( \
                            SELECT MIN(op_completed) FROM ( \
                                SELECT COALESCE(SUM(jc2.total_completed_qty), 0) AS op_completed \
                                FROM doc_work_order_operation o \
                                LEFT JOIN doc_job_card jc2 \
                                       ON jc2.work_order = wo.name \
                                      AND jc2.operation = o.operation \
                                      AND jc2.docstatus = 1 \
                                WHERE o.parent = wo.name \
                                GROUP BY o.operation \
                            ) per_op \
                        ), 0) \
                    ELSE \
                        COALESCE(( \
                            SELECT MIN(op_completed) FROM ( \
                                SELECT SUM(jc2.total_completed_qty) AS op_completed \
                                FROM doc_job_card jc2 \
                                WHERE jc2.work_order = wo.name \
                                  AND jc2.docstatus = 1 \
                                GROUP BY jc2.operation \
                            ) per_jc_op \
                        ), 0) \
                END AS passed_qty, \
                COALESCE(SUM(jc.process_loss_qty), 0) AS rejected_qty, \
                COALESCE(SUM(jc.total_time_in_mins), 0) AS total_time_in_mins, \
                COALESCE(SUM(jc.total_time_in_mins / 60 \
                    * CASE WHEN jc.hour_rate <> 0 THEN jc.hour_rate \
                           ELSE COALESCE(w.hour_rate, 0) \
                                + COALESCE((SELECT SUM(c.operating_cost) \
                                            FROM doc_workstation_cost c \
                                            WHERE c.parent = w.name), 0) END), 0) AS operation_cost \
         FROM doc_work_order wo \
         LEFT JOIN doc_job_card jc ON jc.work_order = wo.name AND jc.docstatus = 1 \
         LEFT JOIN doc_workstation w ON w.name = jc.workstation \
         WHERE wo.company = $1 \
           AND wo.docstatus = 1 \
           AND ($2::date IS NULL OR COALESCE(wo.planned_start_date, wo.creation)::date >= $2) \
           AND ($3::date IS NULL OR COALESCE(wo.planned_start_date, wo.creation)::date <= $3) \
         GROUP BY wo.name, wo.production_item, wo.status, wo.qty, wo.produced_qty \
         ORDER BY wo.name",
    )
    .bind(&body.company)
    .bind(body.from_date)
    .bind(body.to_date)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let planned: Decimal = row.try_get("qty")?;
        let passed: Decimal = row.try_get("passed_qty")?;
        let progress_percent = if planned.is_zero() {
            Decimal::ZERO
        } else {
            dec_mul(
                dec_div(passed, planned, "progress_percent")?,
                Decimal::from(100),
                "progress_percent",
            )?
        };
        items.push(json!({
            "work_order": row.try_get::<String, _>("name")?,
            "production_item": row.try_get::<Option<String>, _>("production_item")?,
            "status": row.try_get::<Option<String>, _>("status")?,
            "planned_qty": planned,
            "produced_qty": row.try_get::<Decimal, _>("produced_qty")?,
            "passed_qty": passed,
            "rejected_qty": row.try_get::<Decimal, _>("rejected_qty")?,
            "pending_qty": dec_sub(planned, passed, "pending_qty")?,
            "total_time_in_mins": row.try_get::<Decimal, _>("total_time_in_mins")?,
            "operation_cost": row.try_get::<Decimal, _>("operation_cost")?,
            "progress_percent": progress_percent,
        }));
    }
    Ok(json!({
        "report": "work_order_progress",
        "company": body.company,
        "items": items,
        "total": items.len(),
    }))
}

pub async fn project_cost_summary(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
    ensure_report_company(principal, &body.company)?;
    ensure_policy(state, principal, "timesheet", PermissionAction::Read).await?;
    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let rows = sqlx::query(
        "SELECT COALESCE(NULLIF(d.project, ''), t.parent_project) AS project, \
                d.task AS task, \
                COALESCE(SUM(d.hours), 0) AS hours, \
                COALESCE(SUM(CASE WHEN d.is_billable THEN d.hours ELSE 0 END), 0) AS billable_hours, \
                COALESCE(SUM(COALESCE(d.costing_amount, 0)), 0) AS costing_amount, \
                COALESCE(SUM(COALESCE(d.billing_amount, 0)), 0) AS billing_amount \
         FROM doc_timesheet_detail d \
         JOIN doc_timesheet t ON t.name = d.parent AND d.parentfield = 'time_logs' \
         WHERE t.company = $1 AND t.docstatus = 1 \
           AND ($2::date IS NULL OR t.start_date >= $2) \
           AND ($3::date IS NULL OR t.end_date <= $3) \
         GROUP BY COALESCE(NULLIF(d.project, ''), t.parent_project), d.task \
         ORDER BY project NULLS LAST, task NULLS LAST",
    )
    .bind(&body.company)
    .bind(body.from_date)
    .bind(body.to_date)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let mut total_hours = Decimal::ZERO;
    let mut total_billable_hours = Decimal::ZERO;
    let mut total_costing = Decimal::ZERO;
    let mut total_billing = Decimal::ZERO;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let hours: Decimal = row.try_get("hours")?;
        let billable_hours: Decimal = row.try_get("billable_hours")?;
        let costing: Decimal = row.try_get("costing_amount")?;
        let billing: Decimal = row.try_get("billing_amount")?;
        total_hours = dec_add(total_hours, hours, "total_hours")?;
        total_billable_hours =
            dec_add(total_billable_hours, billable_hours, "total_billable_hours")?;
        total_costing = dec_add(total_costing, costing, "total_costing")?;
        total_billing = dec_add(total_billing, billing, "total_billing")?;
        items.push(json!({
            "project": row.try_get::<Option<String>, _>("project")?,
            "task": row.try_get::<Option<String>, _>("task")?,
            "hours": hours,
            "billable_hours": billable_hours,
            "costing_amount": costing,
            "billing_amount": billing,
            "gross_margin": dec_sub(billing, costing, "gross_margin")?,
        }));
    }
    Ok(json!({
        "report": "project_cost_summary",
        "company": body.company,
        "items": items,
        "total_hours": total_hours,
        "total_billable_hours": total_billable_hours,
        "total_costing_amount": total_costing,
        "total_billing_amount": total_billing,
        "gross_margin": dec_sub(total_billing, total_costing, "gross_margin")?,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_lists_manufacturing_reports() {
        assert!(CATALOG.iter().any(|(id, _)| *id == "manufacturing_cost"));
        assert!(CATALOG.iter().any(|(id, _)| *id == "work_order_progress"));
        // The original six financial reports stay listed.
        for id in [
            "general_ledger",
            "trial_balance",
            "profit_and_loss",
            "balance_sheet",
            "cash_flow",
            "accounts_aging",
        ] {
            assert!(CATALOG.iter().any(|(catalog_id, _)| *catalog_id == id));
        }
    }
}
