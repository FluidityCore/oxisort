use std::path::PathBuf;

use tauri::State;

use crate::error::CommandError;
use crate::logs::{self, LogContent, LogFile};
use crate::state::AppState;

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

fn log_dir(state: &AppState, game_id: &str) -> Result<PathBuf, CommandError> {
    let adapter = state.adapter(game_id)?;
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    adapter
        .log_dir(&paths)
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} has no log folder")))
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}
