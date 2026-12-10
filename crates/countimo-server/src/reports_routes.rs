//! Financial report routes backed by `doc_gl_entry` (trial balance & general ledger).

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use chrono::NaiveDate;
use countimo_rbac::AuthorizedTx;
use countimo_types::AuthPrincipal;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;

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
];

async fn catalog(
    State(_state): State<AppState>,
    ApiV1Principal(_principal): ApiV1Principal,
) -> Json<Value> {
    let items: Vec<Value> = CATALOG
        .iter()
        .map(|(id, label)| {
            json!({
                "id": id,
                "label": label,
                "available": matches!(*id, "general_ledger" | "trial_balance" | "profit_and_loss" | "balance_sheet"),
            })
        })
        .collect();
    Json(json!({ "items": items, "total": items.len() }))
}

async fn run(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<RunReportRequest>,
) -> Result<Json<Value>, ServerError> {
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
    match id.as_str() {
        "trial_balance" => Ok(Json(trial_balance(&state, &principal, &body).await?)),
        "general_ledger" => Ok(Json(general_ledger(&state, &principal, &body).await?)),
        "profit_and_loss" => Ok(Json(profit_and_loss(&state, &principal, &body).await?)),
        "balance_sheet" => Ok(Json(balance_sheet(&state, &principal, &body).await?)),
        other => Err(ServerError::Validation(format!(
            "laporan '{other}' belum tersedia pada server (catalog available=false)"
        ))),
    }
}

pub async fn trial_balance(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Value, ServerError> {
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
        total_debit += debit;
        total_credit += credit;
        items.push(json!({
            "account": row.try_get::<Option<String>, _>("account")?,
            "debit": debit,
            "credit": credit,
            "balance": debit - credit,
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
    let income = totals
        .iter()
        .filter(|(root, _, _)| root == "Income")
        .map(|(_, debit, credit)| *credit - *debit)
        .sum::<Decimal>();
    let expense = totals
        .iter()
        .filter(|(root, _, _)| root == "Expense")
        .map(|(_, debit, credit)| *debit - *credit)
        .sum::<Decimal>();
    Ok(json!({
        "report": "profit_and_loss",
        "company": body.company,
        "income": income,
        "expense": expense,
        "net_profit": income - expense,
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
            "Asset" => assets += debit - credit,
            "Liability" => liabilities += credit - debit,
            "Equity" => equity += credit - debit,
            "Income" => income += credit - debit,
            "Expense" => expense += debit - credit,
            _ => {}
        }
    }
    let net_profit = income - expense;
    let equity_with_profit = equity + net_profit;
    Ok(json!({
        "report": "balance_sheet",
        "company": body.company,
        "assets": assets,
        "liabilities": liabilities,
        "equity": equity,
        "provisional_profit_or_loss": net_profit,
        "balanced": assets == liabilities + equity_with_profit,
    }))
}

async fn root_totals(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &RunReportRequest,
) -> Result<Vec<(String, Decimal, Decimal)>, ServerError> {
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
