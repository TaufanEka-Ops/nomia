use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use countimo_types::{CountimoError, ReviewHighlight, UiAction, UiSubmitKind};
use serde_json::{Map, Value};
use tokio::sync::oneshot;
use uuid::Uuid;

use crate::domain_provider::BoxFuture;

pub const REDACTED_VALUE: &str = "[REDACTED]";

const FORBIDDEN_DIALOG_TARGETS: &[&str] = &[
    "ai_confirmation_dialog",
    "aiconfirmationdialog",
    "confirmation_dialog",
    "confirmation-dialog",
    "confirm_dialog",
    "__confirmation_dialog",
];

fn contains_forbidden_dialog_target(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    FORBIDDEN_DIALOG_TARGETS
        .iter()
        .any(|needle| lower.contains(needle))
}

fn is_password_like_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "password"
            | "pwd"
            | "new_password"
            | "old_password"
            | "confirm_password"
            | "api_key"
            | "apikey"
            | "secret"
            | "secret_key"
            | "totp_secret"
            | "pin"
            | "pin_code"
    ) || lower.ends_with("_password")
        || lower.ends_with("_secret")
        || lower.ends_with("_api_key")
}

/// Validates that a `UiAction` stays within the sandboxed app DOM and never targets `AiConfirmationDialog`.
pub fn validate_ui_action_isolation(action: &UiAction) -> Result<(), CountimoError> {
    if action.requires_confirmation() {
        return Err(CountimoError::Forbidden(
            "aksi simpan/submit UI wajib melalui /api/v1/ai/tools/prepare".to_owned(),
        ));
    }

    match action {
        UiAction::BacaLayarAktif => Ok(()),
        UiAction::NavigasiMenu { rute } => {
            if contains_forbidden_dialog_target(rute) || rute.trim().starts_with("http") {
                return Err(CountimoError::Forbidden(
                    "rute navigasi UI Bridge diblokir (di luar sandbox atau menyasar dialog konfirmasi)"
                        .to_owned(),
                ));
            }
            Ok(())
        }
        UiAction::BukaFormulirBaru { doctype } => {
            if contains_forbidden_dialog_target(doctype) {
                return Err(CountimoError::Forbidden(
                    "AiConfirmationDialog terisolasi dan tidak dapat dibuka lewat UI Bridge"
                        .to_owned(),
                ));
            }
            Ok(())
        }
        UiAction::IsiFieldFormulir { peta_field } => {
            for key in peta_field.keys() {
                if contains_forbidden_dialog_target(key) {
                    return Err(CountimoError::Forbidden(
                        "AiConfirmationDialog terisolasi dari ui.isi_field_formulir".to_owned(),
                    ));
                }
            }
            Ok(())
        }
        UiAction::IsiBarisTabelAnak { tabel, .. } => {
            if contains_forbidden_dialog_target(tabel) {
                return Err(CountimoError::Forbidden(
                    "AiConfirmationDialog terisolasi dari ui.isi_baris_tabel_anak".to_owned(),
                ));
            }
            Ok(())
        }
        UiAction::SorotFieldButuhReview { fields } => {
            for item in fields {
                if contains_forbidden_dialog_target(&item.fieldname) {
                    return Err(CountimoError::Forbidden(
                        "AiConfirmationDialog terisolasi dari ui.sorot_field_butuh_review"
                            .to_owned(),
                    ));
                }
            }
            Ok(())
        }
        UiAction::TerapkanFilterDaftar { filters } => {
            for key in filters.keys() {
                if contains_forbidden_dialog_target(key) {
                    return Err(CountimoError::Forbidden(
                        "AiConfirmationDialog terisolasi dari ui.terapkan_filter_daftar".to_owned(),
                    ));
                }
            }
            Ok(())
        }
        UiAction::SimpanAtauSubmit { .. } => unreachable!("handled above"),
    }
}

/// Redacts all `Password` fields inside a screen snapshot to `"[REDACTED]"`.
pub fn redact_screen_snapshot(snapshot: Value) -> Value {
    let mut explicit_password_fields = HashSet::new();
    if let Some(arr) = snapshot.get("password_fields").and_then(Value::as_array) {
        for item in arr {
            if let Some(name) = item.as_str() {
                explicit_password_fields.insert(name.to_owned());
            }
        }
    }
    redact_value_recursive(snapshot, &explicit_password_fields)
}

fn redact_value_recursive(val: Value, explicit_password_fields: &HashSet<String>) -> Value {
    match val {
        Value::Object(map) => {
            let is_password_descriptor = map
                .get("fieldtype")
                .and_then(Value::as_str)
                .is_some_and(|ft| ft.eq_ignore_ascii_case("Password"));
            let mut out = Map::new();
            for (k, v) in map {
                if (is_password_descriptor && k == "value")
                    || explicit_password_fields.contains(&k)
                    || is_password_like_key(&k)
                {
                    out.insert(k, Value::String(REDACTED_VALUE.to_owned()));
                } else {
                    out.insert(k, redact_value_recursive(v, explicit_password_fields));
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|item| redact_value_recursive(item, explicit_password_fields))
                .collect(),
        ),
        other => other,
    }
}

/// Parses a `ui.*` tool call name and JSON arguments into the strict 8-variant `UiAction` enum.
pub fn parse_ui_action_call(name: &str, args: &Value) -> Result<UiAction, CountimoError> {
    match name {
        "ui.baca_layar_aktif" | "frappe/read_screen" => Ok(UiAction::BacaLayarAktif),
        "ui.navigasi_menu" => {
            let rute = args.get("rute").and_then(Value::as_str).ok_or_else(|| {
                CountimoError::ValidationFailed("parameter 'rute' wajib diisi".to_owned())
            })?;
            Ok(UiAction::NavigasiMenu {
                rute: rute.to_owned(),
            })
        }
        "ui.buka_formulir_baru" => {
            let doctype = args.get("doctype").and_then(Value::as_str).ok_or_else(|| {
                CountimoError::ValidationFailed("parameter 'doctype' wajib diisi".to_owned())
            })?;
            Ok(UiAction::BukaFormulirBaru {
                doctype: doctype.to_owned(),
            })
        }
        "ui.isi_field_formulir" => {
            let obj = args
                .get("peta_field")
                .and_then(Value::as_object)
                .ok_or_else(|| {
                    CountimoError::ValidationFailed(
                        "parameter 'peta_field' wajib berupa objek".to_owned(),
                    )
                })?;
            let peta_field: BTreeMap<String, Value> =
                obj.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            Ok(UiAction::IsiFieldFormulir { peta_field })
        }
        "ui.isi_baris_tabel_anak" => {
            let tabel = args.get("tabel").and_then(Value::as_str).ok_or_else(|| {
                CountimoError::ValidationFailed("parameter 'tabel' wajib diisi".to_owned())
            })?;
            let rows_val = args.get("baris").and_then(Value::as_array).ok_or_else(|| {
                CountimoError::ValidationFailed("parameter 'baris' wajib berupa array".to_owned())
            })?;
            let mut baris = Vec::with_capacity(rows_val.len());
            for row in rows_val {
                let map = row.as_object().ok_or_else(|| {
                    CountimoError::ValidationFailed(
                        "setiap elemen 'baris' harus berupa objek".to_owned(),
                    )
                })?;
                baris.push(map.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
            }
            Ok(UiAction::IsiBarisTabelAnak {
                tabel: tabel.to_owned(),
                baris,
            })
        }
        "ui.sorot_field_butuh_review" => {
            let fields_val = args.get("fields").cloned().ok_or_else(|| {
                CountimoError::ValidationFailed("parameter 'fields' wajib diisi".to_owned())
            })?;
            let fields: Vec<ReviewHighlight> = serde_json::from_value(fields_val).map_err(|e| {
                CountimoError::ValidationFailed(format!(
                    "format 'fields' sorot review tidak valid: {e}"
                ))
            })?;
            Ok(UiAction::SorotFieldButuhReview { fields })
        }
        "ui.terapkan_filter_daftar" => {
            let obj = args
                .get("filters")
                .and_then(Value::as_object)
                .ok_or_else(|| {
                    CountimoError::ValidationFailed(
                        "parameter 'filters' wajib berupa objek".to_owned(),
                    )
                })?;
            let filters: BTreeMap<String, Value> =
                obj.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            Ok(UiAction::TerapkanFilterDaftar { filters })
        }
        "ui.simpan_draf" => {
            let doctype = args.get("doctype").and_then(Value::as_str).ok_or_else(|| {
                CountimoError::ValidationFailed("parameter 'doctype' wajib diisi".to_owned())
            })?;
            let doc_name = args
                .get("doc_name")
                .and_then(Value::as_str)
                .map(str::to_owned);
            Ok(UiAction::SimpanAtauSubmit {
                kind: UiSubmitKind::SimpanDraf,
                doctype: doctype.to_owned(),
                doc_name,
            })
        }
        "ui.jalankan_submit" => {
            let doctype = args.get("doctype").and_then(Value::as_str).ok_or_else(|| {
                CountimoError::ValidationFailed("parameter 'doctype' wajib diisi".to_owned())
            })?;
            let doc_name = args
                .get("doc_name")
                .and_then(Value::as_str)
                .map(str::to_owned);
            Ok(UiAction::SimpanAtauSubmit {
                kind: UiSubmitKind::JalankanSubmit,
                doctype: doctype.to_owned(),
                doc_name,
            })
        }
        "ui.simpan_atau_submit" => {
            let params = args.get("params").unwrap_or(args);
            let kind: UiSubmitKind =
                serde_json::from_value(params.get("kind").cloned().unwrap_or(Value::Null))
                    .map_err(|e| {
                        CountimoError::ValidationFailed(format!(
                            "kind simpan/submit tidak valid: {e}"
                        ))
                    })?;
            let doctype = params
                .get("doctype")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    CountimoError::ValidationFailed("parameter 'doctype' wajib diisi".to_owned())
                })?;
            let doc_name = params
                .get("doc_name")
                .and_then(Value::as_str)
                .map(str::to_owned);
            Ok(UiAction::SimpanAtauSubmit {
                kind,
                doctype: doctype.to_owned(),
                doc_name,
            })
        }
        other => Err(CountimoError::Forbidden(format!(
            "aksi UI '{other}' tidak termasuk 8 primitif allowlist"
        ))),
    }
}

/// Sandboxed UI bridge seam (`InMemoryUiBridge` in Rust tests, Tauri WebView IPC in desktop).
pub trait UiBridge: Send + Sync {
    fn dispatch_ui_action(&self, action: UiAction) -> BoxFuture<'_, Value>;
}

#[derive(Debug, Default)]
pub struct InMemoryUiBridge {
    pub actions: Mutex<Vec<UiAction>>,
    pub screen_snapshot: Mutex<Value>,
}

impl InMemoryUiBridge {
    pub fn with_screen_snapshot(snapshot: Value) -> Self {
        Self {
            actions: Mutex::new(Vec::new()),
            screen_snapshot: Mutex::new(snapshot),
        }
    }
}

impl UiBridge for InMemoryUiBridge {
    fn dispatch_ui_action(&self, action: UiAction) -> BoxFuture<'_, Value> {
        Box::pin(async move {
            validate_ui_action_isolation(&action)?;
            let mut log = self.actions.lock().map_err(|_| {
                CountimoError::ValidationFailed("ui bridge lock poisoned".to_owned())
            })?;
            log.push(action.clone());
            if matches!(action, UiAction::BacaLayarAktif) {
                let snap = self.screen_snapshot.lock().map_err(|_| {
                    CountimoError::ValidationFailed("snapshot lock poisoned".to_owned())
                })?;
                return Ok(redact_screen_snapshot(snap.clone()));
            }
            Ok(serde_json::json!({ "ok": true, "action": action.action_name() }))
        })
    }
}

pub type UiActionEmitter = Arc<dyn Fn(String, UiAction) -> Result<(), CountimoError> + Send + Sync>;

/// Async request/response hub bridging Rust `AgentOrchestrator` with Tauri WebView `SemanticActionRegistry`.
#[derive(Default)]
pub struct PendingUiActionHub {
    waiters: Mutex<HashMap<String, oneshot::Sender<Result<Value, CountimoError>>>>,
}

impl PendingUiActionHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn resolve(
        &self,
        action_id: &str,
        ok: bool,
        result: Value,
        error: Option<String>,
    ) -> Result<(), CountimoError> {
        let sender = {
            let mut guard = self.waiters.lock().map_err(|_| {
                CountimoError::ValidationFailed("ui action hub lock poisoned".to_owned())
            })?;
            guard.remove(action_id)
        };
        let Some(tx) = sender else {
            return Err(CountimoError::NotFound(format!(
                "aksi UI '{action_id}' tidak ditemukan atau sudah selesai"
            )));
        };
        let payload = if ok {
            Ok(result)
        } else {
            Err(CountimoError::Forbidden(error.unwrap_or_else(|| {
                "aksi UI ditolak oleh SemanticActionRegistry".to_owned()
            })))
        };
        let _ = tx.send(payload);
        Ok(())
    }
}

pub struct ChannelUiBridge {
    hub: Arc<PendingUiActionHub>,
    emitter: UiActionEmitter,
}

impl ChannelUiBridge {
    pub fn new(hub: Arc<PendingUiActionHub>, emitter: UiActionEmitter) -> Self {
        Self { hub, emitter }
    }
}

impl UiBridge for ChannelUiBridge {
    fn dispatch_ui_action(&self, action: UiAction) -> BoxFuture<'_, Value> {
        Box::pin(async move {
            validate_ui_action_isolation(&action)?;
            let action_id = Uuid::new_v4().to_string();
            let (tx, rx) = oneshot::channel();
            {
                let mut guard = self.hub.waiters.lock().map_err(|_| {
                    CountimoError::ValidationFailed("ui action hub lock poisoned".to_owned())
                })?;
                guard.insert(action_id.clone(), tx);
            }

            if let Err(err) = (self.emitter)(action_id.clone(), action.clone()) {
                if let Ok(mut guard) = self.hub.waiters.lock() {
                    guard.remove(&action_id);
                }
                return Err(err);
            }

            let raw = tokio::time::timeout(Duration::from_secs(30), rx)
                .await
                .map_err(|_| {
                    if let Ok(mut guard) = self.hub.waiters.lock() {
                        guard.remove(&action_id);
                    }
                    CountimoError::ValidationFailed(
                        "waktu tunggu respons SemanticActionRegistry habis (30 detik)".to_owned(),
                    )
                })?
                .map_err(|_| {
                    CountimoError::ValidationFailed("kanal respons aksi UI terputus".to_owned())
                })??;

            if matches!(action, UiAction::BacaLayarAktif) {
                Ok(redact_screen_snapshot(raw))
            } else {
                Ok(raw)
            }
        })
    }
}
