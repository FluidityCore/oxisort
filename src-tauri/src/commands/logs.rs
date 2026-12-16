use std::sync::LazyLock;
use std::thread;

use oxisort_core::FileFilter;
use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};

use super::lists::{Dialog, ask_path};

use crate::error::CommandError;
use crate::file_search::FileSearches;
use crate::log_watch::{self, LogEvent};
use crate::logs::{self, LogContent, LogDir, LogFile};
use crate::privatebin;
use crate::state::AppState;

const EXPORT_FILTER: FileFilter = FileFilter {
    name: "Log",
    extensions: &["log", "txt"],
    default_file_name: "oxisort-log.txt",
};

/// The log watches running right now, by the id the UI chose.
static WATCHES: LazyLock<FileSearches> = LazyLock::new(FileSearches::default);

/// The patterns (case-insensitive regular expressions) that recognize the
/// game's own kinds of log lines.
#[derive(Debug, Serialize, specta::Type)]
pub struct LogRules {
    pub key_conflicts: Vec<String>,
    pub mod_problems: Vec<String>,
    pub known_issues: Vec<KnownIssue>,
    /// Lines at error level when the game marks levels itself; else the generic words.
    pub error_level: Option<String>,
    pub warning_level: Option<String>,
    /// Paths whose `folder` group ends a mod's folder path (`GameAdapter::log_mod_folders`).
    // `default` keeps it optional in the UI's rule literals (tests, fallbacks).
    #[serde(default)]
    pub mod_folders: Vec<String>,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct KnownIssue {
    pub id: String,
    pub pattern: String,
}

/// The game's log files, newest first.
#[tauri::command]
#[specta::specta]
pub async fn list_logs(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<LogFile>, CommandError> {
    let dir = log_dir(&state, &game_id)?;
    blocking(move || logs::list(&dir)).await
}

/// One of the files [`list_logs`] returns. Only its end if it is very large.
#[tauri::command]
#[specta::specta]
pub async fn read_log(
    state: State<'_, AppState>,
    game_id: String,
    name: String,
) -> Result<LogContent, CommandError> {
    let dir = log_dir(&state, &game_id)?;
    blocking(move || logs::read(&dir, &name)).await?
}

#[tauri::command]
#[specta::specta]
pub fn log_rules(state: State<'_, AppState>, game_id: String) -> Result<LogRules, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let rules = adapter.log_rules();
    let owned = |patterns: &[&str]| patterns.iter().map(|pattern| (*pattern).into()).collect();
    Ok(LogRules {
        key_conflicts: owned(rules.key_conflicts),
        mod_problems: owned(rules.mod_problems),
        known_issues: rules
            .known_issues
            .iter()
            .map(|issue| KnownIssue {
                id: issue.id.into(),
                pattern: issue.pattern.into(),
            })
            .collect(),
        error_level: rules.error_level.map(String::from),
        warning_level: rules.warning_level.map(String::from),
        mod_folders: owned(adapter.log_mod_folders()),
    })
}

/// Starts following the log `name` from byte `offset` (a [`read_log`] result's
/// `offset`) and returns at once. The lines written since arrive on
/// `on_event`; `watch_id` (chosen by the UI) names the watch for
/// [`stop_log_watch`].
#[tauri::command]
#[specta::specta]
pub fn watch_log(
    state: State<'_, AppState>,
    game_id: String,
    name: String,
    watch_id: String,
    offset: u64,
    on_event: Channel<LogEvent>,
) -> Result<(), CommandError> {
    let path = logs::resolve(&log_dir(&state, &game_id)?, &name)?;
    let cancel = WATCHES.begin(&watch_id)?;
    thread::spawn(move || {
        log_watch::watch(&path, offset, &cancel, &mut |event| {
            on_event.send(event).is_ok()
        });
        WATCHES.finish(&watch_id);
    });
    Ok(())
}

/// Stops the watch `watch_id`. Does nothing if it already ended.
#[tauri::command]
#[specta::specta]
pub fn stop_log_watch(watch_id: String) {
    WATCHES.cancel(&watch_id);
}

/// Uploads the log `name` (its end, if it is very large) to PrivateBin,
/// encrypted here first, and returns the link that opens it.
#[tauri::command]
#[specta::specta]
pub async fn upload_log(
    state: State<'_, AppState>,
    game_id: String,
    name: String,
) -> Result<String, CommandError> {
    let dir = log_dir(&state, &game_id)?;
    blocking(move || {
        let content = logs::read(&dir, &name)?;
        privatebin::upload(&privatebin::server(), &content.text)
    })
    .await?
}

/// Asks where to save, then writes `text` (the lines the UI shows, already
/// filtered) there. Returns the file's path, or `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn export_log_lines(
    app: AppHandle,
    text: String,
) -> Result<Option<String>, CommandError> {
    let Some(path) = ask_path(app, EXPORT_FILTER, Dialog::Save).await? else {
        return Ok(None);
    };
    let shown = path.display().to_string();
    blocking(move || {
        std::fs::write(&path, text)
            .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
    })
    .await??;
    Ok(Some(shown))
}

pub(crate) fn log_dir(state: &AppState, game_id: &str) -> Result<LogDir, CommandError> {
    let adapter = state.adapter(game_id)?;
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    let path = adapter
        .log_dir(&paths)
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} has no log folder")))?;
    Ok(LogDir {
        path,
        extensions: adapter.log_extensions(),
        crashes: adapter.crash_files(&paths),
    })
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}
