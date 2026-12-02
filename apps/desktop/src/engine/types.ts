export type EntityKind =
  | "document"
  | "submittable"
  | "child_table"
  | "single"
  | "tree"
  | "virtual";

export type AreaNavId =
  | "beranda"
  | "penjualan"
  | "pembelian"
  | "persediaan"
  | "manufaktur"
  | "kas_bank"
  | "buku_besar"
  | "aset_tetap"
  | "laporan_pajak"
  | "modul_lain"
  | "setelan";

export type ValueRef =
  | { kind: "doc"; field: string }
  | { kind: "parent"; field: string }
  | { kind: "is_local" }
  | { kind: "docstatus" }
  | { kind: "parent_doctype" }
  | { kind: "session_user" }
  | { kind: "len"; target: ValueRef }
  | { kind: "int_coerce"; target: ValueRef }
  | { kind: "float_coerce"; target: ValueRef }
  | { kind: "lit"; value: unknown };

export type SafeExpr =
  | { op: "and"; args: SafeExpr[] }
  | { op: "or"; args: SafeExpr[] }
  | { op: "not"; arg: SafeExpr }
  | { op: "truthy"; target: ValueRef }
  | { op: "eq"; left: ValueRef; right: ValueRef }
  | { op: "ne"; left: ValueRef; right: ValueRef }
  | { op: "gt"; left: ValueRef; right: ValueRef }
  | { op: "lt"; left: ValueRef; right: ValueRef }
  | { op: "gte"; left: ValueRef; right: ValueRef }
  | { op: "lte"; left: ValueRef; right: ValueRef }
  | { op: "in"; needle: ValueRef; haystack: unknown[] }
  | { op: "not_in"; needle: ValueRef; haystack: unknown[] }
  | { op: "every_not_truthy"; table: string; field: string }
  | { op: "unsupported_hook"; reason: string };

export interface FieldOptions {
  link_target?: string | null;
  dynamic_link_pointer?: string | null;
  select_options?: string[];
  child_doctype?: string | null;
}

export interface FetchFromRule {
  source_field: string;
  target_field: string;
  if_empty: boolean;
}

export interface UiFieldSchema {
  fieldname: string;
  fieldtype: string;
  widget: string;
  label_id: string;
  glossary_key: string | null;
  hint_awam: string | null;
  show_inline_helper: boolean;
  options: FieldOptions;
  child_status: "included" | "deferred" | null;
  child_schema_slug: string | null;
  default_value: string | null;
  reqd: boolean;
  unique: boolean;
  read_only: boolean;
  hidden: boolean;
  allow_on_submit: boolean;
  is_virtual: boolean;
  is_custom_overlay: boolean;
  permlevel?: number;
  fetch_from: FetchFromRule | null;
  depends_on: SafeExpr | null;
  mandatory_depends_on: SafeExpr | null;
  read_only_depends_on: SafeExpr | null;
}

export interface UiColumnSchema {
  id: string;
  fields: UiFieldSchema[];
}

export interface UiSectionSchema {
  id: string;
  label_id: string;
  glossary_key: string | null;
  depends_on: SafeExpr | null;
  hidden: boolean;
  columns: UiColumnSchema[];
}

export interface UiTabSchema {
  id: string;
  label_id: string;
  depends_on: SafeExpr | null;
  hidden: boolean;
  sections: UiSectionSchema[];
}

export interface UiListColumn {
  fieldname: string;
  label_id: string;
  fieldtype: string;
  glossary_key: string | null;
}

export interface AutonameRule {
  mode: string;
  pattern?: string | null;
  field?: string | null;
  series_options?: string[];
}

export interface UiDoctypeSchema {
  slug: string;
  name: string;
  label_id: string;
  module: string;
  area_nav: AreaNavId;
  kind: EntityKind;
  autoname: AutonameRule;
  tree_parent_field: string | null;
  title_field: string | null;
  search_fields: string[];
  summary_hint_id: string;
  glossary_key: string | null;
  list_columns: UiListColumn[];
  standard_filters: UiListColumn[];
  tabs: UiTabSchema[];
}

export interface UiManifestEntry {
  slug: string;
  name: string;
  label_id: string;
  module: string;
  area_nav: AreaNavId;
  kind: EntityKind;
  field_count: number;
  summary_hint_id: string;
  glossary_key: string | null;
}

export interface GlossaryTerm {
  glossary_key: string;
  istilah_en: string;
  label_id: string;
  kategori: string;
  hint_awam: string;
  contoh_umkm: string;
  posisi_default: string;
}

export interface OpenDocChip {
  key: string;
  slug: string;
  docName: string; // "__new__" for unsaved form
  label: string;
}
