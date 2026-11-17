use tauri::State;

use crate::error::CommandError;
use crate::list_probe::{self, ProbeReport};
use crate::state::AppState;

/// Tests `ids` (the active list, in load order, saved or not) by starting the
/// game in a throwaway folder until it has loaded every mod. Waits for the game.
#[tauri::command]
#[specta::specta]
pub async fn test_mod_list(
    state: State<'_, AppState>,
    game_id: String,
    ids: Vec<String>,
) -> Result<ProbeReport, CommandError> {
    let setup = list_probe::setup(&state, &game_id)?;
    tauri::async_runtime::spawn_blocking(move || setup.run(&ids))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}
