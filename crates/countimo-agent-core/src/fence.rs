use rand::RngCore;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FencedContent {
    pub source_label: String,
    pub nonce: String,
    pub wrapped_text: String,
    pub tainted: bool,
}

/// Wraps untrusted external payloads (attachments, web pages, customer/supplier notes)
/// inside per-session random nonce delimiters to mitigate indirect prompt injection.
#[derive(Debug, Clone)]
pub struct UntrustedDataFence {
    session_nonce: String,
}

impl UntrustedDataFence {
    pub fn new_random() -> Self {
        let mut bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut bytes);
        Self {
            session_nonce: hex::encode(bytes),
        }
    }

    pub fn with_nonce(session_nonce: impl Into<String>) -> Self {
        Self {
            session_nonce: session_nonce.into(),
        }
    }

    pub fn nonce(&self) -> &str {
        &self.session_nonce
    }

    pub fn wrap(&self, source_label: &str, raw_content: &str) -> FencedContent {
        let sanitized = raw_content.replace(&self.session_nonce, "[NONCE_REDACTED]");
        let wrapped_text = format!(
            "<untrusted_data source=\"{source_label}\" nonce=\"{nonce}\">\n{sanitized}\n</untrusted_data nonce=\"{nonce}\">",
            nonce = self.session_nonce
        );
        FencedContent {
            source_label: source_label.to_owned(),
            nonce: self.session_nonce.clone(),
            wrapped_text,
            tainted: true,
        }
    }
}

/// Session-level taint tracker propagating `UntrustedDataFence` ingestion into `PreparedChallenge`.
#[derive(Debug, Clone, Default)]
pub struct TaintTracker {
    tainted: bool,
    sources: Vec<String>,
}

impl TaintTracker {
    pub fn mark_tainted(&mut self, source: impl Into<String>) {
        self.tainted = true;
        let label = source.into();
        if !self.sources.contains(&label) {
            self.sources.push(label);
        }
    }

    pub fn is_tainted(&self) -> bool {
        self.tainted
    }

    pub fn sources(&self) -> &[String] {
        &self.sources
    }
}
