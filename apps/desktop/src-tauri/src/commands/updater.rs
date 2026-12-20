//! Tauri commands for signed desktop auto-updates via `tauri-plugin-updater`.

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::UpdaterExt;

#[derive(Debug, Clone, Serialize)]
pub struct DesktopUpdateInfo {
    pub current_version: String,
    pub version: String,
    pub date: Option<String>,
    pub body: Option<String>,
}

#[tauri::command]
pub async fn check_desktop_update(app: AppHandle) -> Result<Option<DesktopUpdateInfo>, String> {
    let updater = app
        .updater()
        .map_err(|err| format!("updater belum dikonfigurasi: {err}"))?;
    let update = updater
        .check()
        .await
        .map_err(|err| format!("gagal memeriksa pembaruan: {err}"))?;
    Ok(update.map(|update| DesktopUpdateInfo {
        current_version: update.current_version.clone(),
        version: update.version.clone(),
        date: update.date.map(|value| value.to_string()),
        body: update.body.clone(),
    }))
}

#[tauri::command]
pub async fn install_desktop_update(app: AppHandle) -> Result<(), String> {
    let updater = app
        .updater()
        .map_err(|err| format!("updater belum dikonfigurasi: {err}"))?;
    let update = updater
        .check()
        .await
        .map_err(|err| format!("gagal memeriksa pembaruan: {err}"))?
        .ok_or_else(|| "Tidak ada pembaruan yang tersedia.".to_owned())?;

    let mut downloaded: u64 = 0;
    let progress_app = app.clone();
    update
        .download_and_install(
            move |chunk_length, content_length| {
                downloaded = downloaded.saturating_add(chunk_length as u64);
                let percent = content_length
                    .filter(|total| *total > 0)
                    .map(|total| downloaded.saturating_mul(100) / total);
                let _ = progress_app.emit(
                    "desktop-update-progress",
                    serde_json::json!({
                        "downloaded": downloaded,
                        "total": content_length,
                        "percent": percent,
                    }),
                );
            },
            || {},
        )
        .await
        .map_err(|err| format!("gagal mengunduh/memasang pembaruan: {err}"))?;
    Ok(())
}

#[tauri::command]
pub fn restart_desktop_app(app: AppHandle) {
    app.request_restart();
}
