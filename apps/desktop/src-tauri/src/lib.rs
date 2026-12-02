mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(commands::agent::DesktopAgentState::default())
        .invoke_handler(tauri::generate_handler![
            commands::ping_backend_config,
            commands::device_key::get_or_create_device_key,
            commands::device_key::sign_device_challenge,
            commands::agent::save_llm_provider_config,
            commands::agent::load_llm_provider_config,
            commands::agent::test_llm_provider_config,
            commands::agent::ai_send_turn,
            commands::agent::ai_submit_ui_action_result,
            commands::agent::ai_confirm_challenge,
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Countimo Desktop");
}
