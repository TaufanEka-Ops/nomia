mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(commands::agent::DesktopAgentState::default())
        .invoke_handler(tauri::generate_handler![
            commands::ping_backend_config,
            commands::device_key::get_or_create_device_key,
            commands::device_key::sign_device_challenge,
            commands::agent::save_llm_provider_config,
            commands::agent::load_llm_provider_config,
            commands::agent::list_llm_provider_configs,
            commands::agent::scan_llm_models,
            commands::agent::scan_local_hardware_for_ollama,
            commands::agent::install_and_connect_ollama,
            commands::agent::pull_and_use_ollama_model,
            commands::agent::test_llm_provider_config,
            commands::agent::ai_send_turn,
            commands::agent::ai_submit_ui_action_result,
            commands::agent::ai_confirm_challenge,
            commands::updater::check_desktop_update,
            commands::updater::install_desktop_update,
            commands::updater::restart_desktop_app,
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Nomia Desktop");
}
