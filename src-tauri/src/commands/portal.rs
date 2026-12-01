//! A game's official mod portal (`GameInfo::mod_portal`) and dropped mod
//! zips. Only Factorio has one today; other games get `Unavailable`.

use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use oxisort_factorio::portal::{
    DownloadedMod, DropReport, InstallPlan, PortalSearchPage, PortalUpdate,
};

use crate::error::CommandError;
use crate::portal_install::{self, PortalGame, PortalInstall, PortalModDetails};
use crate::settings::{self, GameSettings};
use crate::state::AppState;

fn blocking_error(error: tauri::Error) -> CommandError {
    CommandError::Internal(error.to_string())
}

/// One page (from 1, 50 per page) of portal mods matching `query` in name,
/// title, author or summary; an empty query lists them by downloads. The
/// portal's list is cached for a day; `refresh` fetches it again.
#[tauri::command]
#[specta::specta]
pub async fn portal_search(
    state: State<'_, AppState>,
    game_id: String,
    query: String,
    page: u32,
    refresh: bool,
) -> Result<PortalSearchPage, CommandError> {
    let game = PortalGame::load(&state, &game_id)?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        portal_install::search(&base, &game, &query, page, refresh)
    })
    .await
    .map_err(blocking_error)?
}

/// A portal mod's details, the release that fits the game, and the plan to
/// install it (with its required dependencies).
#[tauri::command]
#[specta::specta]
pub async fn portal_mod(
    state: State<'_, AppState>,
    game_id: String,
    name: String,
) -> Result<PortalModDetails, CommandError> {
    let game = PortalGame::load(&state, &game_id)?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        portal_install::details(&base, &game_id, &game, &name)
    })
    .await
    .map_err(blocking_error)?
}

/// Whether the game holds a portal session, so `portal_install` can download.
#[tauri::command]
#[specta::specta]
pub fn portal_session(state: State<'_, AppState>, game_id: String) -> Result<bool, CommandError> {
    Ok(PortalGame::load(&state, &game_id)?.has_session())
}

/// Downloads `name` and its required dependencies with the game's portal
/// session, installs and enables them. Rescan the game afterwards.
#[tauri::command]
#[specta::specta]
pub async fn portal_install(
    state: State<'_, AppState>,
    game_id: String,
    name: String,
) -> Result<PortalInstall, CommandError> {
    let game = PortalGame::load(&state, &game_id)?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        portal_install::install(&base, &game_id, &game, &name)
    })
    .await
    .map_err(blocking_error)?
}

/// The installed mods (not the game's own) the portal has a newer release
/// of that fits the game. Only the installed mods are asked about.
#[tauri::command]
#[specta::specta]
pub async fn portal_check_updates(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<PortalUpdate>, CommandError> {
    let game = PortalGame::load(&state, &game_id)?;
    tauri::async_runtime::spawn_blocking(move || portal_install::updates(&game))
        .await
        .map_err(blocking_error)?
}

/// The zips updating `names` takes, with the dependencies the new versions
/// add, to download by hand when the game holds no session.
#[tauri::command]
#[specta::specta]
pub async fn portal_update_plan(
    state: State<'_, AppState>,
    game_id: String,
    names: Vec<String>,
) -> Result<InstallPlan, CommandError> {
    let game = PortalGame::load(&state, &game_id)?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        portal_install::update_plan(&base, &game_id, &game, &names)
    })
    .await
    .map_err(blocking_error)?
}

/// Updates `names` with the game's portal session: the old versions go to
/// the recycle bin and the active list keeps what was active. Rescan the
/// game afterwards.
#[tauri::command]
#[specta::specta]
pub async fn portal_update(
    state: State<'_, AppState>,
    game_id: String,
    names: Vec<String>,
) -> Result<PortalInstall, CommandError> {
    let game = PortalGame::load(&state, &game_id)?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        portal_install::update(&base, &game_id, &game, &names)
    })
    .await
    .map_err(blocking_error)?
}

/// Installs and enables the dropped files that are mod zips. `expected`
/// holds the file names a plan still needed; the report says which are
/// still missing. Rescan the game afterwards.
#[tauri::command]
#[specta::specta]
pub async fn install_dropped_mods(
    state: State<'_, AppState>,
    game_id: String,
    paths: Vec<String>,
    expected: Vec<String>,
) -> Result<DropReport, CommandError> {
    let game = PortalGame::load(&state, &game_id)?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        portal_install::install_dropped(&base, &game_id, &game, &paths, &expected)
    })
    .await
    .map_err(blocking_error)?
}

/// Asks for mod zips to hand to `install_dropped_mods`; empty if the user
/// cancels. `OXISORT_DIALOG_PATH` (paths separated like `PATH`) stands in
/// for the dialog in tests.
#[tauri::command]
#[specta::specta]
pub async fn pick_mod_zips(app: AppHandle) -> Result<Vec<String>, CommandError> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        if let Some(paths) = std::env::var_os("OXISORT_DIALOG_PATH").filter(|v| !v.is_empty()) {
            return std::env::split_paths(&paths).collect();
        }
        app.dialog()
            .file()
            .add_filter("Zip archive", &["zip"])
            .blocking_pick_files()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|path| path.into_path().ok())
            .collect::<Vec<_>>()
    })
    .await
    .map_err(blocking_error)?;
    Ok(picked
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}

/// Saves whether Oxisort offers to install the mod zips that land in Downloads.
#[tauri::command]
#[specta::specta]
pub fn set_offer_downloads(
    state: State<'_, AppState>,
    game_id: String,
    enabled: bool,
) -> Result<GameSettings, CommandError> {
    PortalGame::load(&state, &game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.offer_downloads = enabled;
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// The mod zips in the user's Downloads folder changed since `since` (seconds
/// since the epoch) that the game doesn't have yet. Nothing is installed.
#[tauri::command]
#[specta::specta]
pub async fn scan_downloads(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    since: u64,
) -> Result<Vec<DownloadedMod>, CommandError> {
    let game = PortalGame::load(&state, &game_id)?;
    let Ok(folder) = app.path().download_dir() else {
        return Ok(Vec::new());
    };
    tauri::async_runtime::spawn_blocking(move || portal_install::downloaded(&game, &folder, since))
        .await
        .map_err(blocking_error)
}
