use countimo_types::CountimoError;

/// Exact 24 attachment formats supported by Countimo AI attachment extractors (`docs/05`).
pub const SUPPORTED_ATTACHMENT_EXTENSIONS: &[&str] = &[
    "bmp", "csv", "docx", "gif", "htm", "html", "jpeg", "jpg", "json", "log", "markdown", "md",
    "pdf", "png", "rst", "text", "tif", "tiff", "tsv", "txt", "webp", "xlsx", "yaml", "yml",
];

#[derive(Debug, Default, Clone, Copy)]
pub struct AttachmentExtractor;

impl AttachmentExtractor {
    pub fn is_supported_extension(ext: &str) -> bool {
        let lower = ext.trim().trim_start_matches('.').to_ascii_lowercase();
        SUPPORTED_ATTACHMENT_EXTENSIONS.contains(&lower.as_str())
    }

    pub fn extract_utf8_preview(ext: &str, bytes: &[u8]) -> Result<String, CountimoError> {
        if !Self::is_supported_extension(ext) {
            return Err(CountimoError::ValidationFailed(format!(
                "format lampiran tidak didukung: {ext}"
            )));
        }
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }
}
