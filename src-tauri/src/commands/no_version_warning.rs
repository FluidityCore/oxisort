use tauri::State;

use crate::error::CommandError;
use crate::no_version_warning;
use crate::remote_db::{DatabaseInfo, now_secs};
use crate::state::AppState;

/// When the No Version Warning list was downloaded, or `None` if it never was.
#[tauri::command]
#[specta::specta]
pub async fn no_version_warning_info(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<DatabaseInfo>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    let cached = tauri::async_runtime::spawn_blocking(move || {
        no_version_warning::load(&base, &game_id, adapter.as_ref())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(cached.map(|(listed, at)| DatabaseInfo::new(listed.len(), at)))
}

/// Downloads the game's No Version Warning list and caches it.
#[tauri::command]
#[specta::specta]
pub async fn update_no_version_warning(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<DatabaseInfo, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    let listed = tauri::async_runtime::spawn_blocking(move || {
        no_version_warning::update(&base, &game_id, adapter.as_ref())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(DatabaseInfo::new(listed.len(), now_secs()))
}
