import type {
  AiAccountPolicy,
  AuthPrincipal,
  BlueprintSnapshotItem,
  BootPayload,
  CompanyBlueprint,
  CompanyBlueprintPreset,
  DevicePublicKeyInfo,
  KillSwitchState,
  PreparedChallenge,
  SaveCompanyBlueprintPayload,
  UserTier,
} from "./contracts";
import type { UiDoctypeSchema } from "./types";

export interface DocListResponse {
  items: Record<string, unknown>[];
  total: number;
}

export interface ReportCatalogItem {
  id: string;
  label: string;
  available: boolean;
}

export interface ReportCatalogResponse {
  items: ReportCatalogItem[];
  total: number;
}

export interface RunReportFilters {
  company: string;
  from_date?: string | null;
  to_date?: string | null;
}

export interface PrintFormatItem {
  name: string;
  doc_type: string | null;
  paper_size: string | null;
  standard: string | null;
  disabled: boolean;
  custom_format?: boolean;
  has_layout_json?: boolean;
}

export interface PrintFormatsResponse {
  items: PrintFormatItem[];
  total: number;
}

export type PrintOrientation = "Portrait" | "Landscape";
export type PrintAlign = "Left" | "Center" | "Right";
export type PrintPaperSize =
  | "A4"
  | "A5"
  | "F4"
  | "Letter"
  | "Thermal58"
  | "Thermal80"
  | { Custom: { width_mm: number; height_mm: number } };

export interface PrintMarginsMm {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

export interface PrintLetterHeadSpec {
  logo: number[] | null;
  logo_width_mm: number;
  logo_position: PrintAlign;
  header_lines: string[];
  footer_lines: string[];
}

export interface PrintTableColumn {
  label: string;
  label_id: string;
  width_pct: number;
  align: PrintAlign;
  visible: boolean;
}

export interface PrintSignatureBlock {
  title: string;
  name: string;
}

export type PrintElementLayer = "behind_text" | "in_front";
export type PrintCanvasElementKind =
  | "text"
  | "image"
  | "rect"
  | "textbox"
  | "checkbox"
  | "signature_box";

export interface PrintCanvasElement {
  id: string;
  kind: PrintCanvasElementKind;
  layer: PrintElementLayer;
  x_mm: number;
  y_mm: number;
  width_mm: number;
  height_mm: number;
  opacity: number;
  rotation_deg: number;
  text?: string | null;
  subtext?: string | null;
  checked?: boolean;
  font_size_pt?: number | null;
  bold?: boolean;
  align?: PrintAlign;
  color_hex?: string | null;
  fill_hex?: string | null;
  border_width_mm?: number | null;
  image_base64?: string | null;
  repeat_on_all_pages?: boolean;
}

export interface PrintBlockBoxMm {
  x_mm: number;
  y_mm: number;
  width_mm: number;
  height_mm?: number | null;
}

export interface PrintLayoutSpec {
  paper_size: PrintPaperSize;
  orientation: PrintOrientation;
  margins_mm: PrintMarginsMm;
  letter_head: PrintLetterHeadSpec;
  columns: PrintTableColumn[];
  accent_hex: string;
  font_name: string;
  font_size_pt: number;
  show_page_numbers: boolean;
  signatures: PrintSignatureBlock[];
  custom_title?: string | null;
  show_header_section?: boolean;
  show_meta_section?: boolean;
  show_totals_section?: boolean;
  show_signatures_section?: boolean;
  block_layouts?: Record<string, PrintBlockBoxMm>;
  canvas_elements?: PrintCanvasElement[];
}

export interface PrintFormatDetail {
  name: string;
  doc_type: string | null;
  slug: string;
  paper_size: string | null;
  standard: string | null;
  disabled: boolean;
  custom_format: boolean;
  layout: PrintLayoutSpec;
}

export interface PrintFieldOption {
  key: string;
  label: string;
  category: string;
  example: string;
}

export interface PosSubmitOutcome {
  voucher_no: string;
  grand_total: string | number;
  paid_amount: string | number;
  change_amount: string | number;
  gl_entries: number;
  stock_ledger_entries: number;
  repost_queued: number;
}

export interface SubmitOutcome {
  voucher_type: string;
  voucher_no: string;
  stock_ledger_entries: number;
  gl_entries: number;
  repost_queued: number;
}

export interface CancelOutcome {
  voucher_type: string;
  voucher_no: string;
  cancelled_sle: number;
  reversed_gl: number;
}

export interface AmendOutcome {
  source: string;
  amended_from: string;
  new_name: string;
  docstatus: number;
}

export interface TreeNodeItem {
  name: string;
  title: string;
  parent: string | null;
  is_group: boolean;
  lft: number;
  rgt: number;
}

export interface TreeResponse {
  doctype: string;
  name: string;
  label_id: string;
  parent_field: string;
  nodes: TreeNodeItem[];
}

export type MetaSchemaFetchResult =
  | { status: 200; schema: UiDoctypeSchema; etag?: string }
  | { status: 304 };

export interface TokenPair {
  access_token: string;
  refresh_token: string;
  expires_in_seconds: number;
}

export interface RegistrationCodeItem {
  code_id: string;
  code: string;
  label: string;
  default_tier: UserTier;
  roles: string[];
  allowed_companies: string[];
  max_uses: number;
  used_count: number;
  is_active: boolean;
  expires_at: string | null;
  created_by: string | null;
  created_at: string;
}

export interface LoginResponse {
  principal: AuthPrincipal;
  tokens: TokenPair;
}

export interface BootstrapResponse extends LoginResponse {
  recovery_codes: string[];
  device_id: string;
}

export interface BootstrapStatus {
  locked: boolean;
  tier0_exists: boolean;
  setup_token_issued: boolean;
  is_loopback: boolean;
  has_proxy_headers: boolean;
}

export interface TotpEnrollment {
  secret_base32: string;
  otpauth_url: string;
}

export interface SafeAccountView {
  auth_account_id: string;
  user_id: string;
  username: string;
  tier: UserTier;
  totp_enabled: boolean;
  security_pin_enabled?: boolean;
  is_active: boolean;
  roles: string[];
  module_profile: string | null;
  allowed_companies: string[];
  ai_policy: AiAccountPolicy;
  last_login_at: string | null;
  created_at: string;
}

export interface AuditLogEntry {
  audit_id: string;
  event_time: string;
  event_type: string;
  actor_account_id: string | null;
  actor_username: string | null;
  actor_tier: UserTier | null;
  target_doctype: string | null;
  target_name: string | null;
  remote_addr: string | null;
  success: boolean;
  reason: string | null;
  metadata: Record<string, unknown>;
}

export interface BackupArtifact {
  backup_id: string;
  file_path: string;
  sha256_hex: string;
  size_bytes: number;
  backend_kind: string;
  created_at: string;
}

export type NetworkMode = "local_only" | "lan" | "cloudflared_tunnel" | "tailscale";

export interface TunnelDetectionStatus {
  cloudflared_available: boolean;
  cloudflared_version: string | null;
  tailscale_available: boolean;
  tailscale_version: string | null;
}

export interface NetworkProfileConfig {
  profile_id: string;
  mode: NetworkMode;
  bind_host: string;
  bind_port: number;
  tunnel_provider: string | null;
  public_hostname: string | null;
  tls_enabled: boolean;
  desktop_api_base_url: string;
  generated_config_text: string;
  security_note_id: string;
  config_json: Record<string, unknown>;
}

export interface NetworkProbeResult {
  target: string;
  reachable: boolean;
  latency_ms: number;
  detail: string;
}

export class ApiHttpError extends Error {
  status: number;
  code?: string;

  constructor(status: number, message: string, code?: string) {
    super(message);
    this.name = "ApiHttpError";
    this.status = status;
    this.code = code;
  }
}

const DEFAULT_BASE_URL = "http://127.0.0.1:8443";
const SERVER_URL_STORAGE_KEY = "countimo.server_base_url";
let memoryServerBaseUrl: string | null = null;

function readStorageItem(key: string): string | null {
  try {
    const desc = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
    if (desc?.get && typeof window === "undefined") return null;
    const storage = typeof window !== "undefined" ? window.localStorage : undefined;
    if (storage && typeof storage.getItem === "function") {
      return storage.getItem(key);
    }
  } catch {
    // Abaikan bila localStorage dimatikan runtime
  }
  return null;
}

function writeStorageItem(key: string, value: string | null): void {
  try {
    const storage = typeof window !== "undefined" ? window.localStorage : undefined;
    if (!storage) return;
    if (value === null && typeof storage.removeItem === "function") {
      storage.removeItem(key);
    } else if (value !== null && typeof storage.setItem === "function") {
      storage.setItem(key, value);
    }
  } catch {
    // Abaikan bila localStorage dimatikan runtime
  }
}

export function normalizeServerBaseUrl(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return DEFAULT_BASE_URL;
  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    throw new Error(
      "Alamat server tidak valid (contoh: http://192.168.1.10:8443 atau https://erp.tokosaya.id).",
    );
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    throw new Error("Alamat server wajib diawali http:// atau https://.");
  }
  if (parsed.username || parsed.password) {
    throw new Error("Alamat server tidak boleh memuat nama pengguna atau kata sandi.");
  }
  const cleanPath = parsed.pathname.replace(/\/+$/, "");
  return `${parsed.origin}${cleanPath}`;
}

export function getConfiguredServerUrl(): string | null {
  if (memoryServerBaseUrl) return memoryServerBaseUrl;
  const stored = readStorageItem(SERVER_URL_STORAGE_KEY);
  if (!stored || !stored.trim()) return null;
  try {
    const normalized = normalizeServerBaseUrl(stored);
    memoryServerBaseUrl = normalized;
    return normalized;
  } catch {
    return null;
  }
}

export function setConfiguredServerUrl(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) {
    memoryServerBaseUrl = null;
    writeStorageItem(SERVER_URL_STORAGE_KEY, null);
    return DEFAULT_BASE_URL;
  }
  const normalized = normalizeServerBaseUrl(trimmed);
  memoryServerBaseUrl = normalized;
  writeStorageItem(SERVER_URL_STORAGE_KEY, normalized);
  return normalized;
}

interface SessionHandlers {
  accessToken: string | null;
  refreshToken: string | null;
  onTokensRefreshed?: (resp: LoginResponse) => void;
  onUnauthorizedExpired?: () => void;
}

let sessionState: SessionHandlers = {
  accessToken: null,
  refreshToken: null,
};

let inflightRefresh: Promise<LoginResponse | null> | null = null;

export function configureApiSession(next: Partial<SessionHandlers>): void {
  sessionState = { ...sessionState, ...next };
}

export function clearApiSession(): void {
  sessionState = {
    accessToken: null,
    refreshToken: null,
    onTokensRefreshed: sessionState.onTokensRefreshed,
    onUnauthorizedExpired: sessionState.onUnauthorizedExpired,
  };
}

export function getApiAccessToken(): string | null {
  return sessionState.accessToken;
}

export async function resolveBaseUrl(): Promise<string> {
  const configured = getConfiguredServerUrl();
  if (configured) return configured;
  try {
    const win = window as unknown as { __TAURI_INTERNALS__?: unknown };
    if (win.__TAURI_INTERNALS__) {
      const { invoke } = await import("@tauri-apps/api/core");
      const cfg = await invoke<{ api_base_url: string }>("ping_backend_config");
      if (cfg?.api_base_url) return cfg.api_base_url;
    }
  } catch {
    // Fallback to localhost dev endpoint when running in browser/Vitest
  }
  return DEFAULT_BASE_URL;
}

async function tryRefreshSession(baseUrl: string): Promise<LoginResponse | null> {
  if (!sessionState.refreshToken) return null;
  if (inflightRefresh) return inflightRefresh;

  inflightRefresh = (async () => {
    try {
      const resp = await fetch(`${baseUrl}/api/v1/auth/refresh`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ refresh_token: sessionState.refreshToken }),
      });
      if (!resp.ok) {
        return null;
      }
      const data = (await resp.json()) as LoginResponse;
      sessionState.accessToken = data.tokens.access_token;
      sessionState.refreshToken = data.tokens.refresh_token;
      sessionState.onTokensRefreshed?.(data);
      return data;
    } catch {
      return null;
    } finally {
      inflightRefresh = null;
    }
  })();

  return inflightRefresh;
}

async function authorizedFetch(
  path: string,
  init?: RequestInit,
  allowRetry = true,
): Promise<Response> {
  const baseUrl = await resolveBaseUrl();
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
    ...(init?.headers as Record<string, string> | undefined),
  };
  if (sessionState.accessToken && !headers.Authorization && !headers.authorization) {
    headers.Authorization = `Bearer ${sessionState.accessToken}`;
  }

  const resp = await fetch(`${baseUrl}${path}`, {
    ...init,
    headers,
  });

  const isAuthEndpoint =
    path.startsWith("/api/v1/auth/login") ||
    path.startsWith("/api/v1/auth/refresh") ||
    path.startsWith("/api/v1/auth/challenge") ||
    path.startsWith("/api/v1/auth/bootstrap");

  if (resp.status === 401 && allowRetry && !isAuthEndpoint && sessionState.refreshToken) {
    const refreshed = await tryRefreshSession(baseUrl);
    if (refreshed) {
      return authorizedFetch(path, init, false);
    }
    clearApiSession();
    sessionState.onUnauthorizedExpired?.();
  }

  if (resp.status === 401 && !isAuthEndpoint) {
    sessionState.onUnauthorizedExpired?.();
  }

  return resp;
}

async function requestJson<T>(path: string, init?: RequestInit): Promise<T> {
  const resp = await authorizedFetch(path, init, true);
  const text = await resp.text();
  const parsed = text ? (JSON.parse(text) as Record<string, unknown>) : {};
  if (!resp.ok) {
    const msg =
      typeof parsed.error === "string"
        ? parsed.error
        : `Permintaan gagal (${resp.status})`;
    const code = typeof parsed.code === "string" ? parsed.code : undefined;
    throw new ApiHttpError(resp.status, msg, code);
  }
  return parsed as T;
}

export type ProductionTrackingStatus = "disiapkan" | "berjalan" | "selesai" | "terkendala";

export interface ProductionTrackingStep {
  stage_id: string;
  stage_name: string;
  selected_subprocesses: string[];
  active_subprocess: string | null;
  status: ProductionTrackingStatus;
  note: string;
}

export interface ProductionStageMaster {
  id: string;
  name: string;
  sort_order: number;
  sub_processes: string[];
  head_user_id: string | null;
  head_role: string | null;
  created_at?: string;
  updated_at?: string;
}

export interface ProductionTemplateItem {
  id: string;
  name: string;
  steps_json: ProductionTrackingStep[];
  created_by?: string;
  created_at?: string;
}

export interface ProductionTrackerOrder {
  id: string;
  queue_no: number;
  order_no: string | null;
  spk_no: string | null;
  spk_issued: boolean;
  customer_name: string;
  product_name: string;
  qty: string;
  uom: string;
  due_date: string | null;
  steps_json: ProductionTrackingStep[];
  current_stage_id: string | null;
  current_stage_name: string | null;
  current_subprocess: string | null;
  status: ProductionTrackingStatus;
  status_note: string;
  issue_alert: boolean;
  pending_update_json: Record<string, unknown> | null;
  pending_stage_id: string | null;
  pending_by: string | null;
  pending_at: string | null;
  created_by?: string;
  created_at?: string;
  updated_at?: string;
}

export interface ProductionTrackerSummary {
  total: number;
  disiapkan: number;
  berjalan: number;
  selesai: number;
  terkendala: number;
  pending_confirmation: number;
}

export interface ProductionOrdersResponse {
  items: ProductionTrackerOrder[];
  total: number;
  summary: ProductionTrackerSummary;
}

export interface ProductionOrderLog {
  id: string;
  tracker_id: string;
  action: string;
  stage_name: string | null;
  subprocess: string | null;
  status: string | null;
  note: string;
  actor_user_id: string;
  confirmed_by: string | null;
  created_at: string;
}

export interface ProductionReferences {
  sales_orders: Array<{
    name: string;
    customer_name: string | null;
    delivery_date: string | null;
  }>;
  work_orders: Array<{
    name: string;
    production_item: string | null;
    qty: string;
    sales_order: string | null;
    status: string | null;
  }>;
}

export interface ProductionUpdatePayload {
  stage_id?: string | null;
  stage_name: string;
  subprocess?: string | null;
  status: ProductionTrackingStatus;
  note: string;
  spk_issued?: boolean;
  spk_no?: string | null;
  steps_json?: ProductionTrackingStep[];
}

export const apiClient = {
  checkHealth(): Promise<{ status: string; doctypes: number; physical_tables: number }> {
    return requestJson("/api/v0/health");
  },

  getBoot(): Promise<BootPayload> {
    return requestJson("/api/v1/boot");
  },

  async getMetaDoctype(slug: string, etag?: string): Promise<MetaSchemaFetchResult> {
    const headers: Record<string, string> = {};
    if (etag) {
      headers["If-None-Match"] = etag;
    }
    const resp = await authorizedFetch(
      `/api/v1/meta/doctypes/${encodeURIComponent(slug)}`,
      { headers },
    );
    if (resp.status === 304) {
      return { status: 304 };
    }
    const text = await resp.text();
    const parsed = text ? (JSON.parse(text) as Record<string, unknown>) : {};
    if (!resp.ok) {
      const msg =
        typeof parsed.error === "string"
          ? parsed.error
          : `Gagal memuat skema ${slug} (${resp.status})`;
      const code = typeof parsed.code === "string" ? parsed.code : undefined;
      throw new ApiHttpError(resp.status, msg, code);
    }
    const respEtag = resp.headers.get("etag") ?? undefined;
    return {
      status: 200,
      schema: parsed as unknown as UiDoctypeSchema,
      etag: respEtag,
    };
  },

  resolveFetch(
    doctype: string,
    doc: Record<string, unknown>,
  ): Promise<{ doctype: string; resolved_fields: string[]; doc: Record<string, unknown> }> {
    return requestJson("/api/v1/meta/resolve-fetch", {
      method: "POST",
      body: JSON.stringify({ doctype, doc }),
    });
  },

  linkSearch(
    slug: string,
    q = "",
    limit = 20,
  ): Promise<{ results: { value: string; label: string; description?: string }[] }> {
    const params = new URLSearchParams();
    if (q.trim()) params.set("q", q.trim());
    params.set("limit", String(limit));
    return requestJson(
      `/api/v1/docs/${encodeURIComponent(slug)}/link-search?${params.toString()}`,
    );
  },

  listDocs(slug: string, q = "", limit?: number, offset?: number): Promise<DocListResponse> {
    const params = new URLSearchParams();
    if (q.trim()) params.set("q", q.trim());
    if (limit !== undefined) params.set("limit", String(limit));
    if (offset !== undefined) params.set("offset", String(offset));
    const qs = params.toString() ? `?${params.toString()}` : "";
    return requestJson(`/api/v1/docs/${encodeURIComponent(slug)}${qs}`);
  },

  getDoc(slug: string, name: string): Promise<Record<string, unknown>> {
    return requestJson(
      `/api/v1/docs/${encodeURIComponent(slug)}/${encodeURIComponent(name)}`,
    );
  },

  createDoc(
    slug: string,
    payload: Record<string, unknown>,
  ): Promise<Record<string, unknown>> {
    return requestJson(`/api/v1/docs/${encodeURIComponent(slug)}`, {
      method: "POST",
      body: JSON.stringify(payload),
    });
  },

  updateDoc(
    slug: string,
    name: string,
    payload: Record<string, unknown>,
  ): Promise<Record<string, unknown>> {
    return requestJson(
      `/api/v1/docs/${encodeURIComponent(slug)}/${encodeURIComponent(name)}`,
      {
        method: "PUT",
        body: JSON.stringify(payload),
      },
    );
  },

  listReports(): Promise<ReportCatalogResponse> {
    return requestJson("/api/v1/reports");
  },

  runReport(id: string, filters: RunReportFilters): Promise<Record<string, unknown>> {
    return requestJson(`/api/v1/reports/${encodeURIComponent(id)}/run`, {
      method: "POST",
      body: JSON.stringify(filters),
    });
  },

  listPrintFormats(): Promise<PrintFormatsResponse> {
    return requestJson("/api/v1/print/formats");
  },

  getPrintFormat(name: string): Promise<PrintFormatDetail> {
    return requestJson(`/api/v1/print/formats/${encodeURIComponent(name)}`);
  },

  createPrintFormat(body: {
    name: string;
    doc_type: string;
    disabled?: boolean;
    layout: PrintLayoutSpec;
  }): Promise<PrintFormatDetail> {
    return requestJson("/api/v1/print/formats", {
      method: "POST",
      body: JSON.stringify(body),
    });
  },

  updatePrintFormat(
    name: string,
    body: {
      name: string;
      doc_type: string;
      disabled?: boolean;
      layout: PrintLayoutSpec;
    },
  ): Promise<PrintFormatDetail> {
    return requestJson(`/api/v1/print/formats/${encodeURIComponent(name)}`, {
      method: "PUT",
      body: JSON.stringify(body),
    });
  },

  deletePrintFormat(name: string): Promise<{ deleted: string }> {
    return requestJson(`/api/v1/print/formats/${encodeURIComponent(name)}`, {
      method: "DELETE",
    });
  },

  duplicatePrintFormat(name: string, newName: string): Promise<PrintFormatDetail> {
    return requestJson(`/api/v1/print/formats/${encodeURIComponent(name)}/duplicate`, {
      method: "POST",
      body: JSON.stringify({ new_name: newName }),
    });
  },

  listPrintFields(slug: string): Promise<{ slug: string; fields: PrintFieldOption[] }> {
    return requestJson(`/api/v1/print/fields/${encodeURIComponent(slug)}`);
  },

  previewPrintLayout(body: {
    slug: string;
    layout: PrintLayoutSpec;
    doc_name?: string;
    output?: "html";
  }): Promise<{ html: string }> {
    return requestJson("/api/v1/print/preview-layout", {
      method: "POST",
      body: JSON.stringify({ ...body, output: "html" }),
    });
  },

  async previewPrintLayoutPdf(body: {
    slug: string;
    layout: PrintLayoutSpec;
    doc_name?: string;
  }): Promise<Blob> {
    const resp = await authorizedFetch("/api/v1/print/preview-layout", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ ...body, output: "pdf" }),
    });
    if (!resp.ok) {
      const text = await resp.text();
      let message = `Gagal membuat PDF pratinjau (${resp.status})`;
      try {
        const parsed = text ? (JSON.parse(text) as Record<string, unknown>) : {};
        if (typeof parsed.error === "string") message = parsed.error;
      } catch {
        // Keep generic message.
      }
      throw new ApiHttpError(resp.status, message);
    }
    return resp.blob();
  },

  async printDocPdf(
    slug: string,
    name: string,
    options: { paper?: string; format?: string; action?: "pdf" | "preview" | "escpos" } = {},
  ): Promise<Blob> {
    const action = options.action ?? "pdf";
    const params = new URLSearchParams();
    if (options.paper) params.set("paper", options.paper);
    if (options.format) params.set("format", options.format);
    const qs = params.toString() ? `?${params.toString()}` : "";
    const resp = await authorizedFetch(
      `/api/v1/print/${encodeURIComponent(slug)}/${encodeURIComponent(name)}/${action}${qs}`,
    );
    if (!resp.ok) {
      const text = await resp.text();
      let message = `Gagal mencetak dokumen (${resp.status})`;
      try {
        const parsed = text ? (JSON.parse(text) as Record<string, unknown>) : {};
        if (typeof parsed.error === "string") message = parsed.error;
      } catch {
        // Non-JSON error body: keep the generic message.
      }
      throw new ApiHttpError(resp.status, message);
    }
    return resp.blob();
  },

  submitPosInvoice(name: string): Promise<PosSubmitOutcome> {
    return requestJson(
      `/api/v1/pos/invoices/${encodeURIComponent(name)}/submit`,
      { method: "POST" },
    );
  },

  submitDoc(slug: string, name: string): Promise<SubmitOutcome> {
    return requestJson(
      `/api/v1/docs/${encodeURIComponent(slug)}/${encodeURIComponent(name)}/submit`,
      { method: "POST" },
    );
  },

  cancelDoc(slug: string, name: string): Promise<CancelOutcome> {
    return requestJson(
      `/api/v1/docs/${encodeURIComponent(slug)}/${encodeURIComponent(name)}/cancel`,
      { method: "POST" },
    );
  },

  amendDoc(slug: string, name: string): Promise<AmendOutcome> {
    return requestJson(
      `/api/v1/docs/${encodeURIComponent(slug)}/${encodeURIComponent(name)}/amend`,
      { method: "POST" },
    );
  },

  reconcileBankTransaction(
    name: string,
    status: "Reconciled" | "Unreconciled",
  ): Promise<Record<string, unknown>> {
    return requestJson(
      `/api/v1/bank-transactions/${encodeURIComponent(name)}/reconcile`,
      {
        method: "POST",
        body: JSON.stringify({ status }),
      },
    );
  },

  getTree(slug: string, parent?: string): Promise<TreeResponse> {
    const qs = parent ? `?parent=${encodeURIComponent(parent)}` : "";
    return requestJson(`/api/v1/trees/${encodeURIComponent(slug)}${qs}`);
  },

  insertTreeNode(
    slug: string,
    payload: Record<string, unknown>,
  ): Promise<{ name: string; lft: number; rgt: number; parent_field: string }> {
    return requestJson(`/api/v1/trees/${encodeURIComponent(slug)}/nodes`, {
      method: "POST",
      body: JSON.stringify(payload),
    });
  },

  moveTreeNode(
    slug: string,
    name: string,
    newParent: string | null,
  ): Promise<{ moved: string; new_parent: string | null; rebuilt_nodes: number }> {
    return requestJson(`/api/v1/trees/${encodeURIComponent(slug)}/move`, {
      method: "POST",
      body: JSON.stringify({ name, new_parent: newParent }),
    });
  },

  rebuildTree(slug: string): Promise<{ doctype: string; rebuilt_nodes: number }> {
    return requestJson(`/api/v1/trees/${encodeURIComponent(slug)}/rebuild`, {
      method: "POST",
    });
  },

  ai: {
    listSessions(): Promise<{ sessions: Array<Record<string, unknown>> }> {
      return requestJson("/api/v1/ai/sessions");
    },

    createSession(payload?: {
      title?: string;
      agent?: string;
      model?: string;
    }): Promise<{ name: string; title: string; agent: string; model: string; owner: string }> {
      return requestJson("/api/v1/ai/sessions", {
        method: "POST",
        body: JSON.stringify(payload ?? {}),
      });
    },

    prepareTool(payload: {
      session_id: string;
      tool_name: string;
      arguments: Record<string, unknown>;
      tainted_by_untrusted_data?: boolean;
      taint_sources?: string[];
    }): Promise<PreparedChallenge> {
      return requestJson("/api/v1/ai/tools/prepare", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },
  },

  auth: {
    bootstrapStatus(): Promise<BootstrapStatus> {
      return requestJson("/api/v1/auth/bootstrap/status");
    },

    bootstrapTotpEnroll(username: string): Promise<TotpEnrollment> {
      return requestJson("/api/v1/auth/bootstrap/totp-enroll", {
        method: "POST",
        body: JSON.stringify({ username }),
      });
    },

    bootstrap(payload: {
      setup_token: string;
      username: string;
      password: string;
      security_pin?: string;
      totp_code?: string;
      totp_secret_b32?: string;
      device_name: string;
      device_public_key_ed25519_b64: string;
      device_id?: string;
    }): Promise<BootstrapResponse> {
      return requestJson("/api/v1/auth/bootstrap", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    authChallenge(purpose: "login" | "register" = "login"): Promise<{
      challenge: string;
      purpose: string;
      expires_in_seconds: number;
    }> {
      return requestJson("/api/v1/auth/challenge", {
        method: "POST",
        body: JSON.stringify({ purpose }),
      });
    },

    registerWithCode(payload: {
      registration_code: string;
      username: string;
      password: string;
      device_name: string;
      device_id: string;
      device_public_key_ed25519_b64: string;
      device_signature_b64?: string | null;
      challenge?: string | null;
    }): Promise<LoginResponse> {
      return requestJson("/api/v1/auth/register", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    login(payload: {
      username: string;
      password: string;
      totp_code?: string | null;
      recovery_code?: string | null;
      device_id: string;
      device_signature_b64?: string | null;
      challenge?: string | null;
      device_name?: string | null;
      device_public_key_ed25519_b64?: string | null;
    }): Promise<LoginResponse> {
      return requestJson("/api/v1/auth/login", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    totpEnroll(): Promise<TotpEnrollment> {
      return requestJson("/api/v1/auth/totp/enroll", { method: "POST" });
    },

    totpVerify(
      secret_base32: string,
      code: string,
      current_totp_code?: string,
    ): Promise<{ totp_enabled: boolean; recovery_codes: string[] }> {
      return requestJson("/api/v1/auth/totp/verify", {
        method: "POST",
        body: JSON.stringify({
          secret_base32,
          code,
          current_totp_code: current_totp_code?.trim() || undefined,
        }),
      });
    },

    totpDisable(payload: {
      totp_code?: string;
      recovery_code?: string;
    }): Promise<{ totp_enabled: boolean }> {
      return requestJson("/api/v1/auth/totp/disable", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    setSecurityPin(payload: {
      new_pin: string;
      current_pin?: string;
    }): Promise<{ security_pin_enabled: boolean }> {
      return requestJson("/api/v1/auth/security-pin", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    refresh(refresh_token: string): Promise<LoginResponse> {
      return requestJson("/api/v1/auth/refresh", {
        method: "POST",
        body: JSON.stringify({ refresh_token }),
      });
    },

    logout(): Promise<{ logged_out: boolean }> {
      return requestJson("/api/v1/auth/logout", { method: "POST" });
    },

    me(): Promise<AuthPrincipal> {
      return requestJson("/api/v1/auth/me");
    },

    registerDevice(payload: {
      device_id: string;
      device_name: string;
      public_key_ed25519_b64: string;
      is_server_device?: boolean;
      password: string;
      totp_code?: string;
      security_pin?: string;
    }): Promise<DevicePublicKeyInfo> {
      return requestJson("/api/v1/auth/devices/register", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },
  },

  phase3: {
    mapDocument(
      action: string,
      payload: { company: string; source_name: string },
    ): Promise<Record<string, unknown>> {
      return requestJson(`/api/v1/mappers/${encodeURIComponent(action)}`, {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    qualityProcedures(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/quality/procedures");
    },

    qualitySummary(): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/quality/summary");
    },

    evaluateQualityInspection(name: string): Promise<Record<string, unknown>> {
      return requestJson(`/api/v1/quality/inspections/${encodeURIComponent(name)}/evaluate`, {
        method: "POST",
      });
    },

    reviewQualityGoal(
      name: string,
      payload: { status?: string; additional_information?: string },
    ): Promise<Record<string, unknown>> {
      return requestJson(`/api/v1/quality/goals/${encodeURIComponent(name)}/review`, {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    listAutomationJobs(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/automation/jobs");
    },

    listPendingAutomationJobs(): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/automation/jobs/pending");
    },

    drainAutomationJobs(): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/automation/jobs/drain", { method: "POST" });
    },

    workflowTransitions(
      slug: string,
      name: string,
    ): Promise<{
      workflow: string | null;
      current_state: string | null;
      transitions: Record<string, unknown>[];
    }> {
      return requestJson(
        `/api/v1/workflows/${encodeURIComponent(slug)}/${encodeURIComponent(name)}/transitions`,
      );
    },

    applyWorkflowTransition(
      slug: string,
      name: string,
      action: string,
    ): Promise<Record<string, unknown>> {
      return requestJson(
        `/api/v1/workflows/${encodeURIComponent(slug)}/${encodeURIComponent(name)}/apply`,
        { method: "POST", body: JSON.stringify({ action }) },
      );
    },

    listEmailQueue(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/email/queue");
    },

    flushEmailQueue(): Promise<{ sent: number; failed: number }> {
      return requestJson("/api/v1/email/queue/flush", { method: "POST" });
    },

    sendEmailQueueItem(name: string): Promise<Record<string, unknown>> {
      return requestJson(`/api/v1/email/queue/${encodeURIComponent(name)}/send`, {
        method: "POST",
      });
    },

    processNotifications(): Promise<{ logs_created: number; emails_queued: number }> {
      return requestJson("/api/v1/notifications/process", { method: "POST" });
    },

    listNotificationLogs(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/notifications/logs");
    },

    listWebhookLogs(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/webhooks/logs");
    },

    testWebhook(name: string): Promise<Record<string, unknown>> {
      return requestJson(`/api/v1/webhooks/${encodeURIComponent(name)}/test`, {
        method: "POST",
      });
    },

    triggerWebhook(payload: {
      doctype: string;
      event: string;
      name?: string;
      data?: Record<string, unknown>;
    }): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/webhooks/trigger", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    searchContacts(q: string, limit = 20): Promise<{ items: Record<string, unknown>[]; total: number }> {
      const params = new URLSearchParams();
      if (q.trim()) params.set("q", q.trim());
      params.set("limit", String(limit));
      return requestJson(`/api/v1/contacts/search?${params.toString()}`);
    },

    upsertContact(payload: Record<string, unknown>): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/contacts/upsert", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    bulkUpdate(payload: Record<string, unknown>): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/bulk-transaction/update", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    listBulkLogs(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/bulk-transaction/logs");
    },

    importEdiCodeList(payload: Record<string, unknown>): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/edi/code-lists/import", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    listEdiCodes(
      codeList: string,
      q = "",
    ): Promise<{ code_list: string; items: Record<string, unknown>[]; total: number }> {
      const params = new URLSearchParams();
      if (q.trim()) params.set("q", q.trim());
      const qs = params.toString() ? `?${params.toString()}` : "";
      return requestJson(`/api/v1/edi/code-lists/${encodeURIComponent(codeList)}/codes${qs}`);
    },

    lookupEdiCode(list: string, code: string): Promise<Record<string, unknown>> {
      const params = new URLSearchParams();
      if (list.trim()) params.set("list", list.trim());
      params.set("code", code.trim());
      return requestJson(`/api/v1/edi/common-codes/lookup?${params.toString()}`);
    },

    listDashboards(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/dashboards");
    },

    getDashboard(name: string, company = ""): Promise<Record<string, unknown>> {
      const qs = company.trim() ? `?company=${encodeURIComponent(company.trim())}` : "";
      return requestJson(`/api/v1/dashboards/${encodeURIComponent(name)}${qs}`);
    },

    listDashboardCharts(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/dashboard-charts");
    },

    syncDashboardChart(name: string, company = ""): Promise<Record<string, unknown>> {
      const qs = company.trim() ? `?company=${encodeURIComponent(company.trim())}` : "";
      return requestJson(`/api/v1/dashboard-charts/${encodeURIComponent(name)}/sync${qs}`, {
        method: "POST",
      });
    },

    listNumberCards(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/number-cards");
    },

    numberCardValue(name: string, company = ""): Promise<Record<string, unknown>> {
      const qs = company.trim() ? `?company=${encodeURIComponent(company.trim())}` : "";
      return requestJson(`/api/v1/number-cards/${encodeURIComponent(name)}/value${qs}`);
    },

    listOnboarding(): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/onboarding");
    },

    completeOnboardingStep(name: string, step: string): Promise<Record<string, unknown>> {
      return requestJson(
        `/api/v1/onboarding/${encodeURIComponent(name)}/steps/${encodeURIComponent(step)}/complete`,
        { method: "POST" },
      );
    },

    listKnowledgeBases(): Promise<{ items: Record<string, unknown>[]; total: number }> {
      return requestJson("/api/v1/knowledge-bases");
    },

    listKnowledgeSources(
      name: string,
    ): Promise<{ knowledge_base: string; items: Record<string, unknown>[]; total: number }> {
      return requestJson(`/api/v1/knowledge-bases/${encodeURIComponent(name)}/sources`);
    },

    ingestKnowledge(payload: Record<string, unknown>): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/knowledge-bases/ingest", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    searchKnowledge(
      query: string,
      knowledgeBase = "",
      limit = 10,
    ): Promise<Record<string, unknown>> {
      const params = new URLSearchParams();
      params.set("q", query);
      if (knowledgeBase.trim()) params.set("knowledge_base", knowledgeBase.trim());
      params.set("limit", String(limit));
      return requestJson(`/api/v1/knowledge/search?${params.toString()}`);
    },
  },

  productionTracking: {
    listStages(): Promise<{ items: ProductionStageMaster[]; total: number }> {
      return requestJson("/api/v1/production-tracking/stages");
    },

    createStage(payload: {
      name: string;
      sort_order?: number;
      sub_processes: string[];
      head_user_id?: string | null;
      head_role?: string | null;
    }): Promise<{ item: ProductionStageMaster }> {
      return requestJson("/api/v1/production-tracking/stages", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    updateStage(
      id: string,
      payload: {
        name: string;
        sort_order?: number;
        sub_processes: string[];
        head_user_id?: string | null;
        head_role?: string | null;
      },
    ): Promise<{ item: ProductionStageMaster }> {
      return requestJson(`/api/v1/production-tracking/stages/${encodeURIComponent(id)}`, {
        method: "PUT",
        body: JSON.stringify(payload),
      });
    },

    deleteStage(id: string): Promise<{ deleted: string }> {
      return requestJson(`/api/v1/production-tracking/stages/${encodeURIComponent(id)}`, {
        method: "DELETE",
      });
    },

    listTemplates(): Promise<{ items: ProductionTemplateItem[]; total: number }> {
      return requestJson("/api/v1/production-tracking/templates");
    },

    createTemplate(payload: {
      name: string;
      steps_json: ProductionTrackingStep[];
    }): Promise<{ item: ProductionTemplateItem }> {
      return requestJson("/api/v1/production-tracking/templates", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    deleteTemplate(id: string): Promise<{ deleted: string }> {
      return requestJson(`/api/v1/production-tracking/templates/${encodeURIComponent(id)}`, {
        method: "DELETE",
      });
    },

    getReferences(): Promise<ProductionReferences> {
      return requestJson("/api/v1/production-tracking/references");
    },

    listOrders(): Promise<ProductionOrdersResponse> {
      return requestJson("/api/v1/production-tracking/orders");
    },

    createOrder(payload: {
      queue_no?: number;
      order_no?: string | null;
      spk_no?: string | null;
      spk_issued?: boolean;
      customer_name: string;
      product_name: string;
      qty?: string | number;
      uom?: string;
      due_date?: string | null;
      steps_json: ProductionTrackingStep[];
    }): Promise<{ item: ProductionTrackerOrder; id: string }> {
      return requestJson("/api/v1/production-tracking/orders", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    listOrderLogs(id: string): Promise<{ items: ProductionOrderLog[]; total: number }> {
      return requestJson(
        `/api/v1/production-tracking/orders/${encodeURIComponent(id)}/logs`,
      );
    },

    submitOrderUpdate(
      id: string,
      payload: ProductionUpdatePayload,
    ): Promise<{
      item: ProductionTrackerOrder;
      auto_confirmed: boolean;
      requires_confirmation: boolean;
    }> {
      return requestJson(
        `/api/v1/production-tracking/orders/${encodeURIComponent(id)}/updates`,
        {
          method: "POST",
          body: JSON.stringify(payload),
        },
      );
    },

    confirmOrderUpdate(
      id: string,
      payload: { decision: "approve" | "reject"; note?: string },
    ): Promise<{ item: ProductionTrackerOrder; decision: "approve" | "reject" }> {
      return requestJson(
        `/api/v1/production-tracking/orders/${encodeURIComponent(id)}/confirm`,
        {
          method: "POST",
          body: JSON.stringify(payload),
        },
      );
    },
  },

  admin: {
    seedIndonesiaCompany(company: string): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/setup/seed-indonesia-company", {
        method: "POST",
        body: JSON.stringify({ company }),
      });
    },

    listRegistrationCodes(): Promise<RegistrationCodeItem[]> {
      return requestJson("/api/v1/admin/registration-codes");
    },

    createRegistrationCode(payload: {
      label: string;
      default_tier: UserTier;
      allowed_companies?: string[];
      max_uses: number;
      expires_in_hours?: number | null;
    }): Promise<RegistrationCodeItem> {
      return requestJson("/api/v1/admin/registration-codes", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    revokeRegistrationCode(
      codeId: string,
    ): Promise<{ ok: boolean; code_id: string }> {
      return requestJson(
        `/api/v1/admin/registration-codes/${encodeURIComponent(codeId)}/revoke`,
        { method: "POST" },
      );
    },

    listAccounts(): Promise<SafeAccountView[]> {
      return requestJson("/api/v1/admin/accounts");
    },

    createAccount(payload: {
      username: string;
      user_id?: string;
      password: string;
      tier: UserTier;
      roles?: string[];
      module_profile?: string | null;
      allowed_companies?: string[];
      ai_policy?: AiAccountPolicy;
    }): Promise<SafeAccountView> {
      return requestJson("/api/v1/admin/accounts", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    updateAccount(
      id: string,
      payload: {
        tier?: UserTier;
        is_active?: boolean;
        roles?: string[];
        module_profile?: string | null;
        allowed_companies?: string[];
      },
    ): Promise<SafeAccountView> {
      return requestJson(`/api/v1/admin/accounts/${encodeURIComponent(id)}`, {
        method: "PUT",
        body: JSON.stringify(payload),
      });
    },

    revokeAccount(
      id: string,
      securityPin?: string,
    ): Promise<{ revoked: boolean; auth_account_id: string }> {
      return requestJson(`/api/v1/admin/accounts/${encodeURIComponent(id)}/revoke`, {
        method: "POST",
        headers: securityPin ? { "X-Countimo-Security-Pin": securityPin } : undefined,
      });
    },

    updateAiPolicy(id: string, policy: AiAccountPolicy): Promise<AiAccountPolicy> {
      return requestJson(`/api/v1/admin/accounts/${encodeURIComponent(id)}/ai-policy`, {
        method: "PUT",
        body: JSON.stringify(policy),
      });
    },

    listRoles(): Promise<Array<Record<string, unknown>>> {
      return requestJson("/api/v1/admin/rbac/roles");
    },

    listRoleProfiles(): Promise<Array<Record<string, unknown>>> {
      return requestJson("/api/v1/admin/rbac/role-profiles");
    },

    listTierPresets(): Promise<Array<Record<string, unknown>>> {
      return requestJson("/api/v1/admin/rbac/tier-presets");
    },

    listCustomDocperms(doctype?: string): Promise<Array<Record<string, unknown>>> {
      const qs = doctype ? `?doctype=${encodeURIComponent(doctype)}` : "";
      return requestJson(`/api/v1/admin/rbac/custom-docperms${qs}`);
    },

    listUserPermissions(userId: string): Promise<Array<Record<string, unknown>>> {
      return requestJson(
        `/api/v1/admin/rbac/user-permissions?user_id=${encodeURIComponent(userId)}`,
      );
    },

    upsertUserPermission(payload: {
      user_id: string;
      allow_doctype: string;
      for_value: string;
      applicable_for?: string | null;
      hide_descendants?: boolean;
      is_default?: boolean;
    }): Promise<Record<string, unknown>> {
      return requestJson("/api/v1/admin/rbac/user-permissions", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    listModuleProfiles(): Promise<Array<{ module_profile_name: string; blocked_modules: string[] }>> {
      return requestJson("/api/v1/admin/rbac/module-profiles");
    },

    upsertModuleProfile(payload: {
      module_profile_name: string;
      blocked_modules: string[];
    }): Promise<{ module_profile_name: string; blocked_modules: string[] }> {
      return requestJson("/api/v1/admin/rbac/module-profiles", {
        method: "PUT",
        body: JSON.stringify(payload),
      });
    },

    getKillSwitch(): Promise<KillSwitchState> {
      return requestJson("/api/v1/admin/kill-switch");
    },

    setKillSwitch(
      payload: {
        global_disabled: boolean;
        disabled_accounts: string[];
        reason?: string | null;
      },
      securityPin?: string,
    ): Promise<KillSwitchState> {
      return requestJson("/api/v1/admin/kill-switch", {
        method: "PUT",
        headers: securityPin ? { "X-Countimo-Security-Pin": securityPin } : undefined,
        body: JSON.stringify(payload),
      });
    },

    listAuditLogs(limit = 100): Promise<AuditLogEntry[]> {
      return requestJson(`/api/v1/admin/audit-logs?limit=${limit}`);
    },

    listFlowRuns(limit = 50): Promise<Array<Record<string, unknown>>> {
      return requestJson(`/api/v1/admin/flow-runs?limit=${limit}`);
    },

    createBackup(outDir?: string): Promise<BackupArtifact> {
      return requestJson("/api/v1/admin/backup", {
        method: "POST",
        body: JSON.stringify({ out_dir: outDir ?? null }),
      });
    },

    restoreBackup(
      filePath: string,
      expectedSha256Hex: string,
      securityPin?: string,
    ): Promise<{ restored: boolean; sha256_verified: boolean }> {
      return requestJson("/api/v1/admin/restore", {
        method: "POST",
        headers: securityPin ? { "X-Countimo-Security-Pin": securityPin } : undefined,
        body: JSON.stringify({
          file_path: filePath,
          expected_sha256_hex: expectedSha256Hex,
        }),
      });
    },

    getNetworkStatus(): Promise<{
      tunnels: TunnelDetectionStatus;
      active_profile: Record<string, unknown> | null;
    }> {
      return requestJson("/api/v1/admin/network/status");
    },

    saveNetworkProfile(payload: {
      mode: NetworkMode;
      bind_port: number;
      public_hostname?: string | null;
      tls_enabled: boolean;
    }): Promise<NetworkProfileConfig> {
      return requestJson("/api/v1/admin/network/profile", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },

    probeNetwork(host: string, port: number): Promise<NetworkProbeResult> {
      return requestJson("/api/v1/admin/network/probe", {
        method: "POST",
        body: JSON.stringify({ host, port }),
      });
    },
  },

  agentHub: {
    listSkills(): Promise<{ items: AgentSkillItem[]; total: number }> {
      return requestJson("/api/v1/agent-hub/skills");
    },
    createSkill(payload: {
      name: string;
      category?: string;
      summary?: string;
      content_md?: string;
      enabled?: boolean;
      tags?: string[];
    }): Promise<{ item: AgentSkillItem }> {
      return requestJson("/api/v1/agent-hub/skills", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },
    updateSkill(
      id: string,
      payload: {
        name: string;
        category?: string;
        summary?: string;
        content_md?: string;
        enabled?: boolean;
        tags?: string[];
      },
    ): Promise<{ item: AgentSkillItem }> {
      return requestJson(`/api/v1/agent-hub/skills/${encodeURIComponent(id)}`, {
        method: "PUT",
        body: JSON.stringify(payload),
      });
    },
    deleteSkill(id: string): Promise<{ deleted: string }> {
      return requestJson(`/api/v1/agent-hub/skills/${encodeURIComponent(id)}`, {
        method: "DELETE",
      });
    },

    listMcp(): Promise<{ items: AgentMcpItem[]; total: number }> {
      return requestJson("/api/v1/agent-hub/mcp");
    },
    createMcp(payload: {
      name: string;
      direction: "client" | "server";
      transport: "stdio" | "http_sse" | "streamable_http";
      endpoint_or_cmd: string;
      description?: string;
      enabled?: boolean;
    }): Promise<{ item: AgentMcpItem }> {
      return requestJson("/api/v1/agent-hub/mcp", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },
    deleteMcp(id: string): Promise<{ deleted: string }> {
      return requestJson(`/api/v1/agent-hub/mcp/${encodeURIComponent(id)}`, {
        method: "DELETE",
      });
    },
    pingMcp(id: string): Promise<{ item: AgentMcpItem }> {
      return requestJson(`/api/v1/agent-hub/mcp/${encodeURIComponent(id)}/ping`, {
        method: "POST",
      });
    },

    listTools(): Promise<{ tools: AgentToolCatalogItem[]; cli_apis: AgentCliApiItem[] }> {
      return requestJson("/api/v1/agent-hub/tools");
    },

    listMemories(): Promise<{
      items: AgentMemoryItem[];
      total: number;
      pending_review: number;
    }> {
      return requestJson("/api/v1/agent-hub/memories");
    },
    createMemory(payload: {
      title: string;
      layer: string;
      content: string;
      status?: "approved" | "pending_review" | "rejected";
      tags?: string[];
    }): Promise<{ item: AgentMemoryItem }> {
      return requestJson("/api/v1/agent-hub/memories", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },
    updateMemory(
      id: string,
      payload: {
        title?: string;
        layer?: string;
        content?: string;
        status?: "approved" | "pending_review" | "rejected";
        tags?: string[];
      },
    ): Promise<{ item: AgentMemoryItem }> {
      return requestJson(`/api/v1/agent-hub/memories/${encodeURIComponent(id)}`, {
        method: "PUT",
        body: JSON.stringify(payload),
      });
    },
    deleteMemory(id: string): Promise<{ deleted: string }> {
      return requestJson(`/api/v1/agent-hub/memories/${encodeURIComponent(id)}`, {
        method: "DELETE",
      });
    },

    getGraph(): Promise<{ nodes: AgentGraphNode[]; edges: AgentGraphEdge[] }> {
      return requestJson("/api/v1/agent-hub/graph");
    },
    listLogs(): Promise<{ items: AgentHubLogItem[]; total: number }> {
      return requestJson("/api/v1/agent-hub/logs");
    },
    runSelfImproveReview(payload: {
      transcript_or_note: string;
      session_id?: string;
      tags?: string[];
    }): Promise<{ item: AgentMemoryItem; message: string }> {
      return requestJson("/api/v1/agent-hub/self-improve/review", {
        method: "POST",
        body: JSON.stringify(payload),
      });
    },
    getPromptContext(): Promise<{ skill_summaries: string[]; approved_memories: string[] }> {
      return requestJson("/api/v1/agent-hub/prompt-context");
    },
  },

  setupBlueprint: {
    getPresets(): Promise<{ items: CompanyBlueprintPreset[]; total: number }> {
      return requestJson("/api/v1/setup/blueprint/presets");
    },
    get(company?: string): Promise<{ item: CompanyBlueprint }> {
      const qs = company?.trim() ? `?company=${encodeURIComponent(company.trim())}` : "";
      return requestJson(`/api/v1/setup/blueprint${qs}`);
    },
    save(payload: SaveCompanyBlueprintPayload): Promise<{ item: CompanyBlueprint }> {
      return requestJson("/api/v1/setup/blueprint", {
        method: "PUT",
        body: JSON.stringify(payload),
      });
    },
    previewNumbering(pattern: string, counter = 1): Promise<{ preview: string }> {
      return requestJson("/api/v1/setup/blueprint/preview-numbering", {
        method: "POST",
        body: JSON.stringify({ pattern, sample_counter: counter }),
      });
    },
    listSnapshots(company?: string): Promise<{ items: BlueprintSnapshotItem[]; total: number }> {
      const qs = company?.trim() ? `?company=${encodeURIComponent(company.trim())}` : "";
      return requestJson(`/api/v1/setup/blueprint/snapshots${qs}`);
    },
    rollback(snapshotId: string): Promise<{ item: CompanyBlueprint }> {
      return requestJson(
        `/api/v1/setup/blueprint/rollback/${encodeURIComponent(snapshotId)}`,
        { method: "POST" },
      );
    },
  },
};

export interface AgentSkillItem {
  id: string;
  slug: string;
  name: string;
  category: string;
  summary: string;
  content_md: string;
  enabled: boolean;
  is_builtin: boolean;
  tags: string[];
  updated_at: string;
}

export interface AgentMcpItem {
  id: string;
  name: string;
  direction: "client" | "server";
  transport: "stdio" | "http_sse" | "streamable_http";
  endpoint_or_cmd: string;
  args: string[];
  description: string;
  enabled: boolean;
  status: string;
  last_checked_at: string | null;
  last_error: string | null;
}

export interface AgentToolCatalogItem {
  id: string;
  legacy_id: string;
  requires_confirmation: boolean;
  risk_class: string;
  phase1_live: boolean;
  tier0_only: boolean;
  description: string;
}

export interface AgentCliApiItem {
  id: string;
  kind: string;
  target: string;
  access: string;
  status: string;
}

export interface AgentMemoryItem {
  id: string;
  title: string;
  layer: string;
  content: string;
  status: "approved" | "pending_review" | "rejected";
  source_session: string | null;
  tags: string[];
  created_by: string;
  reviewed_by: string | null;
  updated_at: string;
}

export interface AgentGraphNode {
  id: string;
  label: string;
  kind: "skill" | "memory" | "mcp";
  group: string;
  status?: string;
  active: boolean;
}

export interface AgentGraphEdge {
  source: string;
  target: string;
  relation: string;
}

export interface AgentHubLogItem {
  id: string;
  event_type: string;
  actor: string;
  summary: string;
  detail: Record<string, unknown>;
  created_at: string;
}
