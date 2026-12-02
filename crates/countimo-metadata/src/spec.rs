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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocPermSpec {
    pub role: String,
    #[serde(default)]
    pub permlevel: u32,
    #[serde(default)]
    pub if_owner: bool,
    #[serde(default)]
    pub read: bool,
    #[serde(default)]
    pub write: bool,
    #[serde(default)]
    pub create: bool,
    #[serde(default)]
    pub delete: bool,
    #[serde(default)]
    pub submit: bool,
    #[serde(default)]
    pub cancel: bool,
    #[serde(default)]
    pub amend: bool,
    #[serde(default)]
    pub report: bool,
    #[serde(default)]
    pub export: bool,
    #[serde(default)]
    pub import: bool,
    #[serde(default)]
    pub print: bool,
    #[serde(default)]
    pub email: bool,
    #[serde(default)]
    pub select: bool,
    #[serde(default)]
    pub share: bool,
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
    #[serde(default)]
    pub is_virtual_doctype: bool,
    #[serde(default)]
    pub permissions: Vec<DocPermSpec>,
    pub fields: Vec<FieldSpec>,
}

impl DoctypeSpec {
    /// Classification priority: `Single` > standalone `Virtual` > physical (`ChildTable`/`Tree`/`Submittable`/`Document`).
    pub const fn is_physical_table(&self) -> bool {
        !matches!(self.kind, EntityKind::Single | EntityKind::Virtual)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarItemSpec {
    pub label: String,
    pub label_id: String,
    #[serde(default)]
    pub item_type: String,
    #[serde(default)]
    pub link_to: Option<String>,
    #[serde(default)]
    pub link_type: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub idx: u32,
    #[serde(default)]
    pub child_items: Vec<SidebarItemSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarSpec {
    pub name: String,
    pub label_id: String,
    pub module: String,
    #[serde(default)]
    pub app: Option<String>,
    #[serde(default)]
    pub items: Vec<SidebarItemSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarsFile {
    pub version: String,
    pub count: usize,
    pub sidebars: Vec<SidebarSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceShortcutSpec {
    pub label: String,
    pub label_id: String,
    pub link_to: String,
    #[serde(default)]
    pub shortcut_type: String,
    #[serde(default)]
    pub doc_view: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub stats_filter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceLinkSpec {
    pub label: String,
    pub label_id: String,
    #[serde(default)]
    pub link_to: Option<String>,
    #[serde(default)]
    pub link_type: Option<String>,
    #[serde(default)]
    pub is_query_report: bool,
    #[serde(default)]
    pub onboard: bool,
    #[serde(default)]
    pub dependencies: Option<String>,
    #[serde(default)]
    pub link_count: u32,
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceSpec {
    pub name: String,
    pub label_id: String,
    pub module: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub parent_page: Option<String>,
    #[serde(default = "default_true")]
    pub public: bool,
    #[serde(default)]
    pub shortcuts: Vec<WorkspaceShortcutSpec>,
    #[serde(default)]
    pub links: Vec<WorkspaceLinkSpec>,
}

const fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspacesFile {
    pub version: String,
    pub count: usize,
    pub workspaces: Vec<WorkspaceSpec>,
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
