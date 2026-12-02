use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctypeAuditEntry {
    pub slug: String,
    pub name: String,
    pub kind: String,
    pub total_fields: usize,
    pub sql_columns: usize,
    pub virtual_fields_skipped: usize,
    pub child_tables_included: usize,
    pub child_tables_deferred: usize,
    pub safe_expr_total: usize,
    pub safe_expr_unsupported: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditReport {
    pub doctype_count: usize,
    pub physical_table_count: usize,
    pub single_count: usize,
    pub total_fields: usize,
    pub safe_expr_total: usize,
    pub safe_expr_unsupported: usize,
    pub entries: Vec<DoctypeAuditEntry>,
}
