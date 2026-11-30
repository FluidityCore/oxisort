use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::UpdaterExt;

use crate::app_update::{self, AppUpdate};
use crate::error::CommandError;
use crate::state::AppState;

#[tauri::command]
#[specta::specta]
pub fn current_app_version() -> String {
    env!("CARGO_PKG_VERSION").into()
}

#[tauri::command]
#[specta::specta]
pub async fn check_app_update(state: State<'_, AppState>) -> Result<AppUpdate, CommandError> {
    let update = tauri::async_runtime::spawn_blocking(app_update::check)
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))??;
    state.set_app_release_page(update.url.clone())?;
    Ok(update)
}

#[tauri::command]
#[specta::specta]
pub fn open_app_release(app: AppHandle, state: State<'_, AppState>) -> Result<(), CommandError> {
    let url = state
        .app_release_page()?
        .ok_or_else(|| CommandError::Unavailable("No release checked".into()))?;
    crate::url::open_url(&app, &url)
}

/// How much of the update has been downloaded, sent as `app-update-progress`.
#[derive(Clone, Serialize)]
pub struct UpdateProgress {
    pub downloaded: u64,
    /// Unknown when the server doesn't send the size.
    pub total: Option<u64>,
}

/// Downloads the newer release, checks its signature, runs its installer and
/// restarts Oxisort. On Windows the installer closes the app itself.
#[tauri::command]
#[specta::specta]
pub async fn install_app_update(app: AppHandle) -> Result<(), CommandError> {
    let update = app
        .updater()
        .map_err(update_error)?
        .check()
        .await
        .map_err(update_error)?
        .ok_or_else(|| CommandError::Unavailable("No newer version to install".into()))?;
    let mut downloaded = 0u64;
    let progress = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                downloaded += chunk as u64;
                let _ = progress.emit("app-update-progress", UpdateProgress { downloaded, total });
            },
            || {},
        )
        .await
        .map_err(update_error)?;
    app.restart()
}

fn update_error(error: tauri_plugin_updater::Error) -> CommandError {
    log::warn!("app update failed: {error}");
    CommandError::Network(format!("Couldn't update Oxisort: {error}"))
}
