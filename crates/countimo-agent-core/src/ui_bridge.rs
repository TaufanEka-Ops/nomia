use std::sync::Mutex;

use countimo_types::{CountimoError, UiAction};
use serde_json::Value;

use crate::domain_provider::BoxFuture;

/// Sandboxed UI bridge seam (`InMemoryUiBridge` in Rust tests, Tauri WebView IPC in desktop).
pub trait UiBridge: Send + Sync {
    fn dispatch_ui_action(&self, action: UiAction) -> BoxFuture<'_, Value>;
}

#[derive(Debug, Default)]
pub struct InMemoryUiBridge {
    pub actions: Mutex<Vec<UiAction>>,
    pub screen_snapshot: Mutex<Value>,
}

impl UiBridge for InMemoryUiBridge {
    fn dispatch_ui_action(&self, action: UiAction) -> BoxFuture<'_, Value> {
        Box::pin(async move {
            if action.requires_confirmation() {
                return Err(CountimoError::Forbidden(
                    "aksi simpan/submit UI wajib melalui /api/v1/ai/tools/prepare".to_owned(),
                ));
            }
            let mut log = self
                .actions
                .lock()
                .map_err(|_| CountimoError::ValidationFailed("ui bridge lock poisoned".to_owned()))?;
            log.push(action.clone());
            if matches!(action, UiAction::BacaLayarAktif) {
                let snap = self
                    .screen_snapshot
                    .lock()
                    .map_err(|_| CountimoError::ValidationFailed("snapshot lock poisoned".to_owned()))?;
                return Ok(snap.clone());
            }
            Ok(serde_json::json!({ "ok": true, "action": action.action_name() }))
        })
    }
}
