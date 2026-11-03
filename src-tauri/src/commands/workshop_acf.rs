//! The Workshop items listed in Steam's and SteamCMD's `.acf` files.

use std::fs;

use oxisort_core::FileFilter;
use tauri::{AppHandle, State};

use super::lists::{Dialog, ask_path};
use crate::error::CommandError;
use crate::state::AppState;
use crate::steam_workshop;
use crate::steamcmd::{self, Layout};
use crate::url::open_url;
use crate::workshop_acf::{self, AcfEntry};

const CSV_FILTER: FileFilter = FileFilter {
    name: "CSV",
    extensions: &["csv"],
    default_file_name: "workshop-items.csv",
};

/// Every item in the game's Steam and SteamCMD `.acf` files, with the scanned
/// mod it installed and whether that mod is active. Needs a scanned game that
/// is on Steam.
#[tauri::command]
#[specta::specta]
pub async fn list_workshop_acf(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<AcfEntry>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let app_id = adapter.steam_app_id().ok_or_else(|| {
        CommandError::Unavailable(format!("{} isn't on Steam", adapter.display_name()))
    })?;
    let (paths, mods) =
        state.with_game(&game_id, |game| (game.paths.clone(), game.mods.clone()))?;
    let layout = Layout::new(
        &state.config_dir,
        &steamcmd::load_settings(&state.config_dir),
    );
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        // An unreadable active list only leaves every mod shown as inactive.
        let active = crate::active_list::load(&base, &game_id, adapter.as_ref(), &paths)
            .ok()
            .flatten()
            .unwrap_or_default();
        workshop_acf::load(&paths, &mods, &active, app_id, &layout)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Asks where to save and writes `entries` there as CSV. Returns the file's
/// path, or `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn export_workshop_acf(
    app: AppHandle,
    entries: Vec<AcfEntry>,
) -> Result<Option<String>, CommandError> {
    let Some(path) = ask_path(app, CSV_FILTER, Dialog::Save).await? else {
        return Ok(None);
    };
    fs::write(&path, workshop_acf::to_csv(&entries))
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))?;
    Ok(Some(path.display().to_string()))
}

/// Opens the Workshop page of an item of a game that is on Steam.
#[tauri::command]
#[specta::specta]
pub fn open_workshop_item(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    workshop_id: String,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let is_id = !workshop_id.is_empty() && workshop_id.bytes().all(|byte| byte.is_ascii_digit());
    if adapter.steam_app_id().is_none() || !is_id {
        return Err(CommandError::Unavailable(format!(
            "{workshop_id} has no Workshop page"
        )));
    }
    open_url(&app, &steam_workshop::page_url(&workshop_id))
}
