# Countimo Domain Glossary

Domain vocabulary for Countimo's self-hosted UMKM accounting, inventory, manufacturing, RBAC, and zero-trust AI agent platform.

## Security, Identity & RBAC

**AuthAccount**:
The private security identity that owns login credentials, 2FA TOTP secrets, lockout state, active sessions, **Tier** assignment, and AI policy. Separated 1:1 from **User**.
_Avoid_: LoginUser, CredentialRecord

**User**:
The business profile record (`doc_user`) representing an employee or operator inside business workflows, linked 1:1 to an **AuthAccount**.
_Avoid_: Account, Principal

**Tier 0..4**:
The five-level account classification (`Tier 0 Admin Server`, `Tier 1 Admin Operasional`, `Tier 2 Kepala Divisi`, `Tier 3 Staf Operasional`, `Tier 4 Auditor`) that gates server-admin endpoints and supplies default permission presets when creating an **AuthAccount**.
_Avoid_: RoleLevel, PrivilegeRank

**SessionGate**:
The in-memory revocation gate that validates active access tokens and enforces instant (`< 1 ms`) session, account, and **KillSwitch** blocks.
_Avoid_: TokenCache, AuthFilter

**PolicyGate**:
The four-layer authorization evaluator combining **ModuleProfile**, **DocPerm**/**CustomDocPerm**, **UserPermission**, and **AuthorizationRule** to decide whether a **User** may perform an action.
_Avoid_: PermissionChecker, AccessGuard

**RlsCompiler**:
The query-scoping compiler that translates **UserPermission** rules, **NestedSetTree** descendant expansions, owner-only restrictions, and field-level permission levels into parameterized filters and field redactions.
_Avoid_: QueryFilter, RowGuard

**AuthorizedTx**:
A scoped database transaction bound to an authenticated principal's non-superuser role and company-level row security context.
_Avoid_: PrivilegedTx, DbSession

**DocPerm**:
The default role-to-entity permission matrix defining read, write, create, delete, submit, cancel, amend, report, export, import, print, email, select, and share rights per permission level.
_Avoid_: RolePermission, AccessRule

**CustomDocPerm**:
A per-entity permission override table that completely replaces default **DocPerm** rules for that entity whenever at least one override row exists.
_Avoid_: PermPatch, RoleOverride

**ModuleProfile**:
An account-level module allow/block profile that filters visible navigation workspaces and blocks access to disabled business modules.
_Avoid_: AppMenuFilter, FeatureFlag

**UserPermission**:
A data-scoping rule restricting a **User** to specific master records (such as Company, Branch, Warehouse, Cost Center, Territory, Customer, or Supplier) and optionally their **NestedSetTree** descendants.
_Avoid_: DataScope, RowAcl

**AuthorizationRule**:
A conditional approval rule requiring a designated approver role or **User** when a transaction exceeds monetary or discount thresholds.
_Avoid_: ApprovalLimit, WorkflowThreshold

## Metadata & Data Engine

**DoctypeSpec**:
The Clean-Room declarative specification of a business entity's fields, lifecycle kind, autonaming rule, **DocPerm** defaults, and UI layout.
_Avoid_: TableSchema, ModelDef

**NestedSetTree**:
A hierarchical entity (`lft`/`rgt` intervals with parent pointer and group flag) supporting atomic subtree queries and cycle-free re-parenting.
_Avoid_: HierarchyTable, ParentChildList

**FetchFrom**:
A declarative field-population rule that copies a value from a linked target entity onto the current document, resolved authoritatively on the server.
_Avoid_: AutoLookup, LinkCopy

## Zero-Trust AI Agent

**FlowTool**:
A named capability in the agent's 25-tool catalog, classified as read-only, UI draft-only, or mutating requiring human confirmation.
_Avoid_: AgentPlugin, FunctionCall

**PreparedChallenge**:
A server-issued, short-lived, single-use confirmation payload containing a canonical hash, human-readable diff preview, and server Ed25519 signature for a mutating **FlowTool** call.
_Avoid_: PendingAction, ApprovalPrompt

**SignedConfirmationApproval**:
A human-approved confirmation payload dual-signed by the desktop's hardware/OS-keyring device key (plus optional PIN/TOTP) referencing an exact **PreparedChallenge** hash.
_Avoid_: ConfirmClick, UserConsent

**UiAction**:
One of the eight strictly allowlisted semantic UI primitives that let the desktop agent inspect or fill forms via semantic attributes without arbitrary DOM, filesystem, or shell access.
_Avoid_: BrowserMacro, DomScript

**UntrustedDataFence**:
A per-session random-nonce wrapper around external content (attachments, web pages, third-party notes) that marks downstream actions as tainted for review.
_Avoid_: PromptSanitizer, InputFilter

**KillSwitch**:
A Tier 0 emergency control that immediately blocks AI **FlowTool** preparation and execution globally or for specific **AuthAccount**s via **SessionGate**.
_Avoid_: AiMute, EmergencyStop

**DomainProvider**:
The backend seam connecting **FlowTool** calls that invoke registered domain actions, reports, or knowledge searches to Phase 2/3 accounting, stock, and CoreTax engines.
_Avoid_: ErpAdapter, BusinessHook

**DomainActionRegistry**:
The server-side catalog of Phase 2 domain operations classified by **DraftMapper** or **FinalAction** risk level, exposing parameter schemas and permission metadata to **DomainProvider**.
_Avoid_: ActionCatalog, ToolIndex

**DraftMapper**:
A **DomainActionRisk** classification for operations that transform a submitted source record into an unsubmitted draft document (`docstatus = 0`), permitted under both `draft_only` and `full_with_confirmation` AI modes.
_Avoid_: AutoDraft, SafeMutation

**FinalAction**:
A **DomainActionRisk** classification for irreversible or externally binding domain operations (such as document submission or **CoreTaxXmlBatch** export), permitted only under `full_with_confirmation` mode with explicit submit/export permissions.
_Avoid_: HardCommit, AdminAction

## Accounting

**PostingPlan**:
The deterministic, side-effect-free output produced by pure domain engines (`countimo-ledger`, `countimo-stock`) containing balanced **GlEntry**, **PaymentLedgerEntry**, and **StockLedgerEntry** mutations for atomic persistence by `DocumentLifecycleEngine`.
_Avoid_: LedgerDiff, TransactionBatch

**GlEntry**:
An immutable general-ledger posting row (`doc_gl_entry`) recording `NUMERIC(21,9)` debit and credit amounts in base, account, and transaction currencies where voucher totals always satisfy `SUM(debit) == SUM(credit)`.
_Avoid_: JournalLine, LedgerRow

**PaymentLedgerEntry**:
An auxiliary receivable/payable sub-ledger row (`doc_payment_ledger_entry`) tracking invoice-to-payment allocations, due dates, and outstanding balances per party and `against_voucher`.
_Avoid_: ArApEntry, AllocationRow

**DualMarkCancel**:
Countimo's immutable cancellation protocol that marks original **GlEntry** rows `is_cancelled = true` (and **PaymentLedgerEntry** rows `delinked = true`) while appending symmetric reverse rows so active queries stay clean and raw voucher totals net to zero.
_Avoid_: HardDelete, SoftVoid

**RoundOffTolerance**:
The bounded residual threshold configured on `Accounts Settings` (defaulting to `Rp 1,00` for IDR or `0.01` for foreign currency) within which multi-currency or tax rounding differences auto-post to `round_off_account` before triggering a transaction rollback.
_Avoid_: PennyDrop, BalanceFudge

**PeriodClosingVoucher**:
A submittable fiscal-closing document (`doc_period_closing_voucher`) that zeros income and expense **GlEntry** balances into the designated closing equity account at period end.
_Avoid_: YearEndSweep, ClosingEntry

**PerpetualInventory**:
The continuous inventory-accounting mode in which every **StockLedgerEntry** stock-value change automatically posts corresponding balanced **GlEntry** debit and credit rows between stock-in-hand and adjustment/COGS accounts.
_Avoid_: PeriodicInventory, RealTimeStockGl

## Inventory

**StockLedgerEntry**:
An immutable chronological inventory movement record (`doc_stock_ledger_entry`) storing quantity deltas, incoming/outgoing rates, running **StockQueue** state, and `stock_value_difference` per `(company, item_code, warehouse)`.
_Avoid_: StockMove, InventoryLog

**Bin**:
The materialized current-balance snapshot (`doc_bin`) per unique `(company, item_code, warehouse)` holding `actual_qty`, reserved quantities, `valuation_rate`, and `stock_value`, locked via `FOR UPDATE` during stock mutations.
_Avoid_: WarehouseStock, StockSummary

**StockQueue**:
The ordered FIFO cost-layer array (`[[qty, rate], ...]`) persisted as JSON on **StockLedgerEntry** to track remaining incoming batch quantities and unit costs across issues and backdated replays.
_Avoid_: CostLayers, FifoStack

**SerialAndBatchBundle**:
The submittable serial-number and batch-lot allocation document (`doc_serial_and_batch_bundle`) linking itemized serial/batch quantities and valuation rates to a parent stock voucher.
_Avoid_: LotAllocation, SerialGroup

**StockReservationEntry**:
A submittable stock-hold record (`doc_stock_reservation_entry`) reserving warehouse quantities for a `Sales Order`, `Work Order`, or `Production Plan` so third-party deliveries cannot oversell reserved stock.
_Avoid_: SoftHold, StockLockRow

**LandedCostVoucher**:
A submittable costing document (`doc_landed_cost_voucher`) that allocates freight, customs, or vendor charges across submitted `Purchase Receipt` items and enqueues a **RepostItemValuation** job.
_Avoid_: FreightAllocation, CostAdder

**RepostItemValuation**:
A queued background job (`doc_repost_item_valuation`) triggered by backdated stock entries or **LandedCostVoucher** submissions that chronologically replays downstream **StockLedgerEntry** valuations and emits **DeltaAdjustmentGl** rows.
_Avoid_: CostRebuild, StockRecalc

**DeltaAdjustmentGl**:
An append-only **GlEntry** posting (`delta = new_value_diff - old_value_diff`) generated during **RepostItemValuation** so historical **PerpetualInventory** balances adjust accurately without mutating prior submitted vouchers.
_Avoid_: RetroGlPatch, GlOverwrite

## Manufacturing

**BillOfMaterials**:
A submittable production recipe (`doc_bom`) defining raw materials, sub-assemblies, operations, **ProcessLoss**, and **ScrapAbsorption** targets used by **ProductionPlan** and **WorkOrder** costing.
_Avoid_: RecipeMaster, FormulaCard

**ProductionPlan**:
A submittable MRP planning document (`doc_production_plan`) that aggregates open `Sales Order` and `Material Request` demand, explodes multi-level **BillOfMaterials** trees, and spawns **WorkOrder** and material-request drafts.
_Avoid_: MrpRun, MasterSchedule

**WorkOrder**:
A submittable shop-floor manufacturing order (`doc_work_order`) tracking raw-material WIP transfers, **JobCard** operation costs, finished-good receipts, and final unit HPP calculation.
_Avoid_: ManufacturingOrder, ShopTicket

**JobCard**:
A submittable workstation operation log (`doc_job_card`) recording actual time logs (`actual_mins`), completed quantities, and **ProcessLoss** for a **WorkOrder**, feeding actual labor/machine cost into manufacturing HPP.
_Avoid_: TimeSheet, OpLog

**ProcessLoss**:
Expected or actual non-recoverable material loss (`process_loss_qty`) during manufacturing whose cost is absorbed across surviving good finished units (`good_qty`) in unit HPP calculation.
_Avoid_: Shrinkage, WasteWriteOff

**ScrapAbsorption**:
The manufacturing costing rule that credits recoverable scrap or secondary output value (`Scrap` warehouse valuation) against total WIP and operation costs before dividing by `good_qty`.
_Avoid_: ByproductCredit, SalvageOffset

## CoreTax

**TaxInvoiceNumber**:
A pre-allocated Indonesian DJP tax serial number (`doc_tax_invoice_number`, NSFP) atomically claimed via `FOR UPDATE SKIP LOCKED` and uniquely bound to one `Sales Invoice`.
_Avoid_: NsfpSlot, TaxSerial

**VatOutputMetadata**:
The CoreTax tax-invoice staging record (`doc_vat_output_metadata`) holding transaction code (`01`..`09`), buyer NPWP/**Nitku**/NIK identifiers, **DppNilaiLain** bases, and export status (`To Be Reviewed`, `Draft`, `Approved`).
_Avoid_: TaxStaging, FakturMeta

**DppNilaiLain**:
Indonesia's alternative VAT tax base (`11/12` of selling price under PMK 131/2024 for transaction code `04`) stored in `other_tax_base_amount` and taxed at the statutory `12%` `VATRate`.
_Avoid_: ReducedBase, CustomTaxBase

**CoreTaxXmlBatch**:
A validated DJP CoreTax export batch (`doc_coretax_xml_exporter`) serialized via `CoreTaxSchemaVersion::V1` into `<TaxInvoiceBulk>` XML with round-trip verification before submission to DJP.
_Avoid_: EfakturCsv, TaxDump

**Nitku**:
Indonesia's 22-digit Sub-Unit Place of Business Identity Number (`Nomor Identitas Tempat Kegiatan Usaha`) validated alongside 16-digit NPWP and 16-digit NIK buyer identifiers in CoreTax exports.
_Avoid_: BranchTaxId, SubNpwp

## Print

**PrintDocument**:
The renderer-agnostic intermediate representation (`countimo-print`) carrying document header metadata, line-item tables, totals, **LetterHead** assets, and signature blocks for PDF, ESC/POS, Excel, CSV, and HTML output.
_Avoid_: RenderPayload, TemplateModel

**PrintLayoutSpec**:
The customizable print configuration persisted on `doc_print_format` defining **PaperSize**, orientation, margins in millimeters, visible columns, accent color, font, footer, page numbers, and signature blocks.
_Avoid_: PageTheme, CssPreset

**LetterHead**:
A reusable company header and footer definition (`doc_letter_head`) referencing a magic-byte-validated PNG/JPEG logo stored in `sys_company_asset` (`asset:<uuid>`) under company RLS isolation.
_Avoid_: HeaderImage, BrandBanner

**PaperSize**:
A standardized or custom millimeter page dimension enum (`A4`, `A5`, `F4`, `Letter`, `Thermal58`, `Thermal80`, `Custom`) shared between `countimo-types`, `doc_print_format`, and all **PrintDocument** renderers.
_Avoid_: PageFormat, SheetKind

**DirectPrint**:
Countimo's zero-Chromium printing flow combining native OS Print Dialog output from `@page` millimeter HTML previews for sheet printers with raw Tauri `print_escpos_raw` (`TCP :9100` / OS spooler) output for thermal receipt printers.
_Avoid_: HeadlessPrint, SilentBrowserPrint
