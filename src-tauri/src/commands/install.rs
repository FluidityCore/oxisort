use std::collections::HashSet;
use std::path::PathBuf;

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::error::CommandError;
use crate::mod_install;
use crate::state::AppState;

#[tauri::command]
#[specta::specta]
pub async fn install_zip_file(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<String>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        if let Some(path) =
            std::env::var_os("OXISORT_DIALOG_PATH").filter(|value| !value.is_empty())
        {
            return Some(PathBuf::from(path));
        }
        app.dialog()
            .file()
            .add_filter("Zip archive", &["zip"])
            .blocking_pick_file()
            .and_then(|path| path.into_path().ok())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?;
    let Some(path) = picked else { return Ok(None) };
    let name = tauri::async_runtime::spawn_blocking(move || {
        mod_install::install_zip(adapter.as_ref(), &paths, &path.to_string_lossy(), false)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(Some(name))
}

#[tauri::command]
#[specta::specta]
pub async fn install_zip_url(
    state: State<'_, AppState>,
    game_id: String,
    url: String,
) -> Result<String, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        mod_install::install_zip(adapter.as_ref(), &paths, &url, true)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

#[tauri::command]
#[specta::specta]
pub async fn install_git(
    state: State<'_, AppState>,
    game_id: String,
    url: String,
) -> Result<String, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        mod_install::install_git(adapter.as_ref(), &paths, &url)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

#[tauri::command]
#[specta::specta]
pub async fn git_backed_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<String>, CommandError> {
    let mods = state.with_game(&game_id, |game| {
        let mut seen = HashSet::new();
        game.mods
            .iter()
            .filter(|found| seen.insert(found.id.id.as_str()))
            .map(|found| (found.id.id.clone(), found.path.clone()))
            .collect::<Vec<_>>()
    })?;
    tauri::async_runtime::spawn_blocking(move || {
        mods.into_iter()
            .filter(|(_, folder)| folder.join(".git").is_dir())
            .map(|(id, _)| id)
            .collect()
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))
}

#[tauri::command]
#[specta::specta]
pub async fn update_git_mod(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let folder = state
        .with_game(&game_id, |game| game.mod_folder(&mod_id))?
        .ok_or(CommandError::UnknownMod(mod_id))?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    let install = adapter
        .install_dir(&paths)
        .ok_or_else(|| CommandError::Unavailable("This game does not support local mods".into()))?;
    if folder.parent() != Some(install.as_path()) {
        return Err(CommandError::Unavailable(
            "Only locally installed Git mods can be updated".into(),
        ));
    }
    tauri::async_runtime::spawn_blocking(move || mod_install::update_git(&folder))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}
