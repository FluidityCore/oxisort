//! Comparing the mod list with the latest saved game, loading a list from a
//! save, and bringing a save's own list in step before a launch.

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

/// The mods of the game's latest saved game, or `None` if it has no saves.
#[tauri::command]
#[specta::specta]
pub async fn latest_save_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<saves::LatestSave>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let (paths, mods) =
        state.with_game(&game_id, |game| (game.paths.clone(), game.mods.clone()))?;
    tauri::async_runtime::spawn_blocking(move || {
        saves::latest_save_mods(&paths, adapter.as_ref(), &mods)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// The latest save that loads its own mod list when continued, named from the
/// saves folder, if that list isn't the one a launch would use; `None` otherwise.
#[tauri::command]
#[specta::specta]
pub async fn differing_save_list(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<String>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        saves::differing_save(&base, &game_id, adapter.as_ref(), &paths)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Writes the list a launch would use into the latest save that loads its own,
/// after backing up that save's list.
#[tauri::command]
#[specta::specta]
pub fn write_launch_list_into_save(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let (paths, mods) =
        state.with_game(&game_id, |game| (game.paths.clone(), game.mods.clone()))?;
    saves::write_launched_list(&state.config_dir, &game_id, adapter.as_ref(), &paths, &mods)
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

/// Asks for one of the game's other mod lists (a saved game's, a server's) and
/// writes `ids` into it. Returns the file's path, or `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn save_list_into(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    ids: Vec<String>,
) -> Result<Option<String>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let filter = adapter.other_list_filter().ok_or_else(|| {
        CommandError::Unavailable(format!(
            "{} keeps no other mod lists",
            adapter.display_name()
        ))
    })?;
    let (mods, ids, start) = state.with_game(&game_id, |game| {
        let ids = adapter.mod_list_ids(&ids, &game.mods);
        (game.mods.clone(), ids, game.paths.config_dir.clone())
    })?;
    let Some(path) = ask_path_in(app, filter, Dialog::Open, start).await? else {
        return Ok(None);
    };
    adapter.write_other_list(&path, &ids, &mods)?;
    Ok(Some(path.display().to_string()))
}

/// The game's saves folder, if the game has one and its paths are known.
fn saves_dir(state: &AppState, game_id: &str) -> Result<Option<std::path::PathBuf>, CommandError> {
    let adapter = state.adapter(game_id)?;
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    Ok(adapter.saves_dir(&paths))
}
