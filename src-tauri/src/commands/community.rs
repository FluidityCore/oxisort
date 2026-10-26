use tauri::State;

use crate::community_rules;
use crate::error::CommandError;
use crate::state::AppState;

/// Reads the game's community rules source and caches them. Returns how many
/// mods they cover; rescan to apply them.
#[tauri::command]
#[specta::specta]
pub async fn update_community_rules(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<u32, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    let rules = tauri::async_runtime::spawn_blocking(move || {
        community_rules::update(&base, &game_id, adapter.as_ref())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(community_rules::mod_count(&rules))
}
