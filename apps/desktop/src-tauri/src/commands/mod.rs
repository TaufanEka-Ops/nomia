pub mod agent;
pub mod device_key;
pub mod updater;

use countimo_types::DocStatus;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct BackendConfig {
    pub api_base_url: String,
    pub mode: String,
    pub default_status_label: &'static str,
}

#[tauri::command]
pub fn ping_backend_config() -> BackendConfig {
    BackendConfig {
        api_base_url: "http://127.0.0.1:8443".to_owned(),
        mode: "phase_1_contracts".to_owned(),
        default_status_label: DocStatus::Draft.label_id(),
    }
}
