use std::path::PathBuf;

use oxisort_core::FileFilter;
use tauri::{AppHandle, State};

use super::lists::{Dialog, ask_path};
use super::logs::log_dir;
use crate::error::CommandError;
use crate::external_editor;
use crate::logs;
use crate::settings::{self, AppSettings};
use crate::state::AppState;

#[cfg(windows)]
const PROGRAM_EXTENSIONS: &[&str] = &["exe", "cmd", "bat", "com"];
#[cfg(not(windows))]
const PROGRAM_EXTENSIONS: &[&str] = &["*"];

const PROGRAM_FILTER: FileFilter = FileFilter {
    name: "Program",
    extensions: PROGRAM_EXTENSIONS,
    default_file_name: "",
};

/// Asks for the editor's program with the native file dialog and returns the
/// chosen path, or `None` if the user cancelled. Saves nothing.
#[tauri::command]
#[specta::specta]
pub async fn pick_editor_program(app: AppHandle) -> Result<Option<String>, CommandError> {
    let picked = ask_path(app, PROGRAM_FILTER, Dialog::Open).await?;
    Ok(picked.map(|path| path.to_string_lossy().into_owned()))
}

/// Saves the text editor and its arguments. A blank path clears the editor;
/// otherwise it has to be an existing file.
#[tauri::command]
#[specta::specta]
pub fn set_external_editor(
    state: State<'_, AppState>,
    path: Option<String>,
    args: String,
) -> Result<AppSettings, CommandError> {
    let editor = path
        .map(|path| PathBuf::from(path.trim()))
        .filter(|path| !path.as_os_str().is_empty());
    if let Some(editor) = &editor
        && !editor.is_file()
    {
        return Err(CommandError::Unavailable(format!(
            "{} is not a file",
            editor.display()
        )));
    }
    let mut current = settings::load_app(&state.config_dir);
    current.editor_path = editor;
    current.editor_args = args.trim().to_string();
    settings::save_app(&state.config_dir, &current)?;
    Ok(current)
}

/// Opens a scanned mod's folder in the text editor.
#[tauri::command]
#[specta::specta]
pub fn open_mod_in_editor(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let folder = state.with_game(&game_id, |game| external_editor::mod_target(game, &mod_id))??;
    external_editor::open(&settings::load_app(&state.config_dir), &folder)
}

/// Opens one of the files `list_logs` returns in the text editor.
#[tauri::command]
#[specta::specta]
pub fn open_log_in_editor(
    state: State<'_, AppState>,
    game_id: String,
    name: String,
) -> Result<(), CommandError> {
    let path = logs::resolve(&log_dir(&state, &game_id)?, &name)?;
    external_editor::open(&settings::load_app(&state.config_dir), &path)
}
