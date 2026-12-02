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
