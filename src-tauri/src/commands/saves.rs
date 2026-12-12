//! Comparing the mod list with the latest saved game, and loading a list from a save.

use tauri::{AppHandle, State};

use crate::commands::lists::{Dialog, ask_path_in};
use crate::error::CommandError;
use crate::mod_lists::{self, ImportedList};
use crate::saves;
use crate::saves_backup;
use crate::settings::{self, GameSettings};
use crate::state::AppState;
use crate::url::open_dir;

/// Saves whether the list marks the mods that differ from the latest saved game.
#[tauri::command]
#[specta::specta]
pub fn set_compare_last_save(
    state: State<'_, AppState>,
    game_id: String,
    enabled: bool,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.compare_last_save = enabled;
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// Saves the daily backup of the game's saves: whether it runs, how many of the
/// newest saves each backup holds and how many backups are kept. Both numbers
/// are limited to what the backup supports.
#[tauri::command]
#[specta::specta]
pub fn set_saves_backup(
    state: State<'_, AppState>,
    game_id: String,
    enabled: bool,
    saves: u32,
    keep: u32,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.backup_saves = enabled;
    current.backup_saves_count = Some(saves.clamp(1, saves_backup::MAX_SAVES));
    current.backup_saves_keep = Some(keep.clamp(1, saves_backup::MAX_KEEP));
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// Opens the folder holding the game's save backups, creating it if needed.
#[tauri::command]
#[specta::specta]
pub fn open_saves_backups(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), CommandError> {
    state.adapter(&game_id)?;
    let dir = saves_backup::backups_dir(&state.config_dir, &game_id);
    std::fs::create_dir_all(&dir)
        .map_err(|error| CommandError::File(format!("{}: {error}", dir.display())))?;
    open_dir(&app, &dir)
}

/// The mod ids of the game's latest saved game, or `None` if it has no saves.
#[tauri::command]
#[specta::specta]
pub async fn latest_save_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<Vec<String>>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let Some(dir) = saves_dir(&state, &game_id)? else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || saves::latest_save_mods(&dir, adapter.as_ref()))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Asks for a saved game, starting in the saves folder, and reads its mod list
/// like [`super::lists::import_mod_list`]. `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn import_save_list(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<ImportedList>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let installed = state.with_game(&game_id, |game| game.installed_ids())?;
    let start = saves_dir(&state, &game_id)?;
    let filter = adapter.save_filter();
    let Some(path) = ask_path_in(app.clone(), filter, Dialog::Open, start).await? else {
        return Ok(None);
    };
    let ids = saves::read_save_list(&path, adapter.as_ref())?;
    let imported = mod_lists::resolve(ids, adapter.as_ref(), |id| installed.contains(id));
    super::integrity::import_copies(&app, &state, &game_id, &imported.copy_ids)?;
    Ok(Some(imported))
}

/// A list written into one of the game's other lists.
#[derive(Debug, serde::Serialize, specta::Type)]
pub struct SavedInto {
    pub path: String,
    /// Entries the list kept that neither an installed mod nor the game provides.
    pub unknown: Vec<String>,
}

/// Writes `ids` into one of the game's other mod lists (a saved game's, a
/// server's), picked from [`other_lists`] by its path, after backing it up.
#[tauri::command]
#[specta::specta]
pub async fn save_list_into(
    state: State<'_, AppState>,
    game_id: String,
    path: String,
    ids: Vec<String>,
) -> Result<SavedInto, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let (paths, mods) =
        state.with_game(&game_id, |game| (game.paths.clone(), game.mods.clone()))?;
    let list = crate::other_lists::find(adapter.as_ref(), &paths, &path)?;
    let unknown = crate::other_lists::write(adapter.as_ref(), &list, &ids, &mods)?;
    Ok(SavedInto {
        path: list.path.display().to_string(),
        unknown,
    })
}

/// The game's saves and servers that keep a mod list of their own, newest
/// first. Empty for games that keep none.
#[tauri::command]
#[specta::specta]
pub async fn other_lists(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<oxisort_core::OtherList>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    tauri::async_runtime::spawn_blocking(move || adapter.other_lists(&paths))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// The mod ids of one of [`other_lists`], picked by its path, in its order.
#[tauri::command]
#[specta::specta]
pub async fn other_list_mods(
    state: State<'_, AppState>,
    game_id: String,
    path: String,
) -> Result<Vec<String>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        let list = crate::other_lists::find(adapter.as_ref(), &paths, &path)?;
        crate::other_lists::read(adapter.as_ref(), &list)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Reads one of [`other_lists`], picked by its path, like [`import_save_list`].
#[tauri::command]
#[specta::specta]
pub async fn import_other_list(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    path: String,
) -> Result<ImportedList, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let (paths, installed) =
        state.with_game(&game_id, |game| (game.paths.clone(), game.installed_ids()))?;
    let list = crate::other_lists::find(adapter.as_ref(), &paths, &path)?;
    let ids = saves::read_save_list(&list.path, adapter.as_ref())?;
    let imported = mod_lists::resolve(ids, adapter.as_ref(), |id| installed.contains(id));
    super::integrity::import_copies(&app, &state, &game_id, &imported.copy_ids)?;
    Ok(imported)
}

/// The game's saves folder, if the game has one and its paths are known.
fn saves_dir(state: &AppState, game_id: &str) -> Result<Option<std::path::PathBuf>, CommandError> {
    let adapter = state.adapter(game_id)?;
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    Ok(adapter.saves_dir(&paths))
}
