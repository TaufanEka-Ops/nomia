use serde::{Deserialize, Serialize};

use crate::field_type::FieldType;
use crate::safe_expr::SafeExpr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Document,
    Submittable,
    ChildTable,
    Single,
    Tree,
    Virtual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AreaNav {
    Beranda,
    Penjualan,
    Pembelian,
    Persediaan,
    Manufaktur,
    KasBank,
    BukuBesar,
    AsetTetap,
    LaporanPajak,
    ModulLain,
    Setelan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutonameMode {
    NamingSeries,
    Field,
    Format,
    Expression,
    Hash,
    Prompt,
    Autoincrement,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutonameRule {
    pub mode: AutonameMode,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub series_options: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldOptions {
    #[serde(default)]
    pub link_target: Option<String>,
    #[serde(default)]
    pub dynamic_link_pointer: Option<String>,
    #[serde(default)]
    pub select_options: Vec<String>,
    #[serde(default)]
    pub child_doctype: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchFromRule {
    pub source_field: String,
    pub target_field: String,
    #[serde(default)]
    pub if_empty: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldSpec {
    pub fieldname: String,
    pub fieldtype: FieldType,
    pub label_id: String,
    #[serde(default)]
    pub glossary_key: Option<String>,
    #[serde(default)]
    pub hint_awam: Option<String>,
    #[serde(default)]
    pub show_inline_helper: bool,
    #[serde(default)]
    pub options: FieldOptions,
    #[serde(default)]
    pub default_value: Option<String>,
    #[serde(default)]
    pub reqd: bool,
    #[serde(default)]
    pub unique: bool,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub allow_on_submit: bool,
    #[serde(default)]
    pub in_list_view: bool,
    #[serde(default)]
    pub in_standard_filter: bool,
    #[serde(default)]
    pub is_virtual: bool,
    #[serde(default)]
    pub is_custom_overlay: bool,
    #[serde(default)]
    pub permlevel: u32,
    #[serde(default)]
    pub fetch_from: Option<FetchFromRule>,
    #[serde(default)]
    pub depends_on: Option<SafeExpr>,
    #[serde(default)]
    pub mandatory_depends_on: Option<SafeExpr>,
    #[serde(default)]
    pub read_only_depends_on: Option<SafeExpr>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DoctypeSpec {
    pub slug: String,
    pub name: String,
    pub label_id: String,
    pub module: String,
    pub area_nav: AreaNav,
    pub kind: EntityKind,
    pub autoname: AutonameRule,
    #[serde(default)]
    pub tree_parent_field: Option<String>,
    #[serde(default)]
    pub title_field: Option<String>,
    #[serde(default)]
    pub search_fields: Vec<String>,
    #[serde(default)]
    pub summary_hint_id: String,
    #[serde(default)]
    pub glossary_key: Option<String>,
    pub fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctypeIndexEntry {
    pub slug: String,
    pub name: String,
    pub label_id: String,
    pub kind: EntityKind,
    pub module: String,
    pub area_nav: AreaNav,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctypeIndex {
    pub version: String,
    pub count: usize,
    pub doctypes: Vec<DoctypeIndexEntry>,
}
