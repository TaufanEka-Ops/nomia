//! Company-scoped stock document lifecycle: validated submit with deterministic lock ordering.
//!
//! 5B scope: interactive `POST /api/v1/stock/vouchers/submit` persists SLE/Bin/GL atomically and
//! enqueues a `Repost Item Valuation` when the posting date is backdated (`TC-STK-01/02`).

use std::collections::BTreeSet;

use axum::Json;
use axum::extract::State;
use axum::routing::post;
use countimo_rbac::AuthorizedTx;
use countimo_stock::{
    StockBin, StockEngine, StockLockKey, StockQueueLayer, StockState, StockVoucherInput,
};
use countimo_types::{AuthPrincipal, Money, Quantity};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Row};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::repost_worker::{insert_gl_entry, load_stock_context};

/// Result of one successful stock submit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubmitOutcome {
    pub voucher_type: String,
    pub voucher_no: String,
    pub stock_ledger_entries: usize,
    pub gl_entries: usize,
    pub repost_queued: usize,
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
        if !principal
            .allowed_companies
            .iter()
            .any(|allowed| allowed == company)
        {
            return Err(ServerError::Forbidden(format!(
                "principal tidak berwenang pada company '{company}'"
            )));
        }
        let locks = StockEngine.lock_keys_for(std::slice::from_ref(voucher), company);
        if locks.is_empty() {
            return Err(ServerError::Validation(
                "voucher tidak menyentuh gudang mana pun".to_owned(),
            ));
        }

        let mut tx = AuthorizedTx::begin(&self.pool, principal).await?;
        let ctx = load_stock_context(tx.tx_mut(), company).await?;
        acquire_locks(tx.tx_mut(), &locks).await?;
        let initial = load_bins(tx.tx_mut(), company, &locks).await?;
        let plan = StockEngine
            .plan_submit(voucher, &ctx, &initial)
            .map_err(|err| ServerError::Validation(err.to_string()))?;
        let backdated = is_backdated(tx.tx_mut(), company, &locks, voucher.posting_date()).await?;

        for entry in &plan.stock_ledger_entries {
            insert_sle(tx.tx_mut(), entry).await?;
        }
        apply_bins(tx.tx_mut(), company, &locks, &plan.resulting_state).await?;

        let gl_entries = plan
            .ledger_posting_plan
            .as_ref()
            .map(|gl| gl.gl_entries.len())
            .unwrap_or(0);
        if let Some(gl) = &plan.ledger_posting_plan {
            for (index, entry) in gl.gl_entries.iter().enumerate() {
                insert_gl_entry(
                    tx.tx_mut(),
                    &format!("{}-{}", voucher.voucher_no(), voucher.voucher_type()),
                    index,
                    entry,
                )
                .await?;
            }
        }

        let repost_queued = if backdated {
            enqueue_repost(tx.tx_mut(), voucher, &locks).await?
        } else {
            0
        };

        tx.commit().await?;
        Ok(SubmitOutcome {
            voucher_type: voucher.voucher_type().to_owned(),
            voucher_no: voucher.voucher_no().to_owned(),
            stock_ledger_entries: plan.stock_ledger_entries.len(),
            gl_entries,
            repost_queued,
        })
    }
}

async fn acquire_locks(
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

async fn load_bins(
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

async fn is_backdated(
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

async fn insert_sle(
    conn: &mut PgConnection,
    entry: &countimo_stock::StockLedgerEntry,
) -> Result<(), ServerError> {
    sqlx::query(
        "INSERT INTO doc_stock_ledger_entry \
            (name, posting_date, posting_time, item_code, warehouse, voucher_type, voucher_no, \
             voucher_detail_no, actual_qty, qty_after_transaction, incoming_rate, outgoing_rate, \
             valuation_rate, stock_value, stock_value_difference, stock_queue, company, \
             is_cancelled) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
                 FALSE)",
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
    .execute(&mut *conn)
    .await?;
    Ok(())
}

async fn apply_bins(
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

async fn enqueue_repost(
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

/// `POST /api/v1/stock/vouchers/submit` body.
#[derive(Debug, Clone, Deserialize)]
pub struct SubmitStockRequest {
    pub company: String,
    pub voucher: StockVoucherInput,
}

/// Router for interactive stock submit.
pub fn router() -> axum::Router<AppState> {
    axum::Router::new().route("/api/v1/stock/vouchers/submit", post(submit_stock))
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
