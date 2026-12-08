# 0004 — Pure-Rust Domain Crates and Unified DocumentLifecycleEngine

Countimo isolates Phase 2 accounting, stock, manufacturing, CoreTax, and print logic inside 100% pure-Rust, zero-`sqlx` domain crates (`countimo-ledger`, `countimo-stock`, `countimo-manufacturing`, `countimo-coretax`, `countimo-print`) that emit deterministic `PostingPlan`s, while one unified `DocumentLifecycleEngine` in `countimo-server` routes both REST CRUD (`/submit`, `/cancel`, `/amend`) and AI Gate mutations (`ai_gate.rs`) across ~35 typed core Submittables and ~26 secondary Submittables (via Validated Generic Submittable Lifecycle) using `DualMarkCancel` and bounded `RoundOffTolerance` (`SUM(debit_base) == SUM(credit_base)` exact to `0.000000000`).

## Considered Options

- **Option A — Embed `sqlx` queries and posting logic directly inside Axum handlers**: Rejected because coupling domain math to database I/O prevents running `10.000` `proptest` invariants (`TC-ACC-01`) offline and risks diverging `docstatus` rules between REST endpoints and `ai_gate.rs`.
- **Option B — Hard-delete cancelled ledger rows and allow unbounded rounding adjustments**: Rejected because mutating or deleting submitted `doc_gl_entry`/`doc_payment_ledger_entry` rows destroys auditability, while unbounded auto-rounding can silently mask real accounting imbalances.
- **Option C — Pure-Rust Domain Crates + Unified `DocumentLifecycleEngine` + `DualMarkCancel` & Bounded Round-Off (Chosen)**: Guarantees zero-I/O property-testable math, single-seam `AuthorizedTx` enforcement, immutable audit trails netting to `0,00`, and strict `round_off_account` tolerance (`Rp 1,00` IDR / `0.01` FX default).

## Consequences

- `countimo-ledger`, `countimo-stock`, `countimo-manufacturing`, `countimo-coretax`, and `countimo-print` carry zero `sqlx` dependencies in `Cargo.toml` and `cargo tree`.
- `DocumentLifecycleEngine` (`crates/countimo-server/src/lifecycle.rs`) owns all `docstatus` (`0 -> 1 -> 2`) and `Amend` (`...-1`) transitions, enforcing post-submit immutability, `AuthorizationRule`, and `doc_company.accounts_frozen_till_date` checks.
- `LedgerEngine::plan_cancel` marks `doc_gl_entry.is_cancelled = true` and `doc_payment_ledger_entry.delinked = true` with symmetric reverse rows, while `plan_submit` aborts if imbalance exceeds configured `RoundOffTolerance` (`TC-ACC-01`, `TC-ACC-02`).
