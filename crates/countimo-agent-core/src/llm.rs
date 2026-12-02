use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain_provider::BoxFuture;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmProviderKind {
    OpenAiCompat,
    Gemini,
    Anthropic,
    Ollama,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmProviderConfig {
    pub kind: LlmProviderKind,
    pub base_url: String,
    pub model: String,
    pub key_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlmMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlmToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlmResponse {
    pub text: String,
    #[serde(default)]
    pub tool_calls: Vec<LlmToolCall>,
}

/// LLM provider adapter seam implemented by OpenAI-compatible, Gemini, Anthropic, Ollama,
/// and `ScriptedTestLlm` in `Sub-Milestone 1C`.
pub trait LlmProvider: Send + Sync {
    fn kind(&self) -> LlmProviderKind;
    fn complete<'a>(
        &'a self,
        messages: &'a [LlmMessage],
        tool_schemas: &'a [Value],
    ) -> BoxFuture<'a, LlmResponse>;
}
