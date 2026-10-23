use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::error::CommandError;
use crate::state::AppState;

/// Opens a scanned mod's folder in the system file manager.
#[tauri::command]
#[specta::specta]
pub fn open_mod_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let folder = state
        .with_game(&game_id, |game| game.mod_folder(&mod_id))?
        .ok_or(CommandError::UnknownMod(mod_id))?;
    app.opener()
        .open_path(folder.to_string_lossy(), None::<&str>)
        .map_err(|error| CommandError::File(format!("{}: {error}", folder.display())))
}
