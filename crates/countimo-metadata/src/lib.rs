//! Runtime metadata model, SafeExpr evaluator, glossary, and Clean-Room spec registry.

pub mod error;
pub mod field_type;
pub mod generated_manifest;
pub mod glossary;
pub mod registry;
pub mod safe_expr;
pub mod spec;
pub mod ui_schema;

pub use error::MetadataError;
pub use field_type::FieldType;
pub use glossary::{GlossaryFile, GlossaryTerm};
pub use registry::MetadataRegistry;
pub use safe_expr::{EvalContext, ExprKind, SafeExpr, ValueRef};
pub use spec::{
    AreaNav, AutonameMode, AutonameRule, DocPermSpec, DoctypeIndex, DoctypeIndexEntry, DoctypeSpec,
    EntityKind, FetchFromRule, FieldOptions, FieldSpec, SidebarItemSpec, SidebarSpec,
    SidebarsFile, WorkspaceLinkSpec, WorkspaceShortcutSpec, WorkspaceSpec, WorkspacesFile,
};
pub use ui_schema::{
    UiColumnSchema, UiDoctypeSchema, UiFieldSchema, UiListColumn, UiManifestEntry, UiSectionSchema,
    UiTabSchema, build_manifest_entries, build_ui_schema, compute_schema_etag,
    project_ui_schema_with_permlevel,
};
