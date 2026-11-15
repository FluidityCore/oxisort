use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::mod_actions;
use crate::state::AppState;
use crate::steamcmd::job::{self, DownloadJob, DownloadStatus, Plan};
use crate::steamcmd::{self, Layout, SteamCmdSettings, install, script};

/// SteamCMD's state and options, for Settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct SteamCmdInfo {
    pub installed: bool,
    /// The folder holding SteamCMD and its downloads.
    pub folder: String,
    /// Whether the folder was chosen by the user rather than Oxisort's own.
    pub custom_folder: bool,
    pub validate: bool,
}

fn info_of(state: &AppState) -> SteamCmdInfo {
    let settings = steamcmd::load_settings(&state.config_dir);
    let layout = Layout::new(&state.config_dir, &settings);
    SteamCmdInfo {
        installed: layout.is_installed(),
        folder: layout.root().display().to_string(),
        custom_folder: settings.folder.is_some(),
        validate: settings.validate,
    }
}

pub(crate) fn layout_of(state: &AppState) -> Layout {
    Layout::new(
        &state.config_dir,
        &steamcmd::load_settings(&state.config_dir),
    )
}

fn join_error(error: tauri::Error) -> CommandError {
    CommandError::Internal(error.to_string())
}

#[tauri::command]
#[specta::specta]
pub fn steamcmd_info(state: State<'_, AppState>) -> SteamCmdInfo {
    info_of(&state)
}

/// Downloads SteamCMD from Valve and unpacks it, replacing the copy already there.
#[tauri::command]
#[specta::specta]
pub async fn install_steamcmd(state: State<'_, AppState>) -> Result<SteamCmdInfo, CommandError> {
    let layout = layout_of(&state);
    tauri::async_runtime::spawn_blocking(move || {
        install::install(&layout).inspect_err(|error| {
            log::error!(
                "couldn't install SteamCMD into {}: {error:?}",
                layout.root().display()
            );
        })
    })
    .await
    .map_err(join_error)??;
    Ok(info_of(&state))
}

/// Sets (or, with `None`, resets) the SteamCMD folder, and whether downloads are validated.
/// The folder must be an absolute path; it is created when SteamCMD is installed.
#[tauri::command]
#[specta::specta]
pub fn set_steamcmd_options(
    state: State<'_, AppState>,
    folder: Option<String>,
    validate: bool,
) -> Result<SteamCmdInfo, CommandError> {
    let folder = folder
        .map(|folder| PathBuf::from(folder.trim()))
        .filter(|folder| !folder.as_os_str().is_empty());
    if folder.as_ref().is_some_and(|folder| !folder.is_absolute()) {
        return Err(CommandError::Unavailable(
            "The SteamCMD folder must be a full path".into(),
        ));
    }
    steamcmd::save_settings(&state.config_dir, &SteamCmdSettings { folder, validate })?;
    Ok(info_of(&state))
}

/// Deletes SteamCMD's depot cache.
#[tauri::command]
#[specta::specta]
pub async fn clear_steamcmd_cache(state: State<'_, AppState>) -> Result<(), CommandError> {
    let layout = layout_of(&state);
    tauri::async_runtime::spawn_blocking(move || install::clear_cache(&layout))
        .await
        .map_err(join_error)?
}

/// Starts downloading Workshop items of the game with SteamCMD, in the
/// background, and links them into the game's mods folder. Follow it with
/// [`steamcmd_download_status`]. Needs a scanned game that is on Steam.
#[tauri::command]
#[specta::specta]
pub fn start_steamcmd_download(
    state: State<'_, AppState>,
    game_id: String,
    workshop_ids: Vec<String>,
) -> Result<(), CommandError> {
    begin_download(&state, &game_id, &workshop_ids, Download::default())
}

/// Local copies of items, by Workshop id, to delete once the item is downloaded and linked.
pub(crate) type Replaces = Vec<(String, PathBuf)>;

/// What a download does beyond fetching the items.
#[derive(Default)]
pub(crate) struct Download {
    /// Ask SteamCMD to check every file even if the settings don't, so items
    /// whose files were removed are fetched again.
    pub validate: bool,
    pub replaces: Replaces,
}

pub(crate) fn begin_download(
    state: &AppState,
    game_id: &str,
    workshop_ids: &[String],
    download: Download,
) -> Result<(), CommandError> {
    let adapter = state.adapter(game_id)?;
    let app_id = adapter.steam_app_id().ok_or_else(|| {
        CommandError::Unavailable(format!("{} isn't on Steam", adapter.display_name()))
    })?;
    let ids = script::clean_ids(workshop_ids)?;
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    let install_dir = adapter.install_dir(&paths).ok_or_else(|| {
        CommandError::Unavailable(format!(
            "{} has no folder to install mods into",
            adapter.display_name()
        ))
    })?;
    let settings = steamcmd::load_settings(&state.config_dir);
    let layout = Layout::new(&state.config_dir, &settings);
    if !layout.is_installed() {
        return Err(CommandError::Unavailable(
            "SteamCMD isn't installed. Install it in Settings first.".into(),
        ));
    }
    state.steamcmd.begin(&ids)?;
    let plan = Plan {
        program: layout.program(),
        layout,
        app_id,
        ids,
        validate: settings.validate || download.validate,
        install_dir,
        adapter,
    };
    spawn_download(Arc::clone(&state.steamcmd), plan, download.replaces);
    Ok(())
}

fn spawn_download(job: Arc<DownloadJob>, plan: Plan, replaces: Replaces) {
    thread::spawn(move || {
        job::run_with(&job, &plan, |job| {
            mod_actions::remove_replaced(job, &replaces)
        });
    });
}

/// The latest download's live log and each item's result.
#[tauri::command]
#[specta::specta]
pub fn steamcmd_download_status(state: State<'_, AppState>) -> DownloadStatus {
    state.steamcmd.status()
}

/// Stops the running download.
#[tauri::command]
#[specta::specta]
pub fn cancel_steamcmd_download(state: State<'_, AppState>) {
    state.steamcmd.cancel();
}
