# 0002 — Dual Ed25519 Challenge-Response for Mutating AI Tools

Every mutating or secret-handling AI `FlowTool` call (8 confirmation-required tools plus `ui.simpan_draf` / `ui.jalankan_submit`) must execute via a two-phase server challenge (`POST /api/v1/ai/tools/prepare` -> `POST /api/v1/ai/tools/execute`) using an RFC 8785 canonical JSON SHA-256 hash (`CanonicalPayloadHash`), a server Ed25519 signature stored single-use in `sys_ai_confirmation_challenge` (TTL 120s), and a human-triggered desktop OS Keyring Ed25519 Device Key signature (`event.isTrusted === true` in an isolated `AiConfirmationDialog`), plus optional PIN/TOTP above nominal thresholds.

## Considered Options

- **Option A — Simple boolean `confirmed: true` flag from React UI**: Rejected because a compromised WebView or prompt-injected UI Bridge action could forge confirmation, modify arguments after preview (TOCTOU), or replay an old approval.
- **Option B — Server-side session confirmation without device key binding**: Rejected because it provides no cryptographic proof that a specific enrolled desktop device authorized the exact canonical payload hash.
- **Option C — Dual Ed25519 Challenge-Response bound to RFC 8785 `CanonicalPayloadHash` (Chosen)**: Binds server preview, payload bytes, single-use challenge ID, expiry, taint status, and enrolled desktop device key into one verifiable proof.

## Consequences

- `AiConfirmationDialog` is isolated outside `SemanticActionRegistry` (`UiBridge`) so no `UiAction` can query, focus, or click confirmation controls, and synthetic DOM clicks (`!event.isTrusted`) are rejected.
- External inputs (attachments, `ambil_halaman_web`, untrusted notes) pass through `UntrustedDataFence` with per-session random nonces and propagate a taint flag into `ChallengePreview` so the confirmation modal displays an explicit warning banner.
- Instant `KillSwitch` changes in Tier 0 invalidate `SessionGate` in `< 1 ms` and block both `/prepare` and `/execute`.
