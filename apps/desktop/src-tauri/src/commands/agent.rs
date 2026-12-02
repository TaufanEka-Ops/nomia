//! Sub-Milestone 1C slot: Per-desktop AI Agent (`countimo-agent-core`) & LLM Keyring Tauri commands.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use countimo_agent_core::{
    AgentOrchestrator, AgentTurnRequest, AgentTurnResponse, AttachmentInput, ChannelUiBridge,
    HttpLlmProvider, HttpServerGateway, LlmMessage, LlmProvider, LlmProviderConfig, LlmProviderKind,
    PendingUiActionHub, SecretStore, ServerGateway, build_signed_confirmation_approval,
};
use countimo_types::{AuthPrincipal, CountimoError, PreparedChallenge, UiAction};
use ed25519_dalek::{Signer, SigningKey};
use rand::RngCore;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter, State};
use zeroize::Zeroizing;

const KEYRING_SERVICE: &str = "countimo-desktop";
const DEVICE_KEY_ENTRY: &str = "device_ed25519_seed_hex";

/// OS Credential Store (`keyring`) adapter keeping LLM API keys & Ed25519 Device Key outside WebView JS.
#[derive(Default)]
pub struct KeyringSecretStore;

impl KeyringSecretStore {
    fn entry(key: &str) -> Result<keyring::Entry, CountimoError> {
        keyring::Entry::new(KEYRING_SERVICE, key).map_err(|e| {
            CountimoError::Unauthorized(format!("gagal membuka OS Keyring untuk '{key}': {e}"))
        })
    }

    fn load_or_create_signing_key(&self) -> Result<SigningKey, CountimoError> {
        if let Some(hex_seed) = self.get_zeroizing_secret(DEVICE_KEY_ENTRY)? {
            let raw = hex::decode(hex_seed.trim()).map_err(|_| {
                CountimoError::Unauthorized("format Device Key OS Keyring rusak".to_owned())
            })?;
            let seed: [u8; 32] = raw.try_into().map_err(|_| {
                CountimoError::Unauthorized("panjang Device Key OS Keyring tidak 32 byte".to_owned())
            })?;
            return Ok(SigningKey::from_bytes(&seed));
        }

        let mut seed = [0u8; 32];
        OsRng.fill_bytes(&mut seed);
        let hex_seed = Zeroizing::new(hex::encode(seed));
        self.set_secret(DEVICE_KEY_ENTRY, &hex_seed)?;
        Ok(SigningKey::from_bytes(&seed))
    }
}

impl SecretStore for KeyringSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, CountimoError> {
        let entry = Self::entry(key)?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(CountimoError::Unauthorized(format!(
                "gagal membaca rahasia OS Keyring '{key}': {err}"
            ))),
        }
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), CountimoError> {
        let entry = Self::entry(key)?;
        entry.set_password(value).map_err(|err| {
            CountimoError::Unauthorized(format!("gagal menyimpan rahasia ke OS Keyring '{key}': {err}"))
        })
    }

    fn delete_secret(&self, key: &str) -> Result<(), CountimoError> {
        let entry = Self::entry(key)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(CountimoError::Unauthorized(format!(
                "gagal menghapus rahasia OS Keyring '{key}': {err}"
            ))),
        }
    }

    fn get_or_create_device_public_key_b64(&self) -> Result<String, CountimoError> {
        let sk = self.load_or_create_signing_key()?;
        Ok(STANDARD.encode(sk.verifying_key().to_bytes()))
    }

    fn sign_challenge(
        &self,
        challenge_id: &str,
        payload_hash_hex: &str,
    ) -> Result<String, CountimoError> {
        let sk = self.load_or_create_signing_key()?;
        let msg = format!("{challenge_id}:{payload_hash_hex}");
        let sig = sk.sign(msg.as_bytes());
        Ok(STANDARD.encode(sig.to_bytes()))
    }
}

pub struct DesktopAgentState {
    pub secrets: Arc<KeyringSecretStore>,
    pub ui_hub: Arc<PendingUiActionHub>,
    pub configs: Mutex<HashMap<String, LlmProviderConfig>>,
    pub active_provider_id: Mutex<String>,
}

impl Default for DesktopAgentState {
    fn default() -> Self {
        let mut configs = HashMap::new();
        configs.insert(
            "open_ai_compat".to_owned(),
            LlmProviderConfig {
                kind: LlmProviderKind::OpenAiCompat,
                base_url: LlmProviderKind::OpenAiCompat.default_base_url().to_owned(),
                model: "gpt-4o-mini".to_owned(),
                key_ref: Some("llm_api_key:open_ai_compat".to_owned()),
            },
        );
        configs.insert(
            "gemini".to_owned(),
            LlmProviderConfig {
                kind: LlmProviderKind::Gemini,
                base_url: LlmProviderKind::Gemini.default_base_url().to_owned(),
                model: "gemini-2.5-flash".to_owned(),
                key_ref: Some("llm_api_key:gemini".to_owned()),
            },
        );
        configs.insert(
            "anthropic".to_owned(),
            LlmProviderConfig {
                kind: LlmProviderKind::Anthropic,
                base_url: LlmProviderKind::Anthropic.default_base_url().to_owned(),
                model: "claude-3-7-sonnet-latest".to_owned(),
                key_ref: Some("llm_api_key:anthropic".to_owned()),
            },
        );
        configs.insert(
            "ollama".to_owned(),
            LlmProviderConfig {
                kind: LlmProviderKind::Ollama,
                base_url: LlmProviderKind::Ollama.default_base_url().to_owned(),
                model: "qwen2.5:7b".to_owned(),
                key_ref: None,
            },
        );

        Self {
            secrets: Arc::new(KeyringSecretStore),
            ui_hub: Arc::new(PendingUiActionHub::new()),
            configs: Mutex::new(configs),
            active_provider_id: Mutex::new("open_ai_compat".to_owned()),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SaveLlmConfigInput {
    pub provider_id: String,
    pub kind: LlmProviderKind,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub set_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskedLlmProviderConfig {
    pub provider_id: String,
    pub kind: LlmProviderKind,
    pub base_url: String,
    pub model: String,
    pub has_api_key: bool,
    pub masked_key_hint: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
pub struct LlmTestResult {
    pub ok: bool,
    pub provider_id: String,
    pub latency_ms: u128,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct AiSendTurnInput {
    pub session_id: String,
    pub prompt: String,
    #[serde(default)]
    pub provider_id: Option<String>,
    #[serde(default)]
    pub server_base_url: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub principal: Option<AuthPrincipal>,
    #[serde(default)]
    pub attachments: Vec<AttachmentInput>,
    #[serde(default)]
    pub history: Vec<LlmMessage>,
}

#[derive(Debug, Clone, Serialize)]
struct EmittedUiActionEvent {
    action_id: String,
    action: UiAction,
}

#[derive(Debug, Deserialize)]
pub struct SubmitUiActionResultInput {
    pub action_id: String,
    pub ok: bool,
    #[serde(default)]
    pub result: Value,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AiConfirmChallengeInput {
    pub challenge: PreparedChallenge,
    pub arguments: Value,
    pub device_id: String,
    #[serde(default)]
    pub pin_or_totp_code: Option<String>,
    pub server_base_url: String,
    pub access_token: String,
}

fn mask_secret_hint(secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.len() >= 8 {
        let suffix = &trimmed[trimmed.len() - 4..];
        format!("••••{suffix}")
    } else {
        "tersimpan di OS Keyring".to_owned()
    }
}

#[tauri::command]
pub fn save_llm_provider_config(
    state: State<'_, DesktopAgentState>,
    input: SaveLlmConfigInput,
) -> Result<MaskedLlmProviderConfig, String> {
    let pid = input.provider_id.trim().to_owned();
    if pid.is_empty() {
        return Err("provider_id tidak boleh kosong".to_owned());
    }
    let key_ref = format!("llm_api_key:{pid}");

    if let Some(ref raw_key) = input.api_key {
        let trimmed = raw_key.trim();
        if !trimmed.is_empty() {
            state
                .secrets
                .set_secret(&key_ref, trimmed)
                .map_err(|e| e.to_string())?;
        }
    }

    let stored_key_ref = if input.kind.requires_api_key() || input.api_key.as_ref().is_some_and(|s| !s.trim().is_empty()) {
        Some(key_ref.clone())
    } else {
        None
    };

    let cfg = LlmProviderConfig {
        kind: input.kind,
        base_url: if input.base_url.trim().is_empty() {
            input.kind.default_base_url().to_owned()
        } else {
            input.base_url.trim().to_owned()
        },
        model: input.model.trim().to_owned(),
        key_ref: stored_key_ref,
    };

    {
        let mut map = state.configs.lock().map_err(|_| "config lock poisoned")?;
        map.insert(pid.clone(), cfg.clone());
    }
    if input.set_active {
        let mut active = state
            .active_provider_id
            .lock()
            .map_err(|_| "active provider lock poisoned")?;
        *active = pid.clone();
    }

    load_llm_provider_config(state, pid)
}

#[tauri::command]
pub fn load_llm_provider_config(
    state: State<'_, DesktopAgentState>,
    provider_id: String,
) -> Result<MaskedLlmProviderConfig, String> {
    let cfg = {
        let map = state.configs.lock().map_err(|_| "config lock poisoned")?;
        map.get(&provider_id)
            .cloned()
            .ok_or_else(|| format!("konfigurasi LLM '{provider_id}' tidak ditemukan"))?
    };
    let is_active = state
        .active_provider_id
        .lock()
        .map(|a| *a == provider_id)
        .unwrap_or(false);

    let secret_opt = if let Some(ref kr) = cfg.key_ref {
        state.secrets.get_zeroizing_secret(kr).ok().flatten()
    } else {
        None
    };
    let masked_key_hint = secret_opt
        .as_deref()
        .map(|s| s.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(mask_secret_hint);

    Ok(MaskedLlmProviderConfig {
        provider_id,
        kind: cfg.kind,
        base_url: cfg.base_url,
        model: cfg.model,
        has_api_key: masked_key_hint.is_some(),
        masked_key_hint,
        is_active,
    })
}

#[tauri::command]
pub async fn test_llm_provider_config(
    state: State<'_, DesktopAgentState>,
    provider_id: String,
) -> Result<LlmTestResult, String> {
    let cfg = {
        let map = state.configs.lock().map_err(|_| "config lock poisoned")?;
        map.get(&provider_id)
            .cloned()
            .ok_or_else(|| format!("konfigurasi LLM '{provider_id}' tidak ditemukan"))?
    };

    let provider =
        HttpLlmProvider::new(cfg, Arc::clone(&state.secrets) as Arc<dyn SecretStore>)
            .map_err(|e| e.to_string())?;
    let started = Instant::now();
    let probe = vec![LlmMessage {
        role: "user".to_owned(),
        content: "Balas satu kata: SIAP".to_owned(),
    }];

    match provider.complete(&probe, &[]).await {
        Ok(resp) => Ok(LlmTestResult {
            ok: true,
            provider_id,
            latency_ms: started.elapsed().as_millis(),
            message: format!("Koneksi berhasil: {}", resp.text.trim()),
        }),
        Err(err) => Ok(LlmTestResult {
            ok: false,
            provider_id,
            latency_ms: started.elapsed().as_millis(),
            message: err.to_string(),
        }),
    }
}

#[tauri::command]
pub async fn ai_send_turn(
    app: AppHandle,
    state: State<'_, DesktopAgentState>,
    request: AiSendTurnInput,
) -> Result<AgentTurnResponse, String> {
    let pid = match request.provider_id {
        Some(p) if !p.trim().is_empty() => p,
        _ => state
            .active_provider_id
            .lock()
            .map_err(|_| "active provider lock poisoned")?
            .clone(),
    };
    let cfg = {
        let map = state.configs.lock().map_err(|_| "config lock poisoned")?;
        map.get(&pid)
            .cloned()
            .ok_or_else(|| format!("konfigurasi LLM '{pid}' tidak ditemukan"))?
    };

    let llm = Arc::new(
        HttpLlmProvider::new(cfg, Arc::clone(&state.secrets) as Arc<dyn SecretStore>)
            .map_err(|e| e.to_string())?,
    );
    let base_url = if request.server_base_url.trim().is_empty() {
        "http://127.0.0.1:8443".to_owned()
    } else {
        request.server_base_url.clone()
    };
    let gateway =
        Arc::new(HttpServerGateway::new(base_url, request.access_token).map_err(|e| e.to_string())?);

    let app_clone = app.clone();
    let ui_bridge = Arc::new(ChannelUiBridge::new(
        Arc::clone(&state.ui_hub),
        Arc::new(move |action_id, action| {
            app_clone
                .emit(
                    "countimo://ai-ui-action",
                    EmittedUiActionEvent { action_id, action },
                )
                .map_err(|e| {
                    CountimoError::ValidationFailed(format!("gagal emit aksi UI ke WebView: {e}"))
                })
        }),
    ));

    let orchestrator =
        AgentOrchestrator::new(llm, gateway, ui_bridge, Arc::clone(&state.secrets));

    orchestrator
        .run_turn(AgentTurnRequest {
            session_id: request.session_id,
            prompt: request.prompt,
            attachments: request.attachments,
            history: request.history,
            principal: request.principal,
            max_iterations: None,
        })
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn ai_submit_ui_action_result(
    state: State<'_, DesktopAgentState>,
    input: SubmitUiActionResultInput,
) -> Result<(), String> {
    state
        .ui_hub
        .resolve(&input.action_id, input.ok, input.result, input.error)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn ai_confirm_challenge(
    state: State<'_, DesktopAgentState>,
    input: AiConfirmChallengeInput,
) -> Result<Value, String> {
    let approval = build_signed_confirmation_approval(
        state.secrets.as_ref(),
        &input.challenge,
        &input.device_id,
        input.pin_or_totp_code,
    )
    .map_err(|e| e.to_string())?;

    let gateway =
        HttpServerGateway::new(input.server_base_url, input.access_token).map_err(|e| e.to_string())?;
    gateway.remember_server_signature(
        &input.challenge.challenge_id,
        &input.challenge.server_signature_b64,
    );

    gateway
        .execute_tool(approval, input.arguments)
        .await
        .map_err(|e| e.to_string())
}
