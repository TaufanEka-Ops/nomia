# 0003 — Rust Tauri Agent Loop and Server-Driven Lazy Schemas

Countimo runs the entire AI agent loop, LLM provider HTTP calls, API key storage (OS Keyring), and 24-format attachment extraction inside the desktop's Rust `src-tauri` process (`countimo-agent-core`) while `countimo-server` hosts zero LLM inference and serves `GET /api/v1/boot` and `GET /api/v1/meta/doctypes/{slug}` (ETag + `permlevel` projection) on demand for the React client's 64-entry LRU schema cache.

## Considered Options

- **Option A — Run LLM orchestration & store user LLM API keys on `countimo-server`**: Rejected because a single UMKM server PC (often low-spec) would bear concurrent LLM/PDF extraction load and hold third-party API secrets for all client desktops.
- **Option B — Run LLM orchestration in WebView TypeScript & bundle all 826 DocType JSON schemas eagerly in Vite**: Rejected because WebView JS exposes LLM API keys to XSS/DOM inspection and eager-bundling 826 schemas (`> 14,000` fields) bloats desktop bundle size, startup memory, and ignores `Module Profile` / `permlevel` security filtering.
- **Option C — Rust `src-tauri` `countimo-agent-core` + Server-Driven Lazy Schemas (Chosen)**: Keeps LLM API keys strictly in OS Keyring, keeps server CPU free of LLM work (`TC-AI-04`), and ensures clients only receive metadata permitted by their `Module Profile`, `DocPerm`, and `permlevel`.

## Consequences

- `apps/desktop/src-tauri` hosts `countimo-agent-core` (`OpenAiCompat`, `Gemini`, `Anthropic`, `Ollama` via `reqwest` with `rustls`), never returning raw LLM secrets to TypeScript.
- `countimo-codegen` emits `0001_sys_core.sql` and deterministic per-module migrations `0010..0040_mod_<module>.sql` (31 tabled modules out of 35 active; `0002_sys_auth_rbac.sql` and `0003_seed_rbac_defaults.sql` are owned by `countimo-rbac`), and stops generating 826 bundled `apps/desktop/src/generated/schemas/*.json` files in `Sub-Milestone 1B`.
- `countimo-agent-core` accesses Phase 2/3 domain actions, reports, and knowledge search exclusively through the `DomainProvider` trait seam so Phase 1 compiles and ships cleanly with honest Phase 2/3 stubs.
