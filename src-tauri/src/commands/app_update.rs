use tauri::{AppHandle, State};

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
