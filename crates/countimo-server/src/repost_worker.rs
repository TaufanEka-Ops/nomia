//! Company-scoped `Repost Item Valuation` worker (ADR-0005).
//!
//! Replays a stock ledger chain in `(posting_date, posting_time, creation)` order, then appends
//! balanced `DeltaAdjustmentGl` rows. Never deletes or rewrites historical vouchers.

use std::collections::BTreeSet;
use std::str::FromStr;

use axum::Json;
use axum::extract::State;
use chrono::{NaiveDate, NaiveTime};
use countimo_ledger::{
    AccountReportType, AccountRootType, LedgerAccountKind, LedgerAccountMeta, LedgerContext,
    PlannedGlEntry, PlannedPaymentLedgerEntry, RepostReference, YesNoFlag,
};
use countimo_rbac::AuthorizedTx;
use countimo_stock::{StockContext, StockEngine, StockEvent, StockGlConfig, empty_state};
use countimo_types::{Money, Quantity, ValuationMethod};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Row};

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;

/// Router for the repost queue indicator (`GET /api/v1/stock/repost-queue`).
pub fn router() -> axum::Router<AppState> {
    axum::Router::new().route("/api/v1/stock/repost-queue", axum::routing::get(list_queue))
}

/// Lists queued/in-progress/failed repost jobs for the caller's allowed companies.
pub async fn list_queue(
    State(state): State<AppState>,
    ApiV1Principal(principal): ApiV1Principal,
) -> Result<Json<Value>, ServerError> {
    let mut tx = AuthorizedTx::begin(&state.pool, &principal).await?;
    let rows = sqlx::query(
        "SELECT name, company, item_code, warehouse, posting_date, status, error_log, creation \
         FROM doc_repost_item_valuation \
         WHERE status IN ('Queued', 'In Progress', 'Failed') \
         ORDER BY creation DESC LIMIT 100",
    )
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    tx.commit().await?;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(json!({
            "name": row.try_get::<String, _>("name")?,
            "company": row.try_get::<Option<String>, _>("company")?,
            "item_code": row.try_get::<Option<String>, _>("item_code")?,
            "warehouse": row.try_get::<Option<String>, _>("warehouse")?,
            "posting_date": row.try_get::<Option<NaiveDate>, _>("posting_date")?,
            "status": row.try_get::<Option<String>, _>("status")?,
            "error_log": row.try_get::<Option<String>, _>("error_log")?,
        }));
    }
    let total = items.len();
    Ok(Json(json!({ "items": items, "total": total })))
}

/// Durable worker that drains `doc_repost_item_valuation` under `AuthorizedTx::begin_company_scoped`.
#[derive(Debug, Clone)]
pub struct RepostItemValuationWorker {
    pool: PgPool,
}

impl RepostItemValuationWorker {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Number of queue rows still waiting.
    pub async fn pending_count(&self) -> Result<i64, ServerError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM doc_repost_item_valuation WHERE status = 'Queued'",
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(count)
    }

    /// Processes up to `limit` queued rows across companies; returns the number completed.
    ///
    /// Exposed for deterministic tests (`TC-STK-01`). Production uses [`Self::spawn_with_interval`].
    pub async fn drain_once(&self, limit: i64) -> Result<u64, ServerError> {
        if limit <= 0 {
            return Ok(0);
        }
        let companies: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT company FROM doc_repost_item_valuation \
             WHERE status = 'Queued' AND company IS NOT NULL",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut processed = 0u64;
        'outer: for company in companies {
            loop {
                if processed >= limit as u64 {
                    break 'outer;
                }
                let mut tx = AuthorizedTx::begin_company_scoped(&self.pool, &company).await?;
                let row = sqlx::query(
                    "SELECT name, item_code, warehouse, posting_date \
                     FROM doc_repost_item_valuation \
                     WHERE status = 'Queued' AND company = $1 \
                     ORDER BY creation, name FOR UPDATE SKIP LOCKED LIMIT 1",
                )
                .bind(&company)
                .fetch_optional(&mut **tx.tx_mut())
                .await?;
                let Some(row) = row else {
                    break;
                };
                let name: String = row.try_get("name")?;
                let item_code: String = row.try_get("item_code")?;
                let warehouse: String = row.try_get("warehouse")?;
                let posting_date: Option<NaiveDate> = row.try_get("posting_date")?;
                let posting_date = posting_date.unwrap_or_else(|| chrono::Utc::now().date_naive());

                sqlx::query("SAVEPOINT sp_repost")
                    .execute(&mut **tx.tx_mut())
                    .await?;
                match process_queue_row(
                    tx.tx_mut(),
                    &company,
                    &name,
                    &item_code,
                    &warehouse,
                    posting_date,
                )
                .await
                {
                    Ok(_) => {
                        sqlx::query("RELEASE SAVEPOINT sp_repost")
                            .execute(&mut **tx.tx_mut())
                            .await?;
                        sqlx::query(
                            "UPDATE doc_repost_item_valuation \
                             SET status = 'Completed', error_log = NULL, modified = NOW() \
                             WHERE name = $1",
                        )
                        .bind(&name)
                        .execute(&mut **tx.tx_mut())
                        .await?;
                        tx.commit().await?;
                        processed += 1;
                    }
                    Err(err) => {
                        sqlx::query("ROLLBACK TO SAVEPOINT sp_repost")
                            .execute(&mut **tx.tx_mut())
                            .await?;
                        sqlx::query("RELEASE SAVEPOINT sp_repost")
                            .execute(&mut **tx.tx_mut())
                            .await?;
                        sqlx::query(
                            "UPDATE doc_repost_item_valuation \
                             SET status = 'Failed', error_log = $2, modified = NOW() \
                             WHERE name = $1",
                        )
                        .bind(&name)
                        .bind(err.to_string())
                        .execute(&mut **tx.tx_mut())
                        .await?;
                        tx.commit().await?;
                        tracing::warn!(
                            queue = %name,
                            company = %company,
                            error = %err,
                            "repost item valuation ditandai Failed; melanjutkan antrean berikutnya"
                        );
                    }
                }
            }
        }
        Ok(processed)
    }

    /// Spawns the background `Repost Item Valuation` loop with a bounded polling interval.
    pub fn spawn_with_interval(self, interval: std::time::Duration) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            if interval.is_zero() {
                return;
            }
            let mut ticker = tokio::time::interval(interval);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                ticker.tick().await;
                if let Err(err) = self.drain_once(64).await {
                    tracing::error!(error = %err, "siklus worker repost item valuation gagal");
                }
            }
        })
    }
}

async fn process_queue_row(
    conn: &mut PgConnection,
    company: &str,
    queue_name: &str,
    item_code: &str,
    warehouse: &str,
    posting_date: NaiveDate,
) -> Result<usize, ServerError> {
    let events = load_events(conn, company, item_code, warehouse).await?;
    if events.is_empty() {
        return Ok(0);
    }
    let ctx = load_stock_context(conn, company).await?;
    let old_gl = load_old_gl(conn, company, &events).await?;
    let repost_ref = RepostReference {
        voucher_type: "Repost Item Valuation".to_owned(),
        voucher_no: queue_name.to_owned(),
        posting_date,
        company: company.to_owned(),
        finance_book: None,
        remarks: Some(format!("Repost {item_code}/{warehouse}")),
    };
    let plan = StockEngine
        .plan_repost(&events, &empty_state(), &old_gl, &repost_ref, &ctx)
        .map_err(|err| ServerError::Validation(err.to_string()))?;
    for (index, entry) in plan.delta_gl.iter().enumerate() {
        insert_gl_entry(conn, queue_name, index, entry).await?;
    }
    Ok(plan.delta_gl.len())
}

pub(crate) async fn load_events(
    conn: &mut PgConnection,
    company: &str,
    item_code: &str,
    warehouse: &str,
) -> Result<Vec<StockEvent>, ServerError> {
    let rows = sqlx::query(
        "SELECT posting_date, posting_time, item_code, warehouse, actual_qty, incoming_rate, \
                voucher_type, voucher_no, voucher_detail_no, \
                (EXTRACT(EPOCH FROM creation) * 1000000)::bigint AS creation_us \
         FROM doc_stock_ledger_entry \
         WHERE company = $1 AND item_code = $2 AND warehouse = $3 AND is_cancelled = FALSE \
         ORDER BY posting_date, posting_time, creation, name",
    )
    .bind(company)
    .bind(item_code)
    .bind(warehouse)
    .fetch_all(&mut *conn)
    .await?;

    let mut events = Vec::with_capacity(rows.len());
    for row in rows {
        let posting_date: Option<NaiveDate> = row.try_get("posting_date")?;
        let posting_time: Option<NaiveTime> = row.try_get("posting_time")?;
        let Some(posting_date) = posting_date else {
            continue;
        };
        events.push(StockEvent {
            posting_date,
            posting_time: posting_time.unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap()),
            creation: row.try_get::<i64, _>("creation_us")?.max(0) as u64,
            item_code: row.try_get("item_code")?,
            warehouse: row.try_get("warehouse")?,
            actual_qty: Quantity::new(row.try_get("actual_qty")?),
            incoming_rate: Money::new(row.try_get("incoming_rate")?),
            voucher_type: row
                .try_get::<Option<String>, _>("voucher_type")?
                .unwrap_or_default(),
            voucher_no: row
                .try_get::<Option<String>, _>("voucher_no")?
                .unwrap_or_default(),
            voucher_detail_no: row.try_get("voucher_detail_no")?,
        });
    }
    Ok(events)
}

async fn load_old_gl(
    conn: &mut PgConnection,
    company: &str,
    events: &[StockEvent],
) -> Result<Vec<PlannedGlEntry>, ServerError> {
    let vouchers: BTreeSet<String> = events
        .iter()
        .filter(|event| !event.voucher_no.is_empty())
        .map(|event| event.voucher_no.clone())
        .collect();
    if vouchers.is_empty() {
        return Ok(Vec::new());
    }
    let vouchers: Vec<String> = vouchers.into_iter().collect();
    let rows = sqlx::query(
        "SELECT posting_date, transaction_date, fiscal_year, due_date, company, account, \
                account_currency, against, party_type, party, voucher_type, voucher_no, \
                voucher_subtype, voucher_detail_no, against_voucher_type, against_voucher, \
                transaction_currency, transaction_exchange_rate, \
                reporting_currency_exchange_rate, debit, credit, \
                debit_in_account_currency, credit_in_account_currency, \
                debit_in_transaction_currency, credit_in_transaction_currency, \
                debit_in_reporting_currency, credit_in_reporting_currency, cost_center, project, \
                finance_book, is_opening, is_advance, is_cancelled, remarks \
         FROM doc_gl_entry \
         WHERE company = $1 AND is_cancelled = FALSE AND voucher_no = ANY($2) \
         ORDER BY posting_date, voucher_no, idx, name",
    )
    .bind(company)
    .bind(&vouchers)
    .fetch_all(&mut *conn)
    .await?;

    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(posting_date) = row.try_get::<Option<NaiveDate>, _>("posting_date")? else {
            continue;
        };
        entries.push(PlannedGlEntry {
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
            reporting_currency_exchange_rate: row.try_get("reporting_currency_exchange_rate")?,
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

pub(crate) async fn insert_gl_entry(
    conn: &mut PgConnection,
    queue_name: &str,
    index: usize,
    entry: &PlannedGlEntry,
) -> Result<(), ServerError> {
    let prefix: String = queue_name.chars().take(100).collect();
    let name = format!("GL-{prefix}-{index:03}");
    sqlx::query(
        "INSERT INTO doc_gl_entry ( \
            name, posting_date, transaction_date, fiscal_year, due_date, company, account, \
            account_currency, against, party_type, party, voucher_type, voucher_no, \
            voucher_subtype, voucher_detail_no, against_voucher_type, against_voucher, \
            transaction_currency, transaction_exchange_rate, reporting_currency_exchange_rate, \
            debit, credit, debit_in_account_currency, credit_in_account_currency, \
            debit_in_transaction_currency, credit_in_transaction_currency, \
            debit_in_reporting_currency, credit_in_reporting_currency, cost_center, project, \
            finance_book, is_opening, is_advance, is_cancelled, remarks \
         ) VALUES ( \
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
            $18, $19, $20, $21, $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, \
            $34, $35 \
         )",
    )
    .bind(name)
    .bind(entry.posting_date)
    .bind(entry.transaction_date)
    .bind(&entry.fiscal_year)
    .bind(entry.due_date)
    .bind(&entry.company)
    .bind(&entry.account)
    .bind(&entry.account_currency)
    .bind(&entry.against)
    .bind(&entry.party_type)
    .bind(&entry.party)
    .bind(&entry.voucher_type)
    .bind(&entry.voucher_no)
    .bind(&entry.voucher_subtype)
    .bind(&entry.voucher_detail_no)
    .bind(&entry.against_voucher_type)
    .bind(&entry.against_voucher)
    .bind(&entry.transaction_currency)
    .bind(entry.transaction_exchange_rate)
    .bind(entry.reporting_currency_exchange_rate)
    .bind(entry.debit)
    .bind(entry.credit)
    .bind(entry.debit_in_account_currency)
    .bind(entry.credit_in_account_currency)
    .bind(entry.debit_in_transaction_currency)
    .bind(entry.credit_in_transaction_currency)
    .bind(entry.debit_in_reporting_currency)
    .bind(entry.credit_in_reporting_currency)
    .bind(&entry.cost_center)
    .bind(&entry.project)
    .bind(&entry.finance_book)
    .bind(entry.is_opening.as_str())
    .bind(entry.is_advance.as_str())
    .bind(entry.is_cancelled)
    .bind(&entry.remarks)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub(crate) async fn insert_payment_ledger_entry(
    conn: &mut PgConnection,
    prefix: &str,
    index: usize,
    entry: &PlannedPaymentLedgerEntry,
) -> Result<(), ServerError> {
    let prefix: String = prefix.chars().take(100).collect();
    let name = format!("PLE-{prefix}-{index:03}");
    sqlx::query(
        "INSERT INTO doc_payment_ledger_entry \
            (name, posting_date, company, account_type, account, party_type, party, due_date, \
             voucher_detail_no, cost_center, finance_book, voucher_type, voucher_no, \
             against_voucher_type, against_voucher_no, amount, account_currency, \
             amount_in_account_currency, delinked, remarks, project) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
                 $18, $19, $20, $21)",
    )
    .bind(name)
    .bind(entry.posting_date)
    .bind(&entry.company)
    .bind(entry.account_type.as_str())
    .bind(&entry.account)
    .bind(&entry.party_type)
    .bind(&entry.party)
    .bind(entry.due_date)
    .bind(&entry.voucher_detail_no)
    .bind(&entry.cost_center)
    .bind(&entry.finance_book)
    .bind(&entry.voucher_type)
    .bind(&entry.voucher_no)
    .bind(&entry.against_voucher_type)
    .bind(&entry.against_voucher_no)
    .bind(entry.amount)
    .bind(&entry.account_currency)
    .bind(entry.amount_in_account_currency)
    .bind(entry.delinked)
    .bind(&entry.remarks)
    .bind(&entry.project)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub(crate) async fn load_stock_context(
    conn: &mut PgConnection,
    company: &str,
) -> Result<StockContext, ServerError> {
    let row = sqlx::query(
        "SELECT name, default_currency, valuation_method, enable_perpetual_inventory, \
                default_inventory_account, stock_adjustment_account, \
                stock_received_but_not_billed \
         FROM doc_company WHERE name = $1",
    )
    .bind(company)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("company '{company}'")))?;

    let description: Option<String> = row.try_get("name")?;
    let company_name = description.unwrap_or_else(|| company.to_owned());
    let currency: Option<String> = row.try_get("default_currency")?;
    let currency = currency.unwrap_or_else(|| "IDR".to_owned());
    let method_raw: Option<String> = row.try_get("valuation_method")?;
    let valuation_method = ValuationMethod::from_str(method_raw.as_deref().unwrap_or("FIFO"))
        .unwrap_or(ValuationMethod::Fifo);
    let perpetual: bool = row.try_get("enable_perpetual_inventory")?;
    let inventory_account: Option<String> = row.try_get("default_inventory_account")?;
    let adjustment_account: Option<String> = row.try_get("stock_adjustment_account")?;
    let srnb_account: Option<String> = row.try_get("stock_received_but_not_billed")?;

    let account_rows = sqlx::query(
        "SELECT name, account_name, account_number, parent_account, lft, rgt, is_group, \
                disabled, freeze_account, root_type, account_type, account_currency \
         FROM doc_account WHERE company = $1 ORDER BY name",
    )
    .bind(company)
    .fetch_all(&mut *conn)
    .await?;

    let mut metas = Vec::with_capacity(account_rows.len());
    for account in account_rows {
        let root_raw: Option<String> = account.try_get("root_type")?;
        let Some(root) = root_raw.as_deref().and_then(root_type) else {
            continue;
        };
        let account_type: Option<String> = account.try_get("account_type")?;
        let kind = account_kind(account_type.as_deref());
        let account_currency: Option<String> = account.try_get("account_currency")?;
        let mut meta = LedgerAccountMeta::leaf(
            account.try_get::<String, _>("name")?,
            &company_name,
            root,
            kind,
            account_currency.unwrap_or_else(|| currency.clone()),
        );
        meta.account_name = account.try_get("account_name")?;
        meta.account_number = account.try_get("account_number")?;
        meta.parent_account = account.try_get("parent_account")?;
        meta.lft = account.try_get("lft")?;
        meta.rgt = account.try_get("rgt")?;
        meta.is_group = account.try_get("is_group")?;
        meta.disabled = account.try_get("disabled")?;
        meta.freeze_account = account
            .try_get::<Option<String>, _>("freeze_account")?
            .as_deref()
            == Some("Yes");
        meta.report_type = report_type(kind);
        metas.push(meta);
    }

    let find_kind = |kind: LedgerAccountKind| {
        metas
            .iter()
            .find(|meta| meta.kind == kind && !meta.is_group && !meta.disabled)
            .map(|meta| meta.name.clone())
    };
    let inventory = inventory_account
        .filter(|value| !value.is_empty())
        .or_else(|| find_kind(LedgerAccountKind::Stock))
        .ok_or_else(|| {
            ServerError::Validation(format!(
                "akun persediaan belum dikonfigurasi untuk {company}"
            ))
        })?;
    let wip = metas
        .iter()
        .find(|meta| {
            meta.kind == LedgerAccountKind::Stock
                && !meta.is_group
                && !meta.disabled
                && meta.name != inventory
        })
        .map(|meta| meta.name.clone())
        .unwrap_or_else(|| inventory.clone());
    let cogs = find_kind(LedgerAccountKind::CostOfGoodsSold).ok_or_else(|| {
        ServerError::Validation(format!("akun HPP belum dikonfigurasi untuk {company}"))
    })?;
    let srnb = srnb_account
        .filter(|value| !value.is_empty())
        .or_else(|| find_kind(LedgerAccountKind::StockReceivedButNotBilled))
        .ok_or_else(|| {
            ServerError::Validation(format!("akun SRNB belum dikonfigurasi untuk {company}"))
        })?;
    let adjustment = adjustment_account
        .filter(|value| !value.is_empty())
        .or_else(|| find_kind(LedgerAccountKind::StockAdjustment))
        .ok_or_else(|| {
            ServerError::Validation(format!(
                "akun penyesuaian persediaan belum dikonfigurasi untuk {company}"
            ))
        })?;

    let mut ledger = LedgerContext::new(&company_name, &currency, metas);
    ledger.base_precision = 9;
    Ok(StockContext {
        company: company_name,
        posting_time: NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
        creation_seed: 0,
        valuation_method,
        perpetual_inventory: perpetual,
        ledger,
        gl: StockGlConfig {
            inventory_account: inventory,
            wip_account: wip,
            cogs_account: cogs,
            srnb_account: srnb,
            inventory_adjustment_account: adjustment,
        },
    })
}

fn root_type(raw: &str) -> Option<AccountRootType> {
    match raw {
        "Asset" => Some(AccountRootType::Asset),
        "Liability" => Some(AccountRootType::Liability),
        "Income" => Some(AccountRootType::Income),
        "Expense" => Some(AccountRootType::Expense),
        "Equity" => Some(AccountRootType::Equity),
        _ => None,
    }
}

fn report_type(kind: LedgerAccountKind) -> AccountReportType {
    match kind {
        LedgerAccountKind::CostOfGoodsSold
        | LedgerAccountKind::Depreciation
        | LedgerAccountKind::Income
        | LedgerAccountKind::Expense => AccountReportType::ProfitAndLoss,
        _ => AccountReportType::BalanceSheet,
    }
}

fn account_kind(account_type: Option<&str>) -> LedgerAccountKind {
    match account_type.unwrap_or_default() {
        "Receivable" => LedgerAccountKind::Receivable,
        "Payable" => LedgerAccountKind::Payable,
        "Bank" => LedgerAccountKind::Bank,
        "Cash" => LedgerAccountKind::Cash,
        "Stock" => LedgerAccountKind::Stock,
        "Stock Received But Not Billed" => LedgerAccountKind::StockReceivedButNotBilled,
        "Service Received But Not Billed" => LedgerAccountKind::ServiceReceivedButNotBilled,
        "Stock Adjustment" => LedgerAccountKind::StockAdjustment,
        "Cost of Goods Sold" => LedgerAccountKind::CostOfGoodsSold,
        "Tax" => LedgerAccountKind::Tax,
        "Round Off" | "Round Off for Opening" => LedgerAccountKind::RoundOff,
        "Fixed Asset" => LedgerAccountKind::FixedAsset,
        "Accumulated Depreciation" => LedgerAccountKind::AccumulatedDepreciation,
        "Capital Work in Progress" => LedgerAccountKind::CapitalWorkInProgress,
        "Depreciation" => LedgerAccountKind::Depreciation,
        "Equity" => LedgerAccountKind::Equity,
        "Income Account" | "Direct Income" | "Indirect Income" => LedgerAccountKind::Income,
        "Expense Account" | "Direct Expense" | "Indirect Expense" => LedgerAccountKind::Expense,
        _ => LedgerAccountKind::General,
    }
}
