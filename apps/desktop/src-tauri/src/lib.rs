use countimo_types::DocStatus;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct BackendConfig {
    pub api_base_url: String,
    pub mode: String,
    pub default_status_label: &'static str,
}

mod commands {
    use super::*;

    #[tauri::command]
    pub fn ping_backend_config() -> BackendConfig {
        BackendConfig {
            api_base_url: "http://127.0.0.1:8443".to_owned(),
            mode: "phase_0_spike".to_owned(),
            default_status_label: DocStatus::Draft.label_id(),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::ping_backend_config])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Countimo Desktop");
}
