//! Sub-Milestone 1C slot: Per-desktop AI Agent (`countimo-agent-core`) & LLM Keyring Tauri commands.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use countimo_agent_core::{
    AgentOrchestrator, AgentTurnRequest, AgentTurnResponse, AttachmentInput, ChannelUiBridge,
    HttpLlmProvider, HttpServerGateway, LlmMessage, LlmProvider, LlmProviderConfig, LlmProviderKind,
    PendingUiActionHub, SecretStore, ServerGateway, ThinkingEffort,
    build_signed_confirmation_approval, challenge_signing_message, list_available_llm_models,
    pull_ollama_model,
};
use countimo_types::{AuthPrincipal, CountimoError, PreparedChallenge, UiAction};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter, State};

use super::device_key::{
    DeviceKeyAdapter, DeviceKeyDescriptor, DeviceKeyManager, KeyringDeviceKeyAdapter,
};

const LLM_KEYRING_SERVICE: &str = "id.countimo.desktop.llm_secrets";

/// OS Credential Store (`keyring`) adapter keeping LLM API keys & unified Ed25519 Device Key outside WebView JS.
pub struct KeyringSecretStore {
    device_adapter: Arc<dyn DeviceKeyAdapter>,
    device_profile: Option<String>,
}

impl Default for KeyringSecretStore {
    fn default() -> Self {
        Self {
            device_adapter: Arc::new(KeyringDeviceKeyAdapter),
            device_profile: None,
        }
    }
}

impl KeyringSecretStore {
    pub fn with_device_adapter(
        device_adapter: Arc<dyn DeviceKeyAdapter>,
        device_profile: Option<String>,
    ) -> Self {
        Self {
            device_adapter,
            device_profile,
        }
    }

    fn llm_entry(key: &str) -> Result<keyring::Entry, CountimoError> {
        keyring::Entry::new(LLM_KEYRING_SERVICE, key).map_err(|e| {
            CountimoError::Unauthorized(format!("gagal membuka OS Keyring untuk '{key}': {e}"))
        })
    }

    pub fn device_descriptor(&self) -> Result<DeviceKeyDescriptor, CountimoError> {
        DeviceKeyManager::new(Arc::clone(&self.device_adapter))
            .get_or_create_descriptor(self.device_profile.as_deref())
            .map_err(CountimoError::Unauthorized)
    }
}

impl SecretStore for KeyringSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, CountimoError> {
        let entry = Self::llm_entry(key)?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(CountimoError::Unauthorized(format!(
                "gagal membaca rahasia OS Keyring '{key}': {err}"
            ))),
        }
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), CountimoError> {
        let entry = Self::llm_entry(key)?;
        entry.set_password(value).map_err(|err| {
            CountimoError::Unauthorized(format!("gagal menyimpan rahasia ke OS Keyring '{key}': {err}"))
        })
    }

    fn delete_secret(&self, key: &str) -> Result<(), CountimoError> {
        let entry = Self::llm_entry(key)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(CountimoError::Unauthorized(format!(
                "gagal menghapus rahasia OS Keyring '{key}': {err}"
            ))),
        }
    }

    fn get_or_create_device_public_key_b64(&self) -> Result<String, CountimoError> {
        Ok(self.device_descriptor()?.public_key_ed25519_b64)
    }

    fn sign_challenge(
        &self,
        challenge_id: &str,
        payload_hash_hex: &str,
    ) -> Result<String, CountimoError> {
        let msg = challenge_signing_message(challenge_id, payload_hash_hex);
        let signed = DeviceKeyManager::new(Arc::clone(&self.device_adapter))
            .sign_bytes(self.device_profile.as_deref(), &msg)
            .map_err(CountimoError::Unauthorized)?;
        Ok(signed.signature_b64)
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
                thinking_effort: None,
            },
        );
        configs.insert(
            "gemini".to_owned(),
            LlmProviderConfig {
                kind: LlmProviderKind::Gemini,
                base_url: LlmProviderKind::Gemini.default_base_url().to_owned(),
                model: "gemini-2.5-flash".to_owned(),
                key_ref: Some("llm_api_key:gemini".to_owned()),
                thinking_effort: None,
            },
        );
        configs.insert(
            "anthropic".to_owned(),
            LlmProviderConfig {
                kind: LlmProviderKind::Anthropic,
                base_url: LlmProviderKind::Anthropic.default_base_url().to_owned(),
                model: "claude-3-7-sonnet-latest".to_owned(),
                key_ref: Some("llm_api_key:anthropic".to_owned()),
                thinking_effort: None,
            },
        );
        configs.insert(
            "ollama".to_owned(),
            LlmProviderConfig {
                kind: LlmProviderKind::Ollama,
                base_url: LlmProviderKind::Ollama.default_base_url().to_owned(),
                model: "qwen2.5:7b".to_owned(),
                key_ref: None,
                thinking_effort: None,
            },
        );

        Self {
            secrets: Arc::new(KeyringSecretStore::default()),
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

#[derive(Debug, Deserialize)]
pub struct ScanLlmModelsInput {
    pub kind: LlmProviderKind,
    pub base_url: String,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub provider_id: Option<String>,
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
    pub model_override: Option<String>,
    #[serde(default)]
    pub thinking_effort: Option<ThinkingEffort>,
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

fn apply_llm_turn_overrides(
    cfg: &mut LlmProviderConfig,
    model_override: Option<String>,
    thinking_effort: Option<ThinkingEffort>,
) {
    if let Some(model) = model_override
        .as_deref()
        .map(str::trim)
        .filter(|model| !model.is_empty())
    {
        cfg.model = model.to_owned();
    }
    if thinking_effort.is_some() {
        cfg.thinking_effort = thinking_effort;
    }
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
    #[serde(default)]
    pub profile: Option<String>,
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
        thinking_effort: None,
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

fn masked_config_from_state(
    state: &DesktopAgentState,
    provider_id: String,
    cfg: &LlmProviderConfig,
    is_active: bool,
) -> MaskedLlmProviderConfig {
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

    MaskedLlmProviderConfig {
        provider_id,
        kind: cfg.kind,
        base_url: cfg.base_url.clone(),
        model: cfg.model.clone(),
        has_api_key: masked_key_hint.is_some(),
        masked_key_hint,
        is_active,
    }
}

#[tauri::command]
pub fn list_llm_provider_configs(
    state: State<'_, DesktopAgentState>,
) -> Result<Vec<MaskedLlmProviderConfig>, String> {
    let mut entries: Vec<(String, LlmProviderConfig)> = {
        let map = state.configs.lock().map_err(|_| "config lock poisoned")?;
        map.iter()
            .map(|(pid, cfg)| (pid.clone(), cfg.clone()))
            .collect()
    };
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let active_id = state
        .active_provider_id
        .lock()
        .map(|a| a.clone())
        .unwrap_or_default();

    Ok(entries
        .into_iter()
        .map(|(provider_id, cfg)| {
            let is_active = provider_id == active_id;
            masked_config_from_state(&state, provider_id, &cfg, is_active)
        })
        .collect())
}

#[tauri::command]
pub async fn scan_llm_models(
    state: State<'_, DesktopAgentState>,
    input: ScanLlmModelsInput,
) -> Result<Vec<String>, String> {
    let inline_key = input
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .map(|key| zeroize::Zeroizing::new(key.to_owned()));
    let api_key = if let Some(key) = inline_key {
        Some(key)
    } else if let Some(ref pid) = input.provider_id {
        let pid = pid.trim();
        if pid.is_empty() {
            None
        } else {
            let key_ref = format!("llm_api_key:{pid}");
            state
                .secrets
                .get_zeroizing_secret(&key_ref)
                .ok()
                .flatten()
                .filter(|secret| !secret.trim().is_empty())
        }
    } else {
        None
    };

    list_available_llm_models(
        input.kind,
        &input.base_url,
        api_key.as_deref().map(|secret| secret.as_str()),
    )
    .await
    .map_err(|e| e.to_string())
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

    Ok(masked_config_from_state(&state, provider_id, &cfg, is_active))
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
    let mut cfg = {
        let map = state.configs.lock().map_err(|_| "config lock poisoned")?;
        map.get(&pid)
            .cloned()
            .ok_or_else(|| format!("konfigurasi LLM '{pid}' tidak ditemukan"))?
    };
    apply_llm_turn_overrides(&mut cfg, request.model_override, request.thinking_effort);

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
            skill_summaries: Vec::new(),
            approved_memories: Vec::new(),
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
    let approval = if let Some(ref prof) = input.profile {
        let scoped = KeyringSecretStore::with_device_adapter(
            Arc::new(KeyringDeviceKeyAdapter),
            Some(prof.clone()),
        );
        build_signed_confirmation_approval(
            &scoped,
            &input.challenge,
            &input.device_id,
            input.pin_or_totp_code,
        )
    } else {
        build_signed_confirmation_approval(
            state.secrets.as_ref(),
            &input.challenge,
            &input.device_id,
            input.pin_or_totp_code,
        )
    }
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

// ---------------------------------------------------------------------------
// Local Hardware Scanner, Auto-Install & Ranked Ollama Model Recommendations
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct OllamaModelRecommendation {
    pub model: String,
    pub label: String,
    pub tier: String,
    pub est_ram_gb: f32,
    pub intelligence_score: u8,
    pub installed: bool,
    pub reason: String,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalHardwareScanResult {
    pub total_ram_gb: f32,
    pub available_ram_gb: f32,
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub gpu_name: Option<String>,
    pub vram_gb: Option<f32>,
    pub ollama_installed: bool,
    pub ollama_running: bool,
    pub installed_models: Vec<String>,
    pub stability_warning: String,
    pub recommendations: Vec<OllamaModelRecommendation>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OllamaInstallResult {
    pub ok: bool,
    pub installed: bool,
    pub running: bool,
    pub message: String,
    pub manual_command: Option<String>,
}

fn detect_ram_gb() -> (f32, f32) {
    #[cfg(target_os = "linux")]
    {
        if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
            let mut total_kb = 0_f64;
            let mut avail_kb = 0_f64;
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("MemTotal:") {
                    total_kb = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0.0);
                } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                    avail_kb = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0.0);
                }
            }
            if total_kb > 0.0 {
                let total = (total_kb / 1_048_576.0) as f32;
                let avail = if avail_kb > 0.0 {
                    (avail_kb / 1_048_576.0) as f32
                } else {
                    total * 0.55
                };
                return ((total * 10.0).round() / 10.0, (avail * 10.0).round() / 10.0);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            && let Ok(text) = String::from_utf8(out.stdout)
            && let Ok(bytes) = text.trim().parse::<f64>()
        {
            let total = (bytes / 1_073_741_824.0) as f32;
            return ((total * 10.0).round() / 10.0, (total * 6.0).round() / 10.0);
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "$os=Get-CimInstance Win32_OperatingSystem; Write-Output ($os.TotalVisibleMemorySize.ToString()+' '+$os.FreePhysicalMemory.ToString())",
            ])
            .output()
            && let Ok(text) = String::from_utf8(out.stdout)
        {
            let mut parts = text.split_whitespace();
            let total_kb: f64 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let free_kb: f64 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
            if total_kb > 0.0 {
                let total = (total_kb / 1_048_576.0) as f32;
                let avail = (free_kb / 1_048_576.0) as f32;
                return ((total * 10.0).round() / 10.0, (avail * 10.0).round() / 10.0);
            }
        }
    }
    (8.0, 4.5)
}

fn detect_cpu_info() -> (String, usize) {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    #[cfg(target_os = "linux")]
    {
        if let Ok(content) = std::fs::read_to_string("/proc/cpuinfo") {
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("model name")
                    && let Some((_, name)) = rest.split_once(':')
                {
                    let trimmed = name.trim();
                    if !trimmed.is_empty() {
                        return (trimmed.to_owned(), cores);
                    }
                }
            }
        }
    }
    (format!("CPU {cores} core"), cores)
}

fn detect_gpu_info() -> (Option<String>, Option<f32>) {
    if let Ok(out) = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
        && out.status.success()
        && let Ok(text) = String::from_utf8(out.stdout)
        && let Some(first_line) = text.lines().next()
        && let Some((name, mem_mb)) = first_line.split_once(',')
        && let Ok(mb) = mem_mb.trim().parse::<f32>()
    {
        let gb = (mb / 1024.0 * 10.0).round() / 10.0;
        return (Some(name.trim().to_owned()), Some(gb));
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let path = entry.path().join("device/mem_info_vram_total");
                if let Ok(raw) = std::fs::read_to_string(&path)
                    && let Ok(bytes) = raw.trim().parse::<f64>()
                    && bytes > 1_000_000_000.0
                {
                    let gb = (bytes / 1_073_741_824.0 * 10.0).round() as f32 / 10.0;
                    return (Some("GPU AMD/DRM".to_owned()), Some(gb));
                }
            }
        }
    }
    (None, None)
}

fn is_ollama_binary_installed() -> bool {
    let check = if cfg!(target_os = "windows") {
        std::process::Command::new("where").arg("ollama").output()
    } else {
        std::process::Command::new("which").arg("ollama").output()
    };
    check.map(|o| o.status.success()).unwrap_or(false)
}

fn rank_ollama_models(
    total_ram_gb: f32,
    available_ram_gb: f32,
    vram_gb: Option<f32>,
    installed_models: &[String],
) -> Vec<OllamaModelRecommendation> {
    struct Candidate {
        model: &'static str,
        est_ram_gb: f32,
        intelligence: u8,
        note: &'static str,
    }
    const CATALOG: &[Candidate] = &[
        Candidate {
            model: "qwen2.5:14b",
            est_ram_gb: 10.5,
            intelligence: 94,
            note: "Sangat kuat untuk analisa akuntansi, pajak & bahasa Indonesia.",
        },
        Candidate {
            model: "deepseek-r1:14b",
            est_ram_gb: 10.5,
            intelligence: 92,
            note: "Unggul untuk penalaran bertahap & audit jurnal.",
        },
        Candidate {
            model: "qwen2.5:7b",
            est_ram_gb: 5.5,
            intelligence: 84,
            note: "Seimbang antara kecerdasan, bahasa Indonesia & kecepatan.",
        },
        Candidate {
            model: "llama3.1:8b",
            est_ram_gb: 5.8,
            intelligence: 82,
            note: "Stabil untuk instruksi umum & ringkasan dokumen.",
        },
        Candidate {
            model: "deepseek-r1:7b",
            est_ram_gb: 5.5,
            intelligence: 80,
            note: "Baik untuk logika hitungan dengan ukuran menengah.",
        },
        Candidate {
            model: "phi3.5:3.8b",
            est_ram_gb: 3.0,
            intelligence: 70,
            note: "Hemat RAM dan responsif di laptop standar.",
        },
        Candidate {
            model: "qwen2.5:3b",
            est_ram_gb: 2.5,
            intelligence: 68,
            note: "Cepat di CPU & cocok untuk RAM 8 GB.",
        },
        Candidate {
            model: "llama3.2:3b",
            est_ram_gb: 2.5,
            intelligence: 65,
            note: "Ringan untuk tanya jawab & draf singkat.",
        },
        Candidate {
            model: "qwen2.5:1.5b",
            est_ram_gb: 1.4,
            intelligence: 52,
            note: "Paling ringan untuk PC RAM terbatas (4–6 GB).",
        },
    ];

    let installed_lc: Vec<String> = installed_models
        .iter()
        .map(|m| m.trim().to_ascii_lowercase())
        .collect();
    let safe_ram = (total_ram_gb - 3.5).max(1.5);
    let effective_budget = match vram_gb {
        Some(v) if v >= 4.0 => (v * 0.9).max(safe_ram * 0.85),
        _ => safe_ram,
    };

    let mut fitting: Vec<&Candidate> = CATALOG
        .iter()
        .filter(|c| c.est_ram_gb <= effective_budget)
        .collect();
    fitting.sort_by(|a, b| {
        b.intelligence
            .cmp(&a.intelligence)
            .then_with(|| a.est_ram_gb.total_cmp(&b.est_ram_gb))
    });

    let mut heavy: Vec<&Candidate> = CATALOG
        .iter()
        .filter(|c| c.est_ram_gb > effective_budget)
        .collect();
    heavy.sort_by(|a, b| a.est_ram_gb.total_cmp(&b.est_ram_gb));

    let mut picked: Vec<&Candidate> = fitting.into_iter().take(4).collect();
    if let Some(first_heavy) = heavy.first()
        && picked.len() < 5
    {
        picked.push(first_heavy);
    }
    if picked.is_empty() {
        picked.extend(CATALOG.iter().rev().take(3));
    }

    picked
        .into_iter()
        .take(5)
        .enumerate()
        .map(|(idx, c)| {
            let fits_tight = c.est_ram_gb <= effective_budget;
            let fits_smoothly = c.est_ram_gb <= effective_budget * 0.82;
            let ram_tight = c.est_ram_gb > (available_ram_gb - 1.5).max(1.0);
            let model_lc = c.model.to_ascii_lowercase();
            let installed = installed_lc
                .iter()
                .any(|m| m == &model_lc || m == &format!("{model_lc}:latest"));

            let (tier, label) = if !fits_tight {
                ("kurang_baik", "Kurang Baik")
            } else if idx == 0 && fits_smoothly {
                ("terbaik", "Terbaik")
            } else if fits_smoothly && idx <= 2 && c.intelligence >= 68 {
                ("menengah", "Menengah")
            } else {
                ("cukup", "Cukup")
            };

            let warning = if !fits_tight {
                Some(format!(
                    "Membutuhkan ~{} GB; berisiko stuttering/crash di perangkat ini.",
                    c.est_ram_gb
                ))
            } else if ram_tight {
                Some(format!(
                    "RAM tersedia saat ini ({available_ram_gb:.1} GB) cukup sempit. Tutup tab browser / aplikasi berat dulu."
                ))
            } else {
                None
            };

            OllamaModelRecommendation {
                model: c.model.to_owned(),
                label: label.to_owned(),
                tier: tier.to_owned(),
                est_ram_gb: c.est_ram_gb,
                intelligence_score: c.intelligence,
                installed,
                reason: c.note.to_owned(),
                warning,
            }
        })
        .collect()
}

#[tauri::command]
pub async fn scan_local_hardware_for_ollama(
    base_url: Option<String>,
) -> Result<LocalHardwareScanResult, String> {
    let url = base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("http://127.0.0.1:11434")
        .to_owned();
    let (total_ram_gb, available_ram_gb) = detect_ram_gb();
    let (cpu_name, cpu_cores) = detect_cpu_info();
    let (gpu_name, vram_gb) = detect_gpu_info();
    let ollama_installed = is_ollama_binary_installed();

    let (ollama_running, installed_models) =
        match list_available_llm_models(LlmProviderKind::Ollama, &url, None).await {
            Ok(models) => (true, models),
            Err(_) => (false, Vec::new()),
        };

    let recommendations =
        rank_ollama_models(total_ram_gb, available_ram_gb, vram_gb, &installed_models);

    Ok(LocalHardwareScanResult {
        total_ram_gb,
        available_ram_gb,
        cpu_name,
        cpu_cores,
        gpu_name,
        vram_gb,
        ollama_installed: ollama_installed || ollama_running,
        ollama_running,
        installed_models,
        stability_warning: "Model AI lokal memakai RAM/VRAM besar. Kurangi aplikasi berat dan terlalu banyak tab browser saat AI lokal aktif untuk mencegah stuttering atau crash (Out-of-Memory).".to_owned(),
        recommendations,
    })
}

#[tauri::command]
pub async fn install_and_connect_ollama(
    state: State<'_, DesktopAgentState>,
    base_url: Option<String>,
) -> Result<OllamaInstallResult, String> {
    let url = base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("http://127.0.0.1:11434")
        .to_owned();
    let mut installed = is_ollama_binary_installed();

    let manual_cmd = if cfg!(target_os = "windows") {
        "winget install --id Ollama.Ollama -e"
    } else if cfg!(target_os = "macos") {
        "brew install ollama"
    } else {
        "curl -fsSL https://ollama.com/install.sh | sh"
    };

    if !installed {
        let status = if cfg!(target_os = "windows") {
            std::process::Command::new("winget")
                .args([
                    "install",
                    "--id",
                    "Ollama.Ollama",
                    "-e",
                    "--accept-package-agreements",
                    "--accept-source-agreements",
                ])
                .status()
        } else if cfg!(target_os = "macos") {
            std::process::Command::new("brew")
                .args(["install", "ollama"])
                .status()
        } else {
            std::process::Command::new("sh")
                .args(["-c", "curl -fsSL https://ollama.com/install.sh | sh"])
                .status()
        };
        match status {
            Ok(s) if s.success() => installed = true,
            _ => {
                return Ok(OllamaInstallResult {
                    ok: false,
                    installed: false,
                    running: false,
                    message: "Instalasi otomatis memerlukan izin administrator/internet. Jalankan perintah berikut di terminal Anda lalu klik Scan Hardware lagi.".to_owned(),
                    manual_command: Some(manual_cmd.to_owned()),
                });
            }
        }
    }

    // Try launching `ollama serve` if not responding yet
    let mut running = list_available_llm_models(LlmProviderKind::Ollama, &url, None)
        .await
        .is_ok();
    if installed && !running {
        let _ = std::process::Command::new("ollama")
            .arg("serve")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        std::thread::sleep(std::time::Duration::from_secs(2));
        running = list_available_llm_models(LlmProviderKind::Ollama, &url, None)
            .await
            .is_ok();
    }

    // Auto-connect Ollama provider in Nomia state
    if let Ok(mut map) = state.configs.lock() {
        map.insert(
            "ollama".to_owned(),
            LlmProviderConfig {
                kind: LlmProviderKind::Ollama,
                base_url: url,
                model: "qwen2.5:7b".to_owned(),
                key_ref: None,
                thinking_effort: None,
            },
        );
    }
    if let Ok(mut active) = state.active_provider_id.lock() {
        *active = "ollama".to_owned();
    }

    Ok(OllamaInstallResult {
        ok: installed,
        installed,
        running,
        message: if running {
            "Ollama berhasil terpasang, berjalan, dan otomatis terhubung ke Nomia!".to_owned()
        } else {
            "Ollama sudah terpasang dan terhubung. Jalankan `ollama serve` atau buka aplikasi Ollama lalu tarik model rekomendasi.".to_owned()
        },
        manual_command: None,
    })
}

#[tauri::command]
pub async fn pull_and_use_ollama_model(
    state: State<'_, DesktopAgentState>,
    base_url: String,
    model: String,
) -> Result<MaskedLlmProviderConfig, String> {
    pull_ollama_model(&base_url, &model)
        .await
        .map_err(|e| e.to_string())?;
    let trimmed_url = if base_url.trim().is_empty() {
        "http://127.0.0.1:11434".to_owned()
    } else {
        base_url.trim().to_owned()
    };
    let cfg = LlmProviderConfig {
        kind: LlmProviderKind::Ollama,
        base_url: trimmed_url,
        model: model.trim().to_owned(),
        key_ref: None,
        thinking_effort: None,
    };
    state
        .configs
        .lock()
        .map_err(|_| "config lock poisoned")?
        .insert("ollama".to_owned(), cfg);
    *state
        .active_provider_id
        .lock()
        .map_err(|_| "active provider lock poisoned")? = "ollama".to_owned();
    load_llm_provider_config(state, "ollama".to_owned())
}

#[cfg(test)]
mod tests {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD as B64_STD;
    use countimo_agent_core::verify_ed25519_b64;
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};

    use super::*;
    use crate::commands::device_key::InMemoryDeviceKeyAdapter;

    #[test]
    fn ai_send_turn_input_accepts_optional_model_and_thinking_overrides() {
        let req: AiSendTurnInput = serde_json::from_value(serde_json::json!({
            "session_id": "sess-1",
            "prompt": "Halo",
            "model_override": "deepseek-reasoner",
            "thinking_effort": "xhigh"
        }))
        .unwrap();
        assert_eq!(req.model_override.as_deref(), Some("deepseek-reasoner"));
        assert_eq!(req.thinking_effort, Some(ThinkingEffort::Xhigh));

        let legacy: AiSendTurnInput = serde_json::from_value(serde_json::json!({
            "session_id": "sess-1",
            "prompt": "Halo"
        }))
        .unwrap();
        assert_eq!(legacy.model_override, None);
        assert_eq!(legacy.thinking_effort, None);
    }

    #[test]
    fn llm_turn_overrides_apply_non_empty_model_and_thinking_effort() {
        let mut cfg = LlmProviderConfig {
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://api.example.com/v1".to_owned(),
            model: "gpt-4o-mini".to_owned(),
            key_ref: None,
            thinking_effort: None,
        };
        apply_llm_turn_overrides(
            &mut cfg,
            Some("  deepseek-reasoner  ".to_owned()),
            Some(ThinkingEffort::High),
        );
        assert_eq!(cfg.model, "deepseek-reasoner");
        assert_eq!(cfg.thinking_effort, Some(ThinkingEffort::High));

        apply_llm_turn_overrides(&mut cfg, Some("   ".to_owned()), None);
        assert_eq!(cfg.model, "deepseek-reasoner");
        assert_eq!(cfg.thinking_effort, Some(ThinkingEffort::High));
    }

    #[test]
    fn device_key_and_agent_signer_share_identical_ed25519_keypair_and_device_id() {
        let shared_adapter = Arc::new(InMemoryDeviceKeyAdapter::default());
        let login_mgr = DeviceKeyManager::new(Arc::clone(&shared_adapter));
        let agent_secrets = KeyringSecretStore::with_device_adapter(
            Arc::clone(&shared_adapter) as Arc<dyn DeviceKeyAdapter>,
            None,
        );

        let login_desc = login_mgr.get_or_create_descriptor(None).unwrap();
        let agent_pk_b64 = agent_secrets.get_or_create_device_public_key_b64().unwrap();
        let agent_desc = agent_secrets.device_descriptor().unwrap();

        assert_eq!(login_desc.device_id, agent_desc.device_id);
        assert_eq!(login_desc.public_key_ed25519_b64, agent_pk_b64);
        assert_eq!(login_desc.fingerprint_sha256, agent_desc.fingerprint_sha256);

        // Both login signature and AI confirmation signature verify under the exact same Ed25519 VerifyingKey
        let login_sig = login_mgr
            .sign_challenge(None, "countimo-login:budi:dev")
            .unwrap();
        let ai_sig_b64 = agent_secrets
            .sign_challenge("chg-123", "deadbeef")
            .unwrap();

        let pk_bytes: [u8; 32] = B64_STD
            .decode(&login_desc.public_key_ed25519_b64)
            .unwrap()
            .try_into()
            .unwrap();
        let vk = VerifyingKey::from_bytes(&pk_bytes).unwrap();

        let login_sig_bytes: [u8; 64] = B64_STD
            .decode(&login_sig.signature_b64)
            .unwrap()
            .try_into()
            .unwrap();
        vk.verify(
            b"countimo-login:budi:dev",
            &Signature::from_bytes(&login_sig_bytes),
        )
        .unwrap();

        let ai_msg = challenge_signing_message("chg-123", "deadbeef");
        verify_ed25519_b64(&agent_pk_b64, &ai_msg, &ai_sig_b64).unwrap();

        // Scoped profile ("server") stays isolated yet consistent across both modules
        let srv_desc = login_mgr.get_or_create_descriptor(Some("server")).unwrap();
        let srv_secrets = KeyringSecretStore::with_device_adapter(
            Arc::clone(&shared_adapter) as Arc<dyn DeviceKeyAdapter>,
            Some("server".to_owned()),
        );
        assert_ne!(srv_desc.device_id, login_desc.device_id);
        assert_eq!(
            srv_desc.public_key_ed25519_b64,
            srv_secrets.get_or_create_device_public_key_b64().unwrap()
        );
        let srv_ai_sig = srv_secrets.sign_challenge("chg-srv", "cafebabe").unwrap();
        verify_ed25519_b64(
            &srv_desc.public_key_ed25519_b64,
            &challenge_signing_message("chg-srv", "cafebabe"),
            &srv_ai_sig,
        )
        .unwrap();
    }
}
