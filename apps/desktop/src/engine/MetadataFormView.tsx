import { useEffect, useMemo, useRef, useState } from "react";
import { motion } from "framer-motion";
import { ArrowLeft, Ban, Maximize2, RotateCcw, Save, Send, X } from "lucide-react";
import { useOptionalAuth } from "../auth";
import {
  addDecimal,
  multiplyDecimal,
  parseDecimal,
  percentageDecimal,
  subtractDecimal,
} from "../components/domainViewUtils";
import { apiClient } from "./apiClient";
import { evaluateSafeExpr, type EvalContext } from "./safeExpr";
import { EditableChildGrid } from "./EditableChildGrid";
import { TermHint } from "./TermHint";
import type { UiDoctypeSchema, UiFieldSchema } from "./types";

function recomputeDocumentTotals(
  knownFieldNames: Set<string>,
  doc: Record<string, unknown>,
): Record<string, unknown> {
  if (Number(doc.docstatus ?? 0) !== 0) return doc;
  if (!knownFieldNames.has("items") || !Array.isArray(doc.items)) return doc;

  const itemRows = doc.items as Record<string, unknown>[];
  const itemAmounts: string[] = [];
  for (const row of itemRows) {
    const rawAmt = String(row.amount ?? "").trim();
    if (parseDecimal(rawAmt)) {
      itemAmounts.push(rawAmt);
    } else {
      const q = String(row.qty ?? "").trim();
      const r = String(row.rate ?? "").trim();
      if (parseDecimal(q) && parseDecimal(r)) {
        itemAmounts.push(multiplyDecimal(q, r, 2));
      }
    }
  }

  const itemsTotal = addDecimal(itemAmounts, 2);
  const discAmtStr = String(doc.discount_amount ?? "").trim();
  const discPctStr = String(doc.additional_discount_percentage ?? "").trim();
  let discount = "0.00";
  if (parseDecimal(discAmtStr) && discAmtStr !== "0" && discAmtStr !== "0.00") {
    discount = discAmtStr;
  } else if (parseDecimal(discPctStr) && discPctStr !== "0") {
    discount = percentageDecimal(itemsTotal, discPctStr, 2);
  }
  const netTotal = subtractDecimal(itemsTotal, discount, 2);

  let taxTotal = "0.00";
  let nextTaxes: Record<string, unknown>[] | undefined;
  if (knownFieldNames.has("taxes") && Array.isArray(doc.taxes)) {
    let runningTotal = netTotal;
    nextTaxes = (doc.taxes as Record<string, unknown>[]).map((taxRow) => {
      const chargeType = String(taxRow.charge_type ?? "On Net Total").trim() || "On Net Total";
      const rateStr = String(taxRow.rate ?? "").trim();
      const rawTaxAmt = String(taxRow.tax_amount ?? "").trim();
      let rowTax = "0.00";
      if (chargeType === "Actual" && parseDecimal(rawTaxAmt)) {
        rowTax = addDecimal([rawTaxAmt], 2);
      } else if (parseDecimal(rateStr)) {
        const base = chargeType === "On Previous Row Total" ? runningTotal : netTotal;
        rowTax = percentageDecimal(base, rateStr, 2);
      } else if (parseDecimal(rawTaxAmt)) {
        rowTax = addDecimal([rawTaxAmt], 2);
      }
      const deduct = String(taxRow.add_deduct_tax ?? "Add").trim() === "Deduct";
      taxTotal = deduct
        ? subtractDecimal(taxTotal, rowTax, 2)
        : addDecimal([taxTotal, rowTax], 2);
      runningTotal = deduct
        ? subtractDecimal(runningTotal, rowTax, 2)
        : addDecimal([runningTotal, rowTax], 2);
      return {
        ...taxRow,
        net_amount: netTotal,
        tax_amount: rowTax,
        total: runningTotal,
      };
    });
  }

  const grandTotal = addDecimal([netTotal, taxTotal], 2);
  const next: Record<string, unknown> = { ...doc };
  if (nextTaxes) next.taxes = nextTaxes;
  if (knownFieldNames.has("total")) next.total = itemsTotal;
  if (knownFieldNames.has("base_total")) next.base_total = itemsTotal;
  if (knownFieldNames.has("net_total")) next.net_total = netTotal;
  if (knownFieldNames.has("base_net_total")) next.base_net_total = netTotal;
  if (knownFieldNames.has("total_taxes_and_charges")) next.total_taxes_and_charges = taxTotal;
  if (knownFieldNames.has("base_total_taxes_and_charges")) next.base_total_taxes_and_charges = taxTotal;
  if (knownFieldNames.has("grand_total")) next.grand_total = grandTotal;
  if (knownFieldNames.has("base_grand_total")) next.base_grand_total = grandTotal;
  return next;
}

interface MetadataFormViewProps {
  schema: UiDoctypeSchema;
  initialDoc: Record<string, unknown>;
  isNew: boolean;
  mode: "modal" | "fullscreen";
  saving: boolean;
  error: string | null;
  maxWritablePermlevel?: number;
  currentUser?: string;
  onClose: () => void;
  onExpandFullscreen?: () => void;
  onSave: (doc: Record<string, unknown>, submit: boolean) => Promise<void>;
  onCancelDoc?: () => Promise<void>;
  onAmendDoc?: () => Promise<void>;
  onAskAi: (topic: string) => void;
  onResolveFetch?: (
    doctype: string,
    doc: Record<string, unknown>,
  ) => Promise<Record<string, unknown>>;
}

export function MetadataFormView({
  schema,
  initialDoc,
  isNew,
  mode,
  saving,
  error,
  maxWritablePermlevel,
  currentUser,
  onClose,
  onExpandFullscreen,
  onSave,
  onCancelDoc,
  onAmendDoc,
  onAskAi,
  onResolveFetch,
}: MetadataFormViewProps) {
  const auth = useOptionalAuth();
  const [formDoc, setFormDoc] = useState<Record<string, unknown>>(initialDoc);
  const [activeTabId, setActiveTabId] = useState<string>(
    schema.tabs[0]?.id ?? "tab_utama",
  );
  const resolveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const schemaFieldMap = useMemo(() => {
    const map = new Map<string, UiFieldSchema>();
    for (const tab of schema.tabs) {
      for (const sec of tab.sections) {
        for (const col of sec.columns) {
          for (const f of col.fields) {
            map.set(f.fieldname, f);
          }
        }
      }
    }
    return map;
  }, [schema]);

  const knownFieldNames = useMemo(() => {
    const names = new Set<string>(schemaFieldMap.keys());
    for (const col of schema.list_columns) {
      names.add(col.fieldname);
    }
    return names;
  }, [schemaFieldMap, schema.list_columns]);

  const hasAllowOnSubmitField = useMemo(() => {
    for (const f of schemaFieldMap.values()) {
      if (f.allow_on_submit && !f.read_only && !f.hidden && !f.is_virtual) {
        return true;
      }
    }
    return false;
  }, [schemaFieldMap]);

  const fetchSourceFields = useMemo(() => {
    const sources = new Set<string>();
    for (const tab of schema.tabs) {
      for (const sec of tab.sections) {
        for (const col of sec.columns) {
          for (const f of col.fields) {
            if (f.fetch_from) {
              sources.add(
                f.fetch_from.source_field || f.fetch_from.target_field,
              );
            }
          }
        }
      }
    }
    return sources;
  }, [schema]);

  useEffect(() => {
    setFormDoc(initialDoc);
  }, [initialDoc]);

  useEffect(() => {
    setActiveTabId(schema.tabs[0]?.id ?? "tab_utama");
  }, [schema.slug, schema.tabs]);

  useEffect(() => {
    if (mode !== "modal") return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [mode, onClose]);

  const docstatus = Number(formDoc.docstatus ?? 0);
  const resolvedCurrentUser =
    currentUser ??
    auth?.session.principal?.user_id ??
    auth?.session.principal?.username ??
    "";
  const evalCtx: EvalContext = useMemo(
    () => ({
      doc: formDoc,
      isLocal: isNew,
      docstatus,
      currentUser: resolvedCurrentUser,
    }),
    [formDoc, isNew, docstatus, resolvedCurrentUser],
  );

  const visibleTabs = useMemo(
    () =>
      schema.tabs.filter(
        (tab) =>
          !tab.hidden && evaluateSafeExpr(tab.depends_on, "visibility", evalCtx),
      ),
    [schema.tabs, evalCtx],
  );

  const currentTab =
    visibleTabs.find((t) => t.id === activeTabId) ?? visibleTabs[0];

  const updateField = (fieldname: string, val: unknown) => {
    setFormDoc((prev) => {
      let next: Record<string, unknown> = { ...prev, [fieldname]: val };
      if (
        docstatus === 0 &&
        (fieldname === "items" ||
          fieldname === "taxes" ||
          fieldname === "discount_amount" ||
          fieldname === "additional_discount_percentage")
      ) {
        next = recomputeDocumentTotals(knownFieldNames, next);
      }
      if (fetchSourceFields.has(fieldname) && docstatus === 0) {
        if (resolveTimerRef.current) {
          clearTimeout(resolveTimerRef.current);
        }
        const resolver =
          onResolveFetch ??
          (async (dt: string, d: Record<string, unknown>) => {
            const res = await apiClient.resolveFetch(dt, d);
            return res.doc;
          });
        resolveTimerRef.current = setTimeout(() => {
          void resolver(schema.slug, next)
            .then((resolvedDoc) => {
              setFormDoc((latest) => ({ ...latest, ...resolvedDoc }));
            })
            .catch(() => {
              // Ignore preview error when offline; server enforces authoritatively on save
            });
        }, 120);
      }
      if (
        fieldname === "taxes_and_charges" &&
        docstatus === 0 &&
        typeof val === "string" &&
        val.trim() !== "" &&
        schemaFieldMap.has("taxes")
      ) {
        const target = schemaFieldMap.get("taxes_and_charges")?.options.link_target;
        const tplSlug =
          target === "Purchase Taxes and Charges Template"
            ? "purchase_taxes_and_charges_template"
            : "sales_taxes_and_charges_template";
        void apiClient
          .getDoc(tplSlug, val.trim())
          .then((tpl) => {
            if (!Array.isArray(tpl.taxes)) return;
            const copied = (tpl.taxes as Record<string, unknown>[]).map((t) => ({
              charge_type: t.charge_type ?? "On Net Total",
              account_head: t.account_head ?? "",
              description: t.description ?? t.account_head ?? "",
              rate: t.rate ?? "0",
              add_deduct_tax: t.add_deduct_tax ?? "Add",
              cost_center: t.cost_center ?? null,
            }));
            setFormDoc((latest) =>
              recomputeDocumentTotals(knownFieldNames, { ...latest, taxes: copied }),
            );
          })
          .catch(() => {
            // Template tidak ditemukan atau sedang mode uji offline
          });
      }
      if (
        fieldname === "company" &&
        docstatus === 0 &&
        typeof val === "string" &&
        val.trim() !== "" &&
        (schemaFieldMap.has("debit_to") ||
          schemaFieldMap.has("credit_to") ||
          schemaFieldMap.has("set_warehouse") ||
          schemaFieldMap.has("cost_center"))
      ) {
        void apiClient
          .getDoc("company", val.trim())
          .then((comp) => {
            setFormDoc((latest) => {
              const patched = { ...latest };
              if (schemaFieldMap.has("debit_to") && !patched.debit_to && comp.default_receivable_account) {
                patched.debit_to = comp.default_receivable_account;
              }
              if (schemaFieldMap.has("credit_to") && !patched.credit_to && comp.default_payable_account) {
                patched.credit_to = comp.default_payable_account;
              }
              if (schemaFieldMap.has("set_warehouse") && !patched.set_warehouse && comp.default_warehouse) {
                patched.set_warehouse = comp.default_warehouse;
              }
              if (schemaFieldMap.has("cost_center") && !patched.cost_center && comp.cost_center) {
                patched.cost_center = comp.cost_center;
              }
              return patched;
            });
          })
          .catch(() => {
            // Perusahaan belum ada atau mode uji offline
          });
      }
      return next;
    });
  };

  const renderField = (field: UiFieldSchema) => {
    if (field.hidden || field.is_virtual) return null;
    if (!evaluateSafeExpr(field.depends_on, "visibility", evalCtx)) return null;

    if (field.widget === "editable_grid" || field.widget === "multiselect_grid") {
      const rows = Array.isArray(formDoc[field.fieldname])
        ? (formDoc[field.fieldname] as Record<string, unknown>[])
        : [];
      const isReadOnly =
        docstatus >= 1 && !field.allow_on_submit
          ? true
          : field.read_only ||
            evaluateSafeExpr(field.read_only_depends_on, "read_only", evalCtx);
      return (
        <div key={field.fieldname} className="col-span-full">
          <EditableChildGrid
            field={field}
            rows={rows}
            readOnly={isReadOnly}
            onChange={(nextRows) => updateField(field.fieldname, nextRows)}
          />
        </div>
      );
    }

    if (field.widget === "html_widget" || field.widget === "heading") {
      return (
        <div
          key={field.fieldname}
          className="text-[12.5px] font-semibold py-1"
          style={{ color: "var(--text-secondary)" }}
        >
          {field.label_id}
        </div>
      );
    }

    if (field.widget === "action_button") {
      return (
        <div key={field.fieldname} className="pt-1">
          <button
            type="button"
            data-countimo-action={field.fieldname}
            className="px-3 py-1.5 rounded-full text-[12px] font-medium cursor-pointer"
            style={{
              backgroundColor: "var(--bg-subtle)",
              border: "1px solid var(--border-default)",
              color: "var(--text-primary)",
            }}
          >
            {field.label_id}
          </button>
        </div>
      );
    }

    const permRestricted =
      maxWritablePermlevel !== undefined &&
      (field.permlevel ?? 0) > maxWritablePermlevel;
    const isMandatory =
      field.reqd ||
      evaluateSafeExpr(field.mandatory_depends_on, "mandatory", evalCtx);
    const isReadOnly =
      permRestricted ||
      (docstatus >= 1 && !field.allow_on_submit) ||
      field.read_only ||
      evaluateSafeExpr(field.read_only_depends_on, "read_only", evalCtx);

    const rawVal = formDoc[field.fieldname];
    const strVal = rawVal == null ? "" : String(rawVal);

    if (field.widget === "checkbox") {
      return (
        <label
          key={field.fieldname}
          className="flex items-start gap-2 py-1.5 cursor-pointer"
          data-countimo-field={field.fieldname}
        >
          <input
            type="checkbox"
            checked={Boolean(rawVal)}
            disabled={isReadOnly}
            onChange={(e) => updateField(field.fieldname, e.target.checked)}
            className="mt-0.5"
          />
          <div>
            <div className="flex items-center gap-1 text-[12.5px] font-medium">
              <span>{field.label_id}</span>
              <TermHint
                glossaryKey={field.glossary_key}
                inlineText={field.hint_awam}
                onAskAi={onAskAi}
              />
            </div>
            {field.show_inline_helper && field.hint_awam && (
              <div style={{ fontSize: "var(--fs-hint)", color: "var(--text-muted)" }}>
                {field.hint_awam}
              </div>
            )}
          </div>
        </label>
      );
    }

    const isNumeric = ["currency", "decimal", "percent", "integer", "duration"].includes(
      field.widget,
    );

    return (
      <div key={field.fieldname} className="flex flex-col gap-1">
        <label
          className="flex items-center gap-1 text-[12px] font-medium"
          style={{ color: "var(--text-primary)" }}
        >
          <span>{field.label_id}</span>
          {isMandatory && <span style={{ color: "var(--status-danger)" }}>*</span>}
          <TermHint
            glossaryKey={field.glossary_key}
            inlineText={field.hint_awam}
            onAskAi={onAskAi}
          />
        </label>

        {field.widget === "select" &&
        (field.options.select_options?.length ?? 0) > 0 ? (
          <select
            value={strVal}
            disabled={isReadOnly}
            data-countimo-field={field.fieldname}
            onChange={(e) => updateField(field.fieldname, e.target.value)}
            className="countimo-input px-3 py-2 text-[13.5px]"
          >
            <option value="">-- Pilih --</option>
            {field.options.select_options?.map((opt) => (
              <option key={opt} value={opt}>
                {opt}
              </option>
            ))}
          </select>
        ) : field.widget === "textarea" || field.widget === "rich_text" || field.widget === "json" ? (
          <textarea
            rows={3}
            value={typeof rawVal === "object" && rawVal !== null ? JSON.stringify(rawVal, null, 2) : strVal}
            disabled={isReadOnly}
            data-countimo-field={field.fieldname}
            onChange={(e) => updateField(field.fieldname, e.target.value)}
            className="countimo-input px-3 py-2 text-[13.5px] resize-y"
          />
        ) : (
          <input
            type={
              field.widget === "password"
                ? "password"
                : field.widget === "date"
                  ? "date"
                  : "text"
            }
            value={strVal}
            disabled={isReadOnly}
            placeholder={
              field.options.link_target
                ? `Cari ${field.options.link_target}...`
                : isNumeric
                  ? "0"
                  : ""
            }
            data-countimo-field={field.fieldname}
            onChange={(e) => updateField(field.fieldname, e.target.value)}
            className={`countimo-input px-3 py-2 text-[13.5px] disabled:opacity-60 ${
              isNumeric ? "tabular-nums text-right" : ""
            }`}
          />
        )}

        {field.show_inline_helper && field.hint_awam && (
          <div style={{ fontSize: "var(--fs-hint)", color: "var(--text-muted)" }}>
            {field.hint_awam}
          </div>
        )}
      </div>
    );
  };

  const formContent = (
    <div
      data-countimo-doctype={schema.slug}
      className="flex flex-col h-full overflow-hidden"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderRadius: "16px",
        boxShadow: "var(--shadow-modal)",
        border: "1px solid var(--border-default)",
      }}
    >
      {/* Form Header */}
      <div
        className="flex items-center justify-between gap-3 px-5 py-3.5 shrink-0"
        style={{ borderBottom: "1px solid var(--border-hairline)" }}
      >
        <div className="flex items-center gap-2.5 min-w-0">
          {mode === "fullscreen" && (
            <button
              type="button"
              onClick={onClose}
              className="p-1.5 rounded-full cursor-pointer border-0 bg-[var(--bg-subtle)]"
              style={{ color: "var(--text-primary)" }}
            >
              <ArrowLeft size={16} />
            </button>
          )}
          <div>
            <div className="flex items-center gap-2">
              <h2 className="m-0 font-semibold text-[15px]" style={{ color: "var(--text-primary)" }}>
                {isNew
                  ? `Buat ${schema.label_id}`
                  : `${schema.label_id}: ${String(formDoc.name ?? "")}`}
              </h2>
              {schema.kind === "submittable" && (
                <span
                  className="px-2 py-0.5 rounded-full text-[10.5px] font-semibold"
                  style={{
                    backgroundColor:
                      docstatus === 1
                        ? "var(--accent-emerald-soft)"
                        : "var(--status-warn-soft)",
                    color:
                      docstatus === 1
                        ? "var(--accent-emerald)"
                        : "var(--status-warn)",
                  }}
                >
                  {docstatus === 1 ? "Disubmit" : docstatus === 2 ? "Dibatalkan" : "Draf"}
                </span>
              )}
            </div>
            <div style={{ fontSize: "var(--fs-hint)", color: "var(--text-muted)" }}>
              {schema.name} • {schema.module}
            </div>
          </div>
        </div>

        <div className="flex items-center gap-2">
          {mode === "modal" && onExpandFullscreen && (
            <button
              type="button"
              onClick={onExpandFullscreen}
              title="Buka Layar Penuh"
              className="flex items-center gap-1 px-2.5 py-1.5 rounded-full text-[11.5px] font-medium cursor-pointer"
              style={{
                backgroundColor: "var(--bg-subtle)",
                border: "1px solid var(--border-default)",
                color: "var(--text-primary)",
              }}
            >
              <Maximize2 size={13} />
              <span>Buka Layar Penuh</span>
            </button>
          )}
          <button
            type="button"
            aria-label="Tutup formulir"
            onClick={onClose}
            className="p-1.5 rounded-full border-0 bg-transparent cursor-pointer"
            style={{ color: "var(--text-muted)" }}
          >
            <X size={16} />
          </button>
        </div>
      </div>

      {/* Form Sub-Tabs */}
      {visibleTabs.length > 1 && (
        <div
          className="flex items-center gap-1.5 px-5 py-2 overflow-x-auto shrink-0"
          style={{
            backgroundColor: "var(--bg-subtle)",
            borderBottom: "1px solid var(--border-hairline)",
          }}
        >
          {visibleTabs.map((tab) => {
            const active = tab.id === currentTab?.id;
            return (
              <button
                key={tab.id}
                type="button"
                onClick={() => setActiveTabId(tab.id)}
                className={`px-3.5 py-1.5 rounded-lg border-0 cursor-pointer text-[12.5px] font-medium whitespace-nowrap transition-colors ${
                  active
                    ? "bg-brand-50 text-brand-600 dark:bg-brand-500/15 dark:text-brand-400"
                    : "bg-transparent text-gray-600 dark:text-gray-400 hover:bg-gray-200/60 dark:hover:bg-white/5"
                }`}
              >
                {tab.label_id}
              </button>
            );
          })}
        </div>
      )}

      {/* Form Body */}
      <div className="flex-1 overflow-y-auto p-5 space-y-5">
        {error && (
          <div
            className="px-3.5 py-2.5 rounded-[10px] text-[12px]"
            style={{
              backgroundColor: "var(--status-danger-soft)",
              color: "var(--status-danger)",
            }}
          >
            {error}
          </div>
        )}

        {currentTab?.sections
          .filter(
            (sec) =>
              !sec.hidden && evaluateSafeExpr(sec.depends_on, "visibility", evalCtx),
          )
          .map((sec) => {
            const colCount = Math.min(Math.max(sec.columns.length, 1), 3);
            return (
              <div
                key={sec.id}
                className="pb-4 space-y-3"
                style={{ borderBottom: "1px solid var(--border-hairline)" }}
              >
                {sec.label_id && (
                  <h3
                    className="m-0 font-semibold text-[13.5px]"
                    style={{ color: "var(--text-primary)" }}
                  >
                    {sec.label_id}
                  </h3>
                )}
                <div
                  className="grid gap-4"
                  style={{
                    gridTemplateColumns: `repeat(${colCount}, minmax(0, 1fr))`,
                  }}
                >
                  {sec.columns.map((col) => (
                    <div key={col.id} className="space-y-3">
                      {col.fields.map(renderField)}
                    </div>
                  ))}
                </div>
              </div>
            );
          })}
      </div>

      {/* Form Footer */}
      <div
        className="flex flex-wrap items-center justify-between gap-3 px-5 py-3 shrink-0"
        style={{
          backgroundColor: "var(--bg-subtle)",
          borderTop: "1px solid var(--border-hairline)",
        }}
      >
        <span style={{ fontSize: "var(--fs-hint)", color: "var(--text-muted)" }}>
          {schema.summary_hint_id}
        </span>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onClose}
            className="countimo-btn-secondary h-9 px-4 cursor-pointer"
          >
            Batal
          </button>

          {(docstatus === 0 || (docstatus === 1 && hasAllowOnSubmitField)) && (
            <button
              type="button"
              disabled={saving}
              data-countimo-action={`save_${schema.slug}`}
              onClick={() => void onSave(formDoc, false)}
              className="countimo-btn-primary flex items-center gap-1.5 px-4 py-1.5 border-0 cursor-pointer"
            >
              <Save size={14} />
              <span>
                {saving
                  ? "Menyimpan..."
                  : schema.kind === "single"
                    ? "Simpan Pengaturan"
                    : docstatus === 1
                      ? "Simpan Perubahan"
                      : "Simpan Draf"}
              </span>
            </button>
          )}

          {schema.kind === "submittable" && docstatus === 0 && (
            <button
              type="button"
              disabled={saving}
              data-countimo-action={`submit_${schema.slug}`}
              onClick={() => void onSave(formDoc, true)}
              className="flex items-center gap-1.5 px-4 py-1.5 rounded-full border-0 cursor-pointer text-[12px] font-semibold"
              style={{
                backgroundColor: "var(--accent-emerald)",
                color: "#FFFFFF",
              }}
            >
              <Send size={14} />
              <span>Simpan &amp; Submit</span>
            </button>
          )}

          {schema.kind === "submittable" && docstatus === 1 && !isNew && onCancelDoc && (
            <button
              type="button"
              disabled={saving}
              data-countimo-action={`cancel_${schema.slug}`}
              onClick={() => void onCancelDoc()}
              className="flex items-center gap-1.5 px-4 py-1.5 rounded-full border-0 cursor-pointer text-[12px] font-semibold"
              style={{
                backgroundColor: "var(--status-danger)",
                color: "#FFFFFF",
              }}
            >
              <Ban size={14} />
              <span>{saving ? "Membatalkan..." : "Batalkan Dokumen"}</span>
            </button>
          )}

          {schema.kind === "submittable" && docstatus === 2 && !isNew && onAmendDoc && (
            <button
              type="button"
              disabled={saving}
              data-countimo-action={`amend_${schema.slug}`}
              onClick={() => void onAmendDoc()}
              className="flex items-center gap-1.5 px-4 py-1.5 rounded-full border-0 cursor-pointer text-[12px] font-semibold"
              style={{
                backgroundColor: "var(--accent-emerald)",
                color: "#FFFFFF",
              }}
            >
              <RotateCcw size={14} />
              <span>{saving ? "Membuat Revisi..." : "Buat Revisi (Amend)"}</span>
            </button>
          )}
        </div>
      </div>
    </div>
  );

  if (mode === "fullscreen") {
    return formContent;
  }

  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.18, ease: [0, 0, 0.2, 1] }}
      className="fixed inset-0 z-40 flex items-center justify-center p-4"
      style={{ backgroundColor: "var(--backdrop-modal)" }}
      onClick={onClose}
    >
      <motion.div
        initial={{ opacity: 0, scale: 0.98 }}
        animate={{ opacity: 1, scale: 1 }}
        exit={{ opacity: 0 }}
        transition={{ duration: 0.18, ease: [0, 0, 0.2, 1] }}
        className="w-full max-w-[940px] h-[640px] max-h-[90vh]"
        onClick={(e) => e.stopPropagation()}
      >
        {formContent}
      </motion.div>
    </motion.div>
  );
}
