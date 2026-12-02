import type {
  PreparedChallenge,
  ReviewHighlight,
  SemanticActionBridge,
  UiAction,
  UiSubmitKind,
} from "../engine/contracts";

export const REDACTED_PASSWORD = "[REDACTED]";

const PASSWORD_KEY_PATTERNS = [
  "password",
  "pwd",
  "new_password",
  "old_password",
  "confirm_password",
  "api_key",
  "apikey",
  "secret",
  "secret_key",
  "totp_secret",
  "pin_code",
];

function isPasswordField(fieldname: string, el?: Element | null): boolean {
  const lower = fieldname.toLowerCase();
  if (
    PASSWORD_KEY_PATTERNS.includes(lower) ||
    lower.endsWith("_password") ||
    lower.endsWith("_secret") ||
    lower.endsWith("_api_key")
  ) {
    return true;
  }
  if (!el) return false;
  if (el instanceof HTMLInputElement && el.type.toLowerCase() === "password") {
    return true;
  }
  if (el.getAttribute("data-countimo-fieldtype")?.toLowerCase() === "password") {
    return true;
  }
  return el.querySelector('input[type="password"]') !== null;
}

function isInsideConfirmationDialog(el: Element | null): boolean {
  return el?.closest('[data-countimo-isolated="confirmation-dialog"]') !== null;
}

function assertNotDialogTarget(identifier: string): void {
  const lower = identifier.toLowerCase();
  if (
    lower.includes("confirmation_dialog") ||
    lower.includes("confirmation-dialog") ||
    lower.includes("aiconfirmationdialog") ||
    lower.includes("confirm_dialog")
  ) {
    throw new Error(
      "Akses ditolak: AiConfirmationDialog terisolasi sepenuhnya dari UI Bridge.",
    );
  }
}

function setDomInputValue(el: Element, rawValue: unknown): void {
  const strValue = rawValue == null ? "" : String(rawValue);
  if (el instanceof HTMLInputElement) {
    if (el.type === "checkbox") {
      const checked = Boolean(rawValue) && rawValue !== "0" && rawValue !== "false";
      const setter = Object.getOwnPropertyDescriptor(
        HTMLInputElement.prototype,
        "checked",
      )?.set;
      if (setter) {
        setter.call(el, checked);
      } else {
        el.checked = checked;
      }
      el.dispatchEvent(new Event("change", { bubbles: true }));
      return;
    }
    const setter = Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    )?.set;
    if (setter) {
      setter.call(el, strValue);
    } else {
      el.value = strValue;
    }
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
    return;
  }

  if (el instanceof HTMLTextAreaElement) {
    const setter = Object.getOwnPropertyDescriptor(
      HTMLTextAreaElement.prototype,
      "value",
    )?.set;
    if (setter) {
      setter.call(el, strValue);
    } else {
      el.value = strValue;
    }
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
    return;
  }

  if (el instanceof HTMLSelectElement) {
    const setter = Object.getOwnPropertyDescriptor(
      HTMLSelectElement.prototype,
      "value",
    )?.set;
    if (setter) {
      setter.call(el, strValue);
    } else {
      el.value = strValue;
    }
    el.dispatchEvent(new Event("change", { bubbles: true }));
    return;
  }

  const nestedInput = el.querySelector("input, textarea, select");
  if (nestedInput) {
    setDomInputValue(nestedInput, rawValue);
  }
}

function readDomFieldValue(el: Element): unknown {
  if (el instanceof HTMLInputElement) {
    if (el.type.toLowerCase() === "password") return REDACTED_PASSWORD;
    if (el.type === "checkbox") return el.checked;
    return el.value;
  }
  if (el instanceof HTMLTextAreaElement || el instanceof HTMLSelectElement) {
    return el.value;
  }
  const nested = el.querySelector("input, textarea, select");
  if (nested) {
    return readDomFieldValue(nested);
  }
  return el.textContent?.trim() ?? null;
}

export interface SemanticActionHandlers {
  root?: ParentNode;
  allowedModules?: string[];
  onNavigate?: (rute: string) => void | Promise<void>;
  onOpenNewForm?: (doctype: string) => void | Promise<void>;
  onApplyFilters?: (filters: Record<string, unknown>) => void | Promise<void>;
  onPrepareCommit?: (payload: {
    kind: UiSubmitKind;
    doctype: string;
    doc_name?: string | null;
  }) => Promise<PreparedChallenge | Record<string, unknown>>;
}

/**
 * Sandboxed In-App Computer Use Bridge (`Decision 4B`).
 * Executes strictly the 8 allowlisted `UiAction` primitives over `data-countimo-*` attributes,
 * redacts `Password` fields to `"[REDACTED]"`, isolates `AiConfirmationDialog`, and forces
 * `ui.simpan_draf` / `ui.jalankan_submit` through `/api/v1/ai/tools/prepare`.
 */
export class SemanticActionRegistry implements SemanticActionBridge {
  private readonly handlers: SemanticActionHandlers;

  constructor(handlers: SemanticActionHandlers = {}) {
    this.handlers = handlers;
  }

  private getRoot(): ParentNode {
    if (this.handlers.root) return this.handlers.root;
    if (typeof document !== "undefined") return document;
    throw new Error("DOM root tidak tersedia di luar lingkungan browser.");
  }

  private querySafe(selector: string): Element | null {
    const matches = Array.from(this.getRoot().querySelectorAll(selector));
    return matches.find((el) => !isInsideConfirmationDialog(el)) ?? null;
  }

  private queryAllSafe(selector: string): Element[] {
    return Array.from(this.getRoot().querySelectorAll(selector)).filter(
      (el) => !isInsideConfirmationDialog(el),
    );
  }

  async execute(action: UiAction): Promise<Record<string, unknown>> {
    switch (action.action) {
      case "ui.baca_layar_aktif": {
        const routeEl = this.querySafe("[data-countimo-route]");
        const doctypeEl = this.querySafe("[data-countimo-doctype]");
        const fieldEls = this.queryAllSafe("[data-countimo-field]");
        const values: Record<string, unknown> = {};
        const passwordFields: string[] = [];

        for (const el of fieldEls) {
          const fname = el.getAttribute("data-countimo-field");
          if (!fname) continue;
          if (isPasswordField(fname, el)) {
            values[fname] = REDACTED_PASSWORD;
            passwordFields.push(fname);
          } else {
            values[fname] = readDomFieldValue(el);
          }
        }

        const validationErrors = this.queryAllSafe("[data-countimo-validation-error]")
          .map((el) => el.textContent?.trim() ?? "")
          .filter(Boolean);

        return {
          route: routeEl?.getAttribute("data-countimo-route") ?? null,
          doctype: doctypeEl?.getAttribute("data-countimo-doctype") ?? null,
          view_kind: doctypeEl ? "form_or_list" : "overview",
          values,
          password_fields: passwordFields,
          validation_errors: validationErrors,
        };
      }

      case "ui.navigasi_menu": {
        const rute = action.params.rute.trim();
        assertNotDialogTarget(rute);
        if (
          rute.startsWith("http://") ||
          rute.startsWith("https://") ||
          rute.startsWith("javascript:")
        ) {
          throw new Error("Navigasi eksternal di luar aplikasi Countimo diblokir.");
        }
        if (this.handlers.onNavigate) {
          await this.handlers.onNavigate(rute);
        } else {
          const navBtn = this.querySafe(
            `[data-countimo-route="${CSS.escape(rute)}"]`,
          );
          if (navBtn instanceof HTMLElement) {
            navBtn.click();
          }
        }
        return { ok: true, action: action.action, rute };
      }

      case "ui.buka_formulir_baru": {
        const doctype = action.params.doctype.trim();
        assertNotDialogTarget(doctype);
        if (this.handlers.onOpenNewForm) {
          await this.handlers.onOpenNewForm(doctype);
        } else {
          const createBtn = this.querySafe(
            `[data-countimo-action="create_${CSS.escape(doctype)}"]`,
          );
          if (createBtn instanceof HTMLElement) {
            createBtn.click();
          }
        }
        return { ok: true, action: action.action, doctype };
      }

      case "ui.isi_field_formulir": {
        const updated: string[] = [];
        for (const [fieldname, val] of Object.entries(action.params.peta_field)) {
          assertNotDialogTarget(fieldname);
          const el = this.querySafe(
            `[data-countimo-field="${CSS.escape(fieldname)}"]`,
          );
          if (!el) {
            throw new Error(`Field '${fieldname}' tidak ditemukan di layar aktif.`);
          }
          if (isPasswordField(fieldname, el)) {
            throw new Error(
              "Field Password tidak dapat diisi langsung via UI Bridge; gunakan minta_kredensial_aman.",
            );
          }
          setDomInputValue(el, val);
          updated.push(fieldname);
        }
        return { ok: true, action: action.action, updated_fields: updated };
      }

      case "ui.isi_baris_tabel_anak": {
        const { tabel, baris } = action.params;
        assertNotDialogTarget(tabel);
        const tableEl = this.querySafe(`[data-countimo-table="${CSS.escape(tabel)}"]`);
        if (!tableEl) {
          throw new Error(`Tabel anak '${tabel}' tidak ditemukan di formulir aktif.`);
        }
        const addBtn = tableEl.querySelector(
          `[data-countimo-action="add_row_${CSS.escape(tabel)}"]`,
        );

        let filledRows = 0;
        for (let rowIdx = 0; rowIdx < baris.length; rowIdx++) {
          const rowData = baris[rowIdx];
          const firstKey = Object.keys(rowData)[0];
          if (firstKey) {
            let probe = this.querySafe(
              `[data-countimo-field="${CSS.escape(`${tabel}.${rowIdx}.${firstKey}`)}"]`,
            );
            if (!probe && addBtn instanceof HTMLElement && !isInsideConfirmationDialog(addBtn)) {
              addBtn.click();
              probe = this.querySafe(
                `[data-countimo-field="${CSS.escape(`${tabel}.${rowIdx}.${firstKey}`)}"]`,
              );
            }
          }
          for (const [col, val] of Object.entries(rowData)) {
            assertNotDialogTarget(col);
            const cellEl = this.querySafe(
              `[data-countimo-field="${CSS.escape(`${tabel}.${rowIdx}.${col}`)}"]`,
            );
            if (cellEl) {
              setDomInputValue(cellEl, val);
            }
          }
          filledRows++;
        }
        return { ok: true, action: action.action, tabel, filled_rows: filledRows };
      }

      case "ui.sorot_field_butuh_review": {
        const highlighted: string[] = [];
        for (const item of action.params.fields as ReviewHighlight[]) {
          assertNotDialogTarget(item.fieldname);
          const selector =
            item.table_fieldname != null && item.row_index != null
              ? `[data-countimo-field="${CSS.escape(`${item.table_fieldname}.${item.row_index}.${item.fieldname}`)}"]`
              : `[data-countimo-field="${CSS.escape(item.fieldname)}"]`;
          const el = this.querySafe(selector);
          if (el instanceof HTMLElement) {
            el.setAttribute("data-countimo-review", "true");
            el.setAttribute("data-countimo-review-note", item.note);
            el.style.borderColor = "#5B8DEF";
            el.style.backgroundColor = "#E8EEFB";
            highlighted.push(item.fieldname);
          }
        }
        return { ok: true, action: action.action, highlighted };
      }

      case "ui.terapkan_filter_daftar": {
        for (const key of Object.keys(action.params.filters)) {
          assertNotDialogTarget(key);
        }
        if (this.handlers.onApplyFilters) {
          await this.handlers.onApplyFilters(action.params.filters);
        }
        return {
          ok: true,
          action: action.action,
          filters: action.params.filters,
        };
      }

      case "ui.simpan_atau_submit": {
        if (!this.handlers.onPrepareCommit) {
          throw new Error(
            "ui.simpan_draf / ui.jalankan_submit wajib melalui /api/v1/ai/tools/prepare dan AiConfirmationDialog.",
          );
        }
        const challenge = await this.handlers.onPrepareCommit(action.params);
        return {
          ok: true,
          action: action.params.kind,
          requires_confirmation: true,
          challenge,
        };
      }
    }
  }
}
