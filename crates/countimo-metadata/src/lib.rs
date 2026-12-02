//! Runtime metadata model, SafeExpr evaluator, glossary, and Clean-Room spec registry.

pub mod error;
pub mod field_type;
pub mod generated_manifest;
pub mod glossary;
pub mod registry;
pub mod safe_expr;
pub mod spec;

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
