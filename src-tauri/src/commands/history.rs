use tauri::State;

use crate::error::CommandError;
use crate::history::{self, Snapshot};
use crate::state::AppState;

/// The lists saved so far, newest first.
#[tauri::command]
#[specta::specta]
pub fn list_history(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<Snapshot>, CommandError> {
    state.adapter(&game_id)?;
    Ok(history::list(&state.config_dir, &game_id))
}
