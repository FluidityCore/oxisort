//! How long each mod took to load the last time the game started.

use std::collections::HashMap;

use tauri::State;

use crate::error::CommandError;
use crate::settings::{self, GameSettings};
use crate::state::AppState;

/// Milliseconds each mod took to load, by mod id. Empty if the game reports no
/// load times.
#[tauri::command]
#[specta::specta]
pub async fn get_mod_load_times(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<HashMap<String, u64>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    tauri::async_runtime::spawn_blocking(move || adapter.mod_load_times(&paths))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// Saves whether the mod list leaves out the load times.
#[tauri::command]
#[specta::specta]
pub fn set_hide_load_times(
    state: State<'_, AppState>,
    game_id: String,
    hidden: bool,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.hide_load_times = hidden;
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}
