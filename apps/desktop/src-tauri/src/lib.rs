mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::ping_backend_config,
            // 1A registers `commands::device_key::*` here
            // 1C registers `commands::agent::*` here
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Countimo Desktop");
}
