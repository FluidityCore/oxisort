use tauri::State;

use crate::error::CommandError;
use crate::history::{self, Snapshot};
use crate::settings;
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

/// Sets the note of one saved list (by its `id`); a blank note clears it.
#[tauri::command]
#[specta::specta]
pub fn set_history_note(
    state: State<'_, AppState>,
    game_id: String,
    id: String,
    note: String,
) -> Result<(), CommandError> {
    state.adapter(&game_id)?;
    history::set_note(&state.config_dir, &game_id, &id, &note)
}

/// How many saved lists the history keeps.
#[tauri::command]
#[specta::specta]
pub fn get_history_limit(state: State<'_, AppState>, game_id: String) -> Result<u32, CommandError> {
    state.adapter(&game_id)?;
    Ok(history_limit(&state.config_dir, &game_id))
}

/// Saves how many lists the history keeps (from 1 to [`history::MAX_KEEP`])
/// and returns the number in effect. Older lists go on the next save.
#[tauri::command]
#[specta::specta]
pub fn set_history_limit(
    state: State<'_, AppState>,
    game_id: String,
    limit: u32,
) -> Result<u32, CommandError> {
    state.adapter(&game_id)?;
    let limit = limit.clamp(1, history::MAX_KEEP);
    let mut current = settings::load(&state.config_dir, &game_id);
    current.history_limit = Some(limit);
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(limit)
}

/// The saved limit, or the default when none (or an invalid one) is saved.
pub fn history_limit(base: &std::path::Path, game_id: &str) -> u32 {
    settings::load(base, game_id)
        .history_limit
        .map_or(history::DEFAULT_KEEP, |limit| {
            limit.clamp(1, history::MAX_KEEP)
        })
}
