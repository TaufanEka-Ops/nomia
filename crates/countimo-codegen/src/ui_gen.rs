use countimo_metadata::MetadataRegistry;

pub use countimo_metadata::{
    UiColumnSchema, UiDoctypeSchema, UiFieldSchema, UiListColumn, UiManifestEntry, UiSectionSchema,
    UiTabSchema, build_manifest_entries, build_ui_schema,
};

use crate::error::CodegenError;

pub fn serialize_ui_manifest(registry: &MetadataRegistry) -> Result<String, CodegenError> {
    let entries = build_manifest_entries(registry);
    Ok(serde_json::to_string_pretty(&entries)? + "\n")
}
