import type { GlossaryTerm, UiManifestEntry } from "./types";

/** Mirrors `countimo_types::auth::UserTier` */
export type UserTier =
  | "tier0_admin_server"
  | "tier1_admin_ops"
  | "tier2_head"
  | "tier3_staff"
  | "tier4_auditor";

/** Mirrors `countimo_types::auth::AiMode` */
export type AiMode =
  | "disabled"
  | "read_only"
  | "draft_only"
  | "full_with_confirmation";

/** Mirrors `countimo_types::auth::AiAccountPolicy` */
export interface AiAccountPolicy {
  ai_enabled: boolean;
  ai_mode: AiMode;
  allowed_llm_providers: string[];
  max_transaction_amount_ai: string;
  blocked_tools: string[];
  require_pin_above_amount?: string | null;
}

/** Mirrors `countimo_types::auth::AuthPrincipal` */
export interface AuthPrincipal {
  auth_account_id: string;
  user_id: string;
  username: string;
  tier: UserTier;
  device_id: string;
  session_id: string;
  roles: string[];
  module_profile: string | null;
  allowed_companies: string[];
  ai_policy: AiAccountPolicy;
}

/** Client-side authenticated session state managed by `src/auth/` (1A) and consumed by App shell (1B/1C). */
export interface AuthSessionState {
  status: "unauthenticated" | "authenticated" | "locked" | "bootstrap_required";
  principal: AuthPrincipal | null;
  access_token: string | null;
  expires_at: string | null;
}

export interface KillSwitchState {
  global_disabled: boolean;
  disabled_accounts: string[];
  reason?: string | null;
  updated_at?: string | null;
  updated_by?: string | null;
}

export interface DevicePublicKeyInfo {
  device_id: string;
  auth_account_id: string;
  device_name: string;
  public_key_ed25519_b64: string;
  fingerprint_sha256: string;
  is_server_device: boolean;
  revoked: boolean;
  created_at: string;
  last_seen_at?: string | null;
}

/** Mirrors `countimo_metadata::spec::SidebarItemSpec` */
export interface SidebarItemSpec {
  label: string;
  label_id: string;
  item_type: string;
  link_to?: string | null;
  link_type?: string | null;
  icon?: string | null;
  idx: number;
  child_items: SidebarItemSpec[];
}

/** Mirrors `countimo_metadata::spec::SidebarSpec` */
export interface SidebarSpec {
  name: string;
  label_id: string;
  module: string;
  app?: string | null;
  items: SidebarItemSpec[];
}

/** Mirrors `countimo_metadata::spec::WorkspaceShortcutSpec` */
export interface WorkspaceShortcutSpec {
  label: string;
  label_id: string;
  link_to: string;
  shortcut_type: string;
  doc_view?: string | null;
  color?: string | null;
  stats_filter?: string | null;
}

/** Mirrors `countimo_metadata::spec::WorkspaceLinkSpec` */
export interface WorkspaceLinkSpec {
  label: string;
  label_id: string;
  link_to?: string | null;
  link_type?: string | null;
  is_query_report: boolean;
  onboard: boolean;
  dependencies?: string | null;
  link_count: number;
  hidden: boolean;
}

/** Mirrors `countimo_metadata::spec::WorkspaceSpec` */
export interface WorkspaceSpec {
  name: string;
  label_id: string;
  module: string;
  title: string;
  icon?: string | null;
  parent_page?: string | null;
  public: boolean;
  shortcuts: WorkspaceShortcutSpec[];
  links: WorkspaceLinkSpec[];
}

/** Custom document numbering rule from `numbering_rules_json[slug]`. */
export interface DocumentNumberingRule {
  pattern: string;
  allow_manual: boolean;
  reset_period?: "yearly" | "monthly" | "never";
  example?: string;
}

/** Per-document form configuration from Company Setup Studio. */
export interface DocFormBlueprintConfig {
  visible_header_fields?: string[];
  optional_fields?: string[];
  required_fields?: string[];
  summary_fields?: string[];
  hide_prices?: boolean;
  require_supplier_delivery_note?: boolean;
  enable_roll_calculator?: boolean;
}

export interface WorkflowProductionStage {
  name: string;
  sub_processes: string[];
}

export interface WorkflowBlueprintRules {
  sales_flow: string[];
  purchase_flow: string[];
  default_payment_terms_days: number;
  approval_threshold_amount: string;
  require_delivery_note_before_invoice: boolean;
  production_stages: WorkflowProductionStage[];
  /** Optional UI state for disabled workflow steps (`sales:<step>` / `purchase:<step>`). */
  disabled_flow_steps?: string[];
  [key: string]: unknown;
}

export interface CompanyProfileBlueprint {
  company_name?: string;
  npwp?: string;
  tax_enabled?: boolean;
  ppn_rate?: number;
  [key: string]: unknown;
}

export interface CompanyBlueprint {
  company: string;
  preset_id: string;
  company_profile_json: CompanyProfileBlueprint;
  enabled_areas_json: string[];
  enabled_dashboard_tabs_json: string[];
  numbering_rules_json: Record<string, DocumentNumberingRule>;
  form_config_json: Record<string, DocFormBlueprintConfig>;
  workflow_rules_json: WorkflowBlueprintRules;
  version?: number;
  setup_completed?: boolean;
  updated_by?: string;
  created_at?: string;
  updated_at?: string;
}

export interface CompanyBlueprintPreset {
  preset_id: string;
  label: string;
  description: string;
  company_profile_json: CompanyProfileBlueprint;
  enabled_areas_json: string[];
  enabled_dashboard_tabs_json: string[];
  numbering_rules_json: Record<string, DocumentNumberingRule>;
  form_config_json: Record<string, DocFormBlueprintConfig>;
  workflow_rules_json: WorkflowBlueprintRules;
}

export interface BlueprintSnapshotItem {
  id: string;
  company: string;
  version: number;
  summary: string;
  created_by: string;
  created_at: string;
}

export interface SaveCompanyBlueprintPayload {
  company: string;
  preset_id: string;
  company_profile_json: CompanyProfileBlueprint;
  enabled_areas_json: string[];
  enabled_dashboard_tabs_json: string[];
  numbering_rules_json: Record<string, DocumentNumberingRule>;
  form_config_json: Record<string, DocFormBlueprintConfig>;
  workflow_rules_json: WorkflowBlueprintRules;
  setup_completed?: boolean;
  apply_production_stages?: boolean;
}

/** Server-driven `GET /api/v1/boot` payload (1B). */
export interface BootPayload {
  principal: AuthPrincipal;
  manifest: UiManifestEntry[];
  glossary: GlossaryTerm[];
  sidebars: SidebarSpec[];
  workspaces: WorkspaceSpec[];
  allowed_modules: string[];
  kill_switch: KillSwitchState;
  company_blueprint?: CompanyBlueprint | null;
}

/** Mirrors `countimo_types::auth::FieldDiffPreview` */
export interface FieldDiffPreview {
  fieldname: string;
  label_id: string;
  before?: unknown;
  after?: unknown;
}

/** Mirrors `countimo_types::auth::ChallengePreview` */
export interface ChallengePreview {
  tool_name: string;
  doctype?: string | null;
  doc_name?: string | null;
  summary_id: string;
  changed_fields: FieldDiffPreview[];
  monetary_total?: string | null;
  gl_or_stock_impact?: string | null;
  untrusted_taint: boolean;
  taint_sources: string[];
  requires_pin_or_totp: boolean;
}

/** Mirrors `countimo_types::auth::PreparedChallenge` (Decision 4A) */
export interface PreparedChallenge {
  challenge_id: string;
  session_id: string;
  auth_account_id: string;
  tool_name: string;
  canonical_payload_hash_hex: string;
  issued_at: string;
  expires_at: string;
  server_key_id: string;
  server_signature_b64: string;
  preview: ChallengePreview;
}

/** Mirrors `countimo_types::auth::SignedConfirmationApproval` (Decision 4A) */
export interface SignedConfirmationApproval {
  challenge_id: string;
  canonical_payload_hash_hex: string;
  device_id: string;
  device_signature_b64: string;
  pin_or_totp_code?: string | null;
  approved_at: string;
}

/** Mirrors `countimo_types::auth::ReviewHighlight` */
export interface ReviewHighlight {
  fieldname: string;
  note: string;
  row_index?: number | null;
  table_fieldname?: string | null;
}

/** Mirrors `countimo_types::auth::UiSubmitKind` */
export type UiSubmitKind = "ui.simpan_draf" | "ui.jalankan_submit";

/** Mirrors `countimo_types::auth::UiAction` (Decision 4B, exact 8 primitives) */
export type UiAction =
  | { action: "ui.baca_layar_aktif" }
  | { action: "ui.navigasi_menu"; params: { rute: string } }
  | { action: "ui.buka_formulir_baru"; params: { doctype: string } }
  | { action: "ui.isi_field_formulir"; params: { peta_field: Record<string, unknown> } }
  | {
      action: "ui.isi_baris_tabel_anak";
      params: { tabel: string; baris: Record<string, unknown>[] };
    }
  | { action: "ui.sorot_field_butuh_review"; params: { fields: ReviewHighlight[] } }
  | { action: "ui.terapkan_filter_daftar"; params: { filters: Record<string, unknown> } }
  | {
      action: "ui.simpan_atau_submit";
      params: { kind: UiSubmitKind; doctype: string; doc_name?: string | null };
    };

/** Semantic UI Bridge implemented by `SemanticActionRegistry.ts` (1C) over `data-countimo-*` attributes (1B). */
export interface SemanticActionBridge {
  execute(action: UiAction): Promise<Record<string, unknown>>;
}
