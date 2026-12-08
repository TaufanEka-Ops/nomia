# 0006 — Pure-Rust Customizable Print Pipeline and CoreTax Schema Versioning

Countimo renders invoices, receipts, spreadsheets, and HTML print previews (`countimo-print`) in pure Rust via `PrintDocument` IR and `PrintLayoutSpec` (`pdf-writer`, `lopdf`, ESC/POS 58/80mm + 1-bit `GS v 0` logos, `rust_xlsxwriter`, and `@page` millimeter HTML with native OS Print Dialog + Tauri `print_escpos_raw`), while isolating Indonesian DJP CoreTax export (`countimo-coretax`) behind `CoreTaxSchemaVersion::V1` (`quick-xml` `<TaxInvoiceBulk>`) and atomic `FOR UPDATE SKIP LOCKED` NSFP allocation (`TC-TAX-01`).

## Considered Options

- **Option A — Bundle headless Chromium/wkhtmltopdf for PDF generation and hardcode unversioned CoreTax XML strings**: Rejected because shipping a headless browser bloats low-spec UMKM desktops (`2 vCPU / 4 GB RAM`) and unversioned XML builders break cleanly isolating future DJP schema revisions.
- **Option B — Store uploaded company logos on unauthenticated local disk paths and allocate NSFP numbers without row locks**: Rejected because file paths bypass PostgreSQL company RLS and unlocked `SELECT` queries cause duplicate tax serial assignment under concurrent invoice exports.
- **Option C — Pure-Rust `pdf-writer`/ESC-POS/`rust_xlsxwriter` + RLS `sys_company_asset` + Versioned `CoreTaxSchemaVersion::V1` & `SKIP LOCKED` NSFP (Chosen)**: Keeps desktop footprint minimal, supports customizable `A4/A5/F4/Letter/Thermal58/Thermal80/Custom` millimeter layouts, secures logos per company, and guarantees strict DJP XML + NSFP integrity.

## Consequences

- `migrations/0041_phase2_indexes_and_assets.sql` adds RLS-protected `sys_company_asset` (referenced via `asset:<uuid>`, PNG/JPEG `<= 2 MB` magic-byte validated) and expands `doc_print_format.paper_size` CHECK to allow `'F4'` and `'Custom'`.
- `countimo-print` renders PNG (`FlateDecode` + `SMask`) and JPEG (`DCTDecode` via `jpeg-decoder` with `default-features = false`) into `lopdf`-validated PDFs, ESC/POS thermal streams, `.xlsx`/CSV, and XSS-safe `@page` HTML previews for `DirectPrint`.
- `countimo-coretax` implements transaction codes `01`..`09` (including `04` `DppNilaiLain` `11/12` + `12%` VAT under PMK 131/2024 and `07`/`08` facility stamps), 16-digit NPWP / 22-digit `Nitku` / NIK buyer validation, and round-trip `<TaxInvoiceBulk>` XML verification.
