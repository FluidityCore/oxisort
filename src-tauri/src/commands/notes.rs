use tauri::State;

use crate::error::CommandError;
use crate::list_notes::{self, Divider, ListNotes, ModNote};
use crate::state::AppState;

/// The dividers and mod notes saved for `game_id`.
#[tauri::command]
#[specta::specta]
pub fn get_list_notes(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ListNotes, CommandError> {
    state.adapter(&game_id)?;
    Ok(list_notes::load(&state.config_dir, &game_id))
}

/// Replaces the dividers of the active list. The game's own list is untouched.
#[tauri::command]
#[specta::specta]
pub fn save_dividers(
    state: State<'_, AppState>,
    game_id: String,
    dividers: Vec<Divider>,
) -> Result<(), CommandError> {
    state.adapter(&game_id)?;
    list_notes::save_dividers(&state.config_dir, &game_id, dividers)
}

/// Sets the color, tags and comment of a mod (an empty note removes them) and
/// returns what was kept.
#[tauri::command]
#[specta::specta]
pub fn save_mod_note(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
    note: ModNote,
) -> Result<ModNote, CommandError> {
    state.adapter(&game_id)?;
    list_notes::save_mod_note(&state.config_dir, &game_id, &mod_id, note)
}
