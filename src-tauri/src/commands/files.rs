use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::error::CommandError;
use crate::folders::{self, Folder, FolderId};
use crate::state::AppState;

#[tauri::command]
#[specta::specta]
pub async fn list_folders(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<Folder>, CommandError> {
    folders::list(&state, &game_id)
}

#[tauri::command]
#[specta::specta]
pub async fn open_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    folder: FolderId,
) -> Result<(), CommandError> {
    let path = folders::path(&state, &game_id, &folder)?;
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
}

/// Opens the game's mod search page, including for mods that aren't installed.
#[tauri::command]
#[specta::specta]
pub fn open_mod_search(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let url = state
        .adapter(&game_id)?
        .mod_search_url(&mod_id)
        .ok_or_else(|| CommandError::Internal(format!("{game_id} has no mod search page")))?;
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|error| CommandError::File(format!("{url}: {error}")))
}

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
