use std::path::PathBuf;
use std::sync::Arc;

use oxisort_core::{FileFilter, GameAdapter};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::error::CommandError;
use crate::link_lists::{self, SharedList};
use crate::mod_lists::{self, ImportedList};
use crate::state::AppState;

/// End-to-end tests set this to skip the native dialog; unset in normal use.
const DIALOG_PATH_ENV: &str = "OXISORT_DIALOG_PATH";

/// Asks for a mod list file and reads it. `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn import_mod_list(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<ImportedList>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let installed = state.with_game(&game_id, |game| game.installed_ids())?;
    let Some(path) = ask_path(app, adapter.mod_list_filter(), Dialog::Open).await? else {
        return Ok(None);
    };
    mod_lists::import(&path, adapter.as_ref(), |id| installed.contains(id)).map(Some)
}

/// Downloads a Rentry list and uses the same installed/missing split as file imports.
#[tauri::command]
#[specta::specta]
pub async fn import_rentry_list(
    state: State<'_, AppState>,
    game_id: String,
    link: String,
) -> Result<ImportedList, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let installed = state.with_game(&game_id, |game| game.installed_ids())?;
    let text = tauri::async_runtime::spawn_blocking(move || link_lists::read_rentry(&link))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))??;
    let (active, missing) = adapter
        .parse_mod_list(&text)?
        .into_iter()
        .partition(|id| installed.contains(id));
    Ok(ImportedList { active, missing })
}

/// Imports Steam collection children by installed Workshop metadata and catalog ids.
#[tauri::command]
#[specta::specta]
pub async fn import_workshop_collection(
    state: State<'_, AppState>,
    game_id: String,
    link: String,
) -> Result<ImportedList, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let (paths, installed) =
        state.with_game(&game_id, |game| (game.paths.clone(), game.installed_ids()))?;
    let cached = state.catalog(&game_id)?;
    let base = state.config_dir.clone();
    let id = game_id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let children = link_lists::fetch_collection(&link)?;
        let remote = adapter.installed_remote_versions(&paths)?;
        let catalog = match cached {
            Some(found) => Some(found),
            None => crate::catalog::load(&base, &id, adapter.as_ref())?.map(Arc::new),
        };
        Ok(link_lists::map_collection(
            &children,
            &remote,
            catalog.as_deref(),
            |mod_id| installed.contains(mod_id),
        ))
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Publishes the report currently shown in the UI.
#[tauri::command]
#[specta::specta]
pub async fn share_rentry_list(text: String) -> Result<SharedList, CommandError> {
    tauri::async_runtime::spawn_blocking(move || link_lists::share_rentry(&text))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Asks where to save and writes `ids` as a mod list file. Returns the file's
/// path, or `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn export_mod_list(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    ids: Vec<String>,
) -> Result<Option<String>, CommandError> {
    let adapter: Arc<dyn GameAdapter> = state.adapter(&game_id)?;
    let version = state.with_game(&game_id, |game| game.version.clone())?;
    let Some(path) = ask_path(app, adapter.mod_list_filter(), Dialog::Save).await? else {
        return Ok(None);
    };
    mod_lists::export(&path, adapter.as_ref(), &ids, version.as_deref())?;
    Ok(Some(path.display().to_string()))
}

pub(super) enum Dialog {
    Open,
    Save,
}

/// Shows the native file dialog off the main thread.
pub(super) async fn ask_path(
    app: AppHandle,
    filter: FileFilter,
    kind: Dialog,
) -> Result<Option<PathBuf>, CommandError> {
    ask_path_in(app, filter, kind, None).await
}

/// Like [`ask_path`], opening in `start` when it is given.
pub(super) async fn ask_path_in(
    app: AppHandle,
    filter: FileFilter,
    kind: Dialog,
    start: Option<PathBuf>,
) -> Result<Option<PathBuf>, CommandError> {
    if let Some(path) = std::env::var_os(DIALOG_PATH_ENV).filter(|p| !p.is_empty()) {
        return Ok(Some(path.into()));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app
            .dialog()
            .file()
            .add_filter(filter.name, filter.extensions);
        if let Some(start) = start {
            dialog = dialog.set_directory(start);
        }
        let picked = match kind {
            Dialog::Open => dialog.blocking_pick_file(),
            Dialog::Save => dialog
                .set_file_name(filter.default_file_name)
                .blocking_save_file(),
        };
        picked.and_then(|path| path.into_path().ok())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))
}
