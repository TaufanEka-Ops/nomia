# 0005 — Deterministic Stock Locking and Company-Scoped Repost Queue

Countimo prevents cross-item inventory deadlocks and concurrent overselling (`TC-STK-02`) by sorting stock lock keys lexicographically (`BTreeSet<StockLockKey>` on `(company, item_code, warehouse)` plus serial/batch IDs) and acquiring `pg_advisory_xact_lock` + `doc_bin FOR UPDATE` within one `AuthorizedTx`, while processing backdated submissions and `LandedCostVoucher` revaluations (`TC-STK-01`) through a durable `doc_repost_item_valuation` queue executed by `RepostItemValuationWorker` under `AuthorizedTx::begin_company_scoped` (`bypass_rls = 'off'`) emitting append-only `DeltaAdjustmentGl` rows.

## Considered Options

- **Option A — Lock warehouse rows in document line order with optimistic retry loops**: Rejected because reversed item orders across concurrent transactions (`A->B` vs `B->A`) trigger PostgreSQL deadlocks and force retry storms under UMKM contention.
- **Option B — Run background valuation reposting under a Tier 0 `bypass_rls = 'on'` database transaction**: Rejected because granting global RLS bypass to an asynchronous worker violates ADR-0001 multi-company isolation guarantees.
- **Option C — Sorted `BTreeSet<StockLockKey>` Locking + Company-Scoped `RepostItemValuationWorker` (Chosen)**: Eliminates A-B/B-A lock-order cycles, accounts for third-party `doc_stock_reservation_entry` holds, and preserves PostgreSQL Native RLS isolation during chronological replay.

## Consequences

- `StockEngine::lock_keys_for` emits deterministic `BTreeSet<StockLockKey>` sets, backed by `uq_bin_company_item_warehouse` and `idx_sre_active_item_wh` in `migrations/0041_phase2_indexes_and_assets.sql`.
- `AuthorizedTx::begin_company_scoped(pool, company)` sets `ROLE countimo_app`, `countimo.allowed_companies = company`, and `countimo.bypass_rls = 'off'` for `RepostItemValuationWorker` (`FOR UPDATE SKIP LOCKED` + `tokio::sync::Notify` + 15s fallback + `drain_once()`).
- `recompute_valuation_chain` replays `doc_stock_ledger_entry` via `idx_sle_replay_order` (`(posting_date, posting_time, creation)`) for FIFO (`stock_queue`) and Moving Average, appending balanced `DeltaAdjustmentGl` entries to `doc_gl_entry`.
