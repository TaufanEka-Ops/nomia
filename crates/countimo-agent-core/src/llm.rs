use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use countimo_types::CountimoError;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use crate::domain_provider::BoxFuture;
use crate::secrets::SecretStore;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmProviderKind {
    OpenAiCompat,
    Gemini,
    Anthropic,
    Ollama,
}

impl LlmProviderKind {
    pub const fn default_base_url(self) -> &'static str {
        match self {
            Self::OpenAiCompat => "https://api.openai.com/v1",
            Self::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            Self::Anthropic => "https://api.anthropic.com/v1",
            Self::Ollama => "http://127.0.0.1:11434",
        }
    }

    pub const fn requires_api_key(self) -> bool {
        !matches!(self, Self::Ollama)
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::OpenAiCompat => "open_ai_compat",
            Self::Gemini => "gemini",
            Self::Anthropic => "anthropic",
            Self::Ollama => "ollama",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThinkingEffort {
    Low,
    #[default]
    Medium,
    High,
    Xhigh,
}

impl ThinkingEffort {
    pub const fn openai_reasoning_effort(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High | Self::Xhigh => "high",
        }
    }

    pub const fn anthropic_budget_tokens(self) -> u32 {
        match self {
            Self::Low => 1024,
            Self::Medium => 4096,
            Self::High => 8192,
            Self::Xhigh => 16384,
        }
    }

    pub const fn gemini_thinking_budget(self) -> u32 {
        match self {
            Self::Low => 512,
            Self::Medium => 2048,
            Self::High => 8192,
            Self::Xhigh => 16384,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmProviderConfig {
    pub kind: LlmProviderKind,
    pub base_url: String,
    pub model: String,
    pub key_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking_effort: Option<ThinkingEffort>,
}

fn model_supports_openai_reasoning(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    [
        "reasoner", "r1", "o1", "o3", "o4", "gpt-5", "v4", "thinking",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn model_supports_anthropic_thinking(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    [
        "claude-3-7",
        "claude-3.7",
        "claude-4",
        "claude-sonnet-4",
        "claude-opus-4",
        "claude-haiku-4",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn model_supports_gemini_thinking(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    ["gemini-2.5", "gemini-3", "thinking"]
        .iter()
        .any(|needle| lower.contains(needle))
}

fn model_supports_ollama_thinking(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    ["deepseek-r1", "qwen3", "reasoner", "thinking", "r1"]
        .iter()
        .any(|needle| lower.contains(needle))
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

/// Production HTTP LLM adapter supporting OpenAI-compat, Gemini, Anthropic, and Ollama via `reqwest` (`rustls`).
pub struct HttpLlmProvider {
    config: LlmProviderConfig,
    secrets: Arc<dyn SecretStore>,
    client: Client,
}

impl HttpLlmProvider {
    pub fn new(
        config: LlmProviderConfig,
        secrets: Arc<dyn SecretStore>,
    ) -> Result<Self, CountimoError> {
        let mut builder = Client::builder().timeout(Duration::from_secs(45));
        let lower_url = config.base_url.to_ascii_lowercase();
        if config.kind == LlmProviderKind::Ollama
            || lower_url.contains("127.0.0.1")
            || lower_url.contains("localhost")
            || lower_url.contains("[::1]")
        {
            builder = builder.no_proxy();
        }
        let client = builder.build().map_err(|e| {
            CountimoError::ValidationFailed(format!("gagal membuat klien HTTP LLM: {e}"))
        })?;
        Ok(Self {
            config,
            secrets,
            client,
        })
    }

    fn resolved_base_url(&self) -> String {
        let trimmed = self.config.base_url.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            self.config.kind.default_base_url().to_owned()
        } else {
            trimmed.to_owned()
        }
    }

    fn resolve_api_key(&self) -> Result<Option<Zeroizing<String>>, CountimoError> {
        let Some(ref key_ref) = self.config.key_ref else {
            if self.config.kind.requires_api_key() {
                return Err(CountimoError::Unauthorized(format!(
                    "referensi kunci API untuk provider {:?} belum diatur di OS Keyring",
                    self.config.kind
                )));
            }
            return Ok(None);
        };
        let secret = self.secrets.get_zeroizing_secret(key_ref)?;
        if secret.as_deref().is_none_or(|s| s.trim().is_empty()) {
            if self.config.kind.requires_api_key() {
                return Err(CountimoError::Unauthorized(format!(
                    "kunci API untuk '{key_ref}' tidak ditemukan di OS Keyring"
                )));
            }
            return Ok(None);
        }
        Ok(secret)
    }

    async fn complete_openai_compat(
        &self,
        messages: &[LlmMessage],
        tool_schemas: &[Value],
    ) -> Result<LlmResponse, CountimoError> {
        let key = self.resolve_api_key()?.ok_or_else(|| {
            CountimoError::Unauthorized("kunci API OpenAI-compatible kosong".to_owned())
        })?;
        let url = format!("{}/chat/completions", self.resolved_base_url());
        let tools: Vec<Value> = tool_schemas
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t["name"],
                        "description": t["description"],
                        "parameters": t["parameters"],
                    }
                })
            })
            .collect();
        let mut base_body = json!({
            "model": self.config.model,
            "messages": messages,
            "temperature": 0.1
        });
        if !tools.is_empty() {
            base_body["tools"] = Value::Array(tools);
        }
        let reasoning_effort = self
            .config
            .thinking_effort
            .filter(|_| model_supports_openai_reasoning(&self.config.model))
            .map(ThinkingEffort::openai_reasoning_effort);
        let mut include_reasoning = reasoning_effort.is_some();

        let raw: Value = loop {
            let mut body = base_body.clone();
            if include_reasoning && let Some(effort) = reasoning_effort {
                body["reasoning_effort"] = Value::String(effort.to_owned());
            }
            let resp = self
                .client
                .post(&url)
                .bearer_auth(key.as_str())
                .json(&body)
                .send()
                .await
                .map_err(|e| {
                    CountimoError::ValidationFailed(format!(
                        "gagal memanggil OpenAI-compat LLM: {e}"
                    ))
                })?;
            let status = resp.status();
            if status == reqwest::StatusCode::BAD_REQUEST && include_reasoning {
                include_reasoning = false;
                continue;
            }
            if !status.is_success() {
                return Err(CountimoError::ValidationFailed(format!(
                    "provider OpenAI-compat mengembalikan HTTP {status}"
                )));
            }
            break resp.json().await.map_err(|e| {
                CountimoError::ValidationFailed(format!(
                    "respons JSON OpenAI-compat tidak valid: {e}"
                ))
            })?;
        };

        let msg = &raw["choices"][0]["message"];
        let text = msg["content"].as_str().unwrap_or_default().to_owned();
        let mut tool_calls = Vec::new();
        if let Some(arr) = msg["tool_calls"].as_array() {
            for (idx, tc) in arr.iter().enumerate() {
                let id = tc["id"]
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("tc-{idx}"));
                let name = tc["function"]["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned();
                let args_val = match &tc["function"]["arguments"] {
                    Value::String(s) => {
                        serde_json::from_str(s).unwrap_or_else(|_| json!({ "raw": s }))
                    }
                    other => other.clone(),
                };
                if !name.is_empty() {
                    tool_calls.push(LlmToolCall {
                        id,
                        name,
                        arguments: args_val,
                    });
                }
            }
        }
        Ok(LlmResponse { text, tool_calls })
    }

    async fn complete_gemini(
        &self,
        messages: &[LlmMessage],
        tool_schemas: &[Value],
    ) -> Result<LlmResponse, CountimoError> {
        let key = self
            .resolve_api_key()?
            .ok_or_else(|| CountimoError::Unauthorized("kunci API Gemini kosong".to_owned()))?;
        let url = format!(
            "{}/models/{}:generateContent",
            self.resolved_base_url(),
            self.config.model
        );
        let mut system_parts = Vec::new();
        let mut contents = Vec::new();
        for m in messages {
            if m.role == "system" {
                system_parts.push(json!({ "text": m.content }));
            } else {
                let role = if m.role == "assistant" {
                    "model"
                } else {
                    "user"
                };
                contents.push(json!({
                    "role": role,
                    "parts": [{ "text": m.content }]
                }));
            }
        }
        let mut base_body = json!({ "contents": contents });
        if !system_parts.is_empty() {
            base_body["systemInstruction"] = json!({ "parts": system_parts });
        }
        if !tool_schemas.is_empty() {
            let decls: Vec<Value> = tool_schemas
                .iter()
                .map(|t| {
                    json!({
                        "name": t["name"],
                        "description": t["description"],
                        "parameters": t["parameters"],
                    })
                })
                .collect();
            base_body["tools"] = json!([{ "functionDeclarations": decls }]);
        }
        let thinking_budget = self
            .config
            .thinking_effort
            .filter(|_| model_supports_gemini_thinking(&self.config.model))
            .map(ThinkingEffort::gemini_thinking_budget);
        let mut include_thinking = thinking_budget.is_some();

        let raw: Value = loop {
            let mut body = base_body.clone();
            if include_thinking && let Some(budget) = thinking_budget {
                body["generationConfig"] = json!({
                    "thinkingConfig": { "thinkingBudget": budget }
                });
            }
            let resp = self
                .client
                .post(&url)
                .header("x-goog-api-key", key.as_str())
                .json(&body)
                .send()
                .await
                .map_err(|e| {
                    CountimoError::ValidationFailed(format!("gagal memanggil Gemini LLM: {e}"))
                })?;
            let status = resp.status();
            if status == reqwest::StatusCode::BAD_REQUEST && include_thinking {
                include_thinking = false;
                continue;
            }
            if !status.is_success() {
                return Err(CountimoError::ValidationFailed(format!(
                    "provider Gemini mengembalikan HTTP {status}"
                )));
            }
            break resp.json().await.map_err(|e| {
                CountimoError::ValidationFailed(format!("respons JSON Gemini tidak valid: {e}"))
            })?;
        };

        let mut texts = Vec::new();
        let mut tool_calls = Vec::new();
        if let Some(parts) = raw["candidates"][0]["content"]["parts"].as_array() {
            for (idx, part) in parts.iter().enumerate() {
                if let Some(t) = part["text"].as_str() {
                    texts.push(t.to_owned());
                }
                if let Some(fc) = part.get("functionCall")
                    && let Some(name) = fc["name"].as_str()
                {
                    tool_calls.push(LlmToolCall {
                        id: format!("gemini-tc-{idx}"),
                        name: name.to_owned(),
                        arguments: fc.get("args").cloned().unwrap_or_else(|| json!({})),
                    });
                }
            }
        }
        Ok(LlmResponse {
            text: texts.join("\n"),
            tool_calls,
        })
    }

    async fn complete_anthropic(
        &self,
        messages: &[LlmMessage],
        tool_schemas: &[Value],
    ) -> Result<LlmResponse, CountimoError> {
        let key = self
            .resolve_api_key()?
            .ok_or_else(|| CountimoError::Unauthorized("kunci API Anthropic kosong".to_owned()))?;
        let url = format!("{}/messages", self.resolved_base_url());
        let mut system_prompts = Vec::new();
        let mut chat_messages = Vec::new();
        for m in messages {
            if m.role == "system" {
                system_prompts.push(m.content.as_str());
            } else {
                let role = if m.role == "assistant" {
                    "assistant"
                } else {
                    "user"
                };
                chat_messages.push(json!({ "role": role, "content": m.content }));
            }
        }
        let mut base_body = json!({
            "model": self.config.model,
            "max_tokens": 2048,
            "messages": chat_messages,
        });
        if !system_prompts.is_empty() {
            base_body["system"] = Value::String(system_prompts.join("\n\n"));
        }
        if !tool_schemas.is_empty() {
            let tools: Vec<Value> = tool_schemas
                .iter()
                .map(|t| {
                    json!({
                        "name": t["name"],
                        "description": t["description"],
                        "input_schema": t["parameters"],
                    })
                })
                .collect();
            base_body["tools"] = Value::Array(tools);
        }
        let thinking_budget = self
            .config
            .thinking_effort
            .filter(|_| model_supports_anthropic_thinking(&self.config.model))
            .map(ThinkingEffort::anthropic_budget_tokens);
        let mut include_thinking = thinking_budget.is_some();

        let raw: Value = loop {
            let mut body = base_body.clone();
            if include_thinking && let Some(budget) = thinking_budget {
                body["thinking"] = json!({ "type": "enabled", "budget_tokens": budget });
                body["max_tokens"] = json!(budget + 1024);
            }
            let resp = self
                .client
                .post(&url)
                .header("x-api-key", key.as_str())
                .header("anthropic-version", "2023-06-01")
                .json(&body)
                .send()
                .await
                .map_err(|e| {
                    CountimoError::ValidationFailed(format!("gagal memanggil Anthropic LLM: {e}"))
                })?;
            let status = resp.status();
            if status == reqwest::StatusCode::BAD_REQUEST && include_thinking {
                include_thinking = false;
                continue;
            }
            if !status.is_success() {
                return Err(CountimoError::ValidationFailed(format!(
                    "provider Anthropic mengembalikan HTTP {status}"
                )));
            }
            break resp.json().await.map_err(|e| {
                CountimoError::ValidationFailed(format!("respons JSON Anthropic tidak valid: {e}"))
            })?;
        };

        let mut texts = Vec::new();
        let mut tool_calls = Vec::new();
        if let Some(blocks) = raw["content"].as_array() {
            for (idx, block) in blocks.iter().enumerate() {
                match block["type"].as_str() {
                    Some("text") => {
                        if let Some(t) = block["text"].as_str() {
                            texts.push(t.to_owned());
                        }
                    }
                    Some("tool_use") => {
                        if let Some(name) = block["name"].as_str() {
                            tool_calls.push(LlmToolCall {
                                id: block["id"]
                                    .as_str()
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| format!("anth-tc-{idx}")),
                                name: name.to_owned(),
                                arguments: block.get("input").cloned().unwrap_or_else(|| json!({})),
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(LlmResponse {
            text: texts.join("\n"),
            tool_calls,
        })
    }

    async fn complete_ollama(
        &self,
        messages: &[LlmMessage],
        tool_schemas: &[Value],
    ) -> Result<LlmResponse, CountimoError> {
        let key_opt = self.resolve_api_key()?;
        let url = format!("{}/api/chat", self.resolved_base_url());
        let tools: Vec<Value> = tool_schemas
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t["name"],
                        "description": t["description"],
                        "parameters": t["parameters"],
                    }
                })
            })
            .collect();
        let mut base_body = json!({
            "model": self.config.model,
            "messages": messages,
            "stream": false,
        });
        if !tools.is_empty() {
            base_body["tools"] = Value::Array(tools);
        }
        let use_think = self.config.thinking_effort.is_some_and(|effort| {
            matches!(
                effort,
                ThinkingEffort::Medium | ThinkingEffort::High | ThinkingEffort::Xhigh
            )
        }) && model_supports_ollama_thinking(&self.config.model);
        let mut include_think = use_think;

        let raw: Value = loop {
            let mut body = base_body.clone();
            if include_think {
                body["think"] = json!(true);
            }
            let mut req = self.client.post(&url).json(&body);
            if let Some(ref key) = key_opt {
                req = req.bearer_auth(key.as_str());
            }
            let resp = req.send().await.map_err(|e| {
                CountimoError::ValidationFailed(format!("gagal memanggil Ollama lokal: {e}"))
            })?;
            let status = resp.status();
            if status == reqwest::StatusCode::BAD_REQUEST && include_think {
                include_think = false;
                continue;
            }
            if !status.is_success() {
                return Err(CountimoError::ValidationFailed(format!(
                    "provider Ollama mengembalikan HTTP {status}"
                )));
            }
            break resp.json().await.map_err(|e| {
                CountimoError::ValidationFailed(format!("respons JSON Ollama tidak valid: {e}"))
            })?;
        };

        let msg = &raw["message"];
        let text = msg["content"].as_str().unwrap_or_default().to_owned();
        let mut tool_calls = Vec::new();
        if let Some(arr) = msg["tool_calls"].as_array() {
            for (idx, tc) in arr.iter().enumerate() {
                if let Some(name) = tc["function"]["name"].as_str() {
                    tool_calls.push(LlmToolCall {
                        id: format!("ollama-tc-{idx}"),
                        name: name.to_owned(),
                        arguments: tc["function"]
                            .get("arguments")
                            .cloned()
                            .unwrap_or_else(|| json!({})),
                    });
                }
            }
        }
        Ok(LlmResponse { text, tool_calls })
    }
}

impl LlmProvider for HttpLlmProvider {
    fn kind(&self) -> LlmProviderKind {
        self.config.kind
    }

    fn complete<'a>(
        &'a self,
        messages: &'a [LlmMessage],
        tool_schemas: &'a [Value],
    ) -> BoxFuture<'a, LlmResponse> {
        Box::pin(async move {
            match self.config.kind {
                LlmProviderKind::OpenAiCompat => {
                    self.complete_openai_compat(messages, tool_schemas).await
                }
                LlmProviderKind::Gemini => self.complete_gemini(messages, tool_schemas).await,
                LlmProviderKind::Anthropic => self.complete_anthropic(messages, tool_schemas).await,
                LlmProviderKind::Ollama => self.complete_ollama(messages, tool_schemas).await,
            }
        })
    }
}

/// Lists available model names from a provider's models endpoint (or curated defaults for
/// Anthropic/Gemini when their live endpoint is unavailable). Never logs API keys.
pub async fn list_available_llm_models(
    kind: LlmProviderKind,
    base_url: &str,
    api_key: Option<&str>,
) -> Result<Vec<String>, CountimoError> {
    const TIMEOUT_SECS: u64 = 10;
    let trimmed = base_url.trim().trim_end_matches('/');
    let base = if trimmed.is_empty() {
        kind.default_base_url()
    } else {
        trimmed
    };
    let mut builder = Client::builder().timeout(Duration::from_secs(TIMEOUT_SECS));
    let lower = base.to_ascii_lowercase();
    if kind == LlmProviderKind::Ollama
        || lower.contains("127.0.0.1")
        || lower.contains("localhost")
        || lower.contains("[::1]")
    {
        builder = builder.no_proxy();
    }
    let client = builder.build().map_err(|e| {
        CountimoError::ValidationFailed(format!("gagal menyiapkan koneksi ke provider: {e}"))
    })?;
    let key = api_key.map(str::trim).filter(|value| !value.is_empty());

    match kind {
        LlmProviderKind::Ollama => {
            let url = format!("{base}/api/tags");
            let resp = client.get(&url).send().await.map_err(|e| {
                CountimoError::ValidationFailed(format!(
                    "gagal menghubungi Ollama lokal di {base}. Pastikan aplikasi Ollama sudah berjalan. ({e})"
                ))
            })?;
            let status = resp.status();
            let raw: Value = resp.json().await.map_err(|e| {
                CountimoError::ValidationFailed(format!(
                    "respons Ollama tidak valid (bukan JSON): {e}"
                ))
            })?;
            if !status.is_success() {
                return Err(CountimoError::ValidationFailed(format!(
                    "Ollama mengembalikan HTTP {status}. Periksa kembali alamat server Ollama."
                )));
            }
            let models: Vec<String> = raw["models"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| {
                            item["name"]
                                .as_str()
                                .or_else(|| item["model"].as_str())
                                .map(str::trim)
                                .filter(|name| !name.is_empty())
                                .map(str::to_owned)
                        })
                        .collect()
                })
                .unwrap_or_default();
            if models.is_empty() {
                return Err(CountimoError::ValidationFailed(
                    "Tidak ada model Ollama yang terinstal. Jalankan 'ollama pull <nama-model>' lalu coba lagi."
                        .to_owned(),
                ));
            }
            Ok(models)
        }
        LlmProviderKind::OpenAiCompat => {
            let url = format!("{base}/models");
            let mut req = client.get(&url);
            if let Some(key) = key {
                req = req.bearer_auth(key);
            }
            let resp = req.send().await.map_err(|e| {
                CountimoError::ValidationFailed(format!(
                    "gagal menghubungi endpoint model di {base}: {e}"
                ))
            })?;
            let status = resp.status();
            let raw: Value = resp.json().await.map_err(|e| {
                CountimoError::ValidationFailed(format!(
                    "respons daftar model tidak valid (bukan JSON): {e}"
                ))
            })?;
            if !status.is_success() {
                return Err(CountimoError::ValidationFailed(format!(
                    "provider menolak permintaan daftar model (HTTP {status}). Periksa API Key dan Base URL."
                )));
            }
            let models: Vec<String> = raw["data"]
                .as_array()
                .or_else(|| raw["models"].as_array())
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| {
                            item["id"]
                                .as_str()
                                .or_else(|| item["name"].as_str())
                                .map(str::trim)
                                .filter(|id| !id.is_empty())
                                .map(str::to_owned)
                        })
                        .collect()
                })
                .unwrap_or_default();
            if models.is_empty() {
                return Err(CountimoError::ValidationFailed(
                    "Provider tidak mengembalikan daftar model. Anda tetap bisa mengetik nama model secara manual."
                        .to_owned(),
                ));
            }
            Ok(models)
        }
        LlmProviderKind::Anthropic => {
            if let Some(key) = key {
                let url = format!("{base}/models");
                if let Ok(resp) = client
                    .get(&url)
                    .header("x-api-key", key)
                    .header("anthropic-version", "2023-06-01")
                    .send()
                    .await
                    && resp.status().is_success()
                    && let Ok(raw) = resp.json::<Value>().await
                {
                    let models: Vec<String> = raw["data"]
                        .as_array()
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(|item| item["id"].as_str())
                                .map(str::trim)
                                .filter(|id| !id.is_empty())
                                .map(str::to_owned)
                                .collect()
                        })
                        .unwrap_or_default();
                    if !models.is_empty() {
                        return Ok(models);
                    }
                }
            }
            Ok(curated_anthropic_models())
        }
        LlmProviderKind::Gemini => {
            if let Some(key) = key {
                let url = format!("{base}/models");
                if let Ok(resp) = client.get(&url).header("x-goog-api-key", key).send().await
                    && resp.status().is_success()
                    && let Ok(raw) = resp.json::<Value>().await
                {
                    let models: Vec<String> = raw["models"]
                        .as_array()
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(|item| item["name"].as_str())
                                .map(|name| {
                                    name.trim().strip_prefix("models/").unwrap_or(name.trim())
                                })
                                .filter(|id| !id.is_empty())
                                .map(str::to_owned)
                                .collect()
                        })
                        .unwrap_or_default();
                    if !models.is_empty() {
                        return Ok(models);
                    }
                }
            }
            Ok(curated_gemini_models())
        }
    }
}

fn curated_anthropic_models() -> Vec<String> {
    vec![
        "claude-3-7-sonnet-latest".to_owned(),
        "claude-3-5-sonnet-latest".to_owned(),
        "claude-3-5-haiku-latest".to_owned(),
    ]
}

fn curated_gemini_models() -> Vec<String> {
    vec![
        "gemini-2.5-flash".to_owned(),
        "gemini-2.5-pro".to_owned(),
        "gemini-2.0-flash".to_owned(),
    ]
}

/// Triggers an Ollama model download (`POST /api/pull`, non-streaming) on a local/specified endpoint.
pub async fn pull_ollama_model(base_url: &str, model: &str) -> Result<(), CountimoError> {
    let trimmed_model = model.trim();
    if trimmed_model.is_empty() {
        return Err(CountimoError::ValidationFailed(
            "nama model Ollama wajib diisi".to_owned(),
        ));
    }
    let trimmed = base_url.trim().trim_end_matches('/');
    let base = if trimmed.is_empty() {
        LlmProviderKind::Ollama.default_base_url()
    } else {
        trimmed
    };
    let mut builder = Client::builder().timeout(Duration::from_secs(600));
    let lower = base.to_ascii_lowercase();
    if lower.contains("127.0.0.1") || lower.contains("localhost") || lower.contains("[::1]") {
        builder = builder.no_proxy();
    }
    let client = builder.build().map_err(|e| {
        CountimoError::ValidationFailed(format!("gagal menyiapkan koneksi Ollama: {e}"))
    })?;
    let url = format!("{base}/api/pull");
    let resp = client
        .post(&url)
        .json(&json!({ "name": trimmed_model, "stream": false }))
        .send()
        .await
        .map_err(|e| {
            CountimoError::ValidationFailed(format!(
                "gagal menarik model '{trimmed_model}' dari {base}. Pastikan Ollama aktif & internet terhubung. ({e})"
            ))
        })?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(CountimoError::ValidationFailed(format!(
            "Ollama gagal menarik model '{trimmed_model}' (HTTP {status}): {body}"
        )));
    }
    Ok(())
}

pub fn build_llm_provider(
    config: LlmProviderConfig,
    secrets: Arc<dyn SecretStore>,
) -> Result<Arc<dyn LlmProvider>, CountimoError> {
    Ok(Arc::new(HttpLlmProvider::new(config, secrets)?))
}

/// Deterministic scripted LLM adapter for `S1C-1` TDD unit & security tests.
pub struct ScriptedTestLlm {
    kind: LlmProviderKind,
    responses: Mutex<VecDeque<LlmResponse>>,
    pub captured_turns: Mutex<Vec<Vec<LlmMessage>>>,
}

impl ScriptedTestLlm {
    pub fn new(kind: LlmProviderKind, responses: Vec<LlmResponse>) -> Self {
        Self {
            kind,
            responses: Mutex::new(responses.into()),
            captured_turns: Mutex::new(Vec::new()),
        }
    }
}

impl LlmProvider for ScriptedTestLlm {
    fn kind(&self) -> LlmProviderKind {
        self.kind
    }

    fn complete<'a>(
        &'a self,
        messages: &'a [LlmMessage],
        _tool_schemas: &'a [Value],
    ) -> BoxFuture<'a, LlmResponse> {
        Box::pin(async move {
            if let Ok(mut captured) = self.captured_turns.lock() {
                captured.push(messages.to_vec());
            }
            let mut queue = self.responses.lock().map_err(|_| {
                CountimoError::ValidationFailed("scripted llm lock poisoned".to_owned())
            })?;
            queue.pop_front().ok_or_else(|| {
                CountimoError::ValidationFailed("antrean respons ScriptedTestLlm habis".to_owned())
            })
        })
    }
}
