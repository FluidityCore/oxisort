use tauri::State;

use crate::error::CommandError;
use crate::game_process;
use crate::state::AppState;

/// Whether the game's executable or Oxisort's own launched child is alive.
#[tauri::command]
#[specta::specta]
pub async fn is_game_running(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<bool, CommandError> {
    if state.running.is_running(&game_id) {
        return Ok(true);
    }
    let Ok(adapter) = state.adapter(&game_id) else {
        return Ok(false);
    };
    let Ok(paths) = state.with_game(&game_id, |game| game.paths.clone()) else {
        return Ok(false);
    };
    let Some(executable) = adapter.executable(&paths) else {
        return Ok(false);
    };
    Ok(tauri::async_runtime::spawn_blocking(move || {
        game_process::executable_is_running(&executable)
    })
    .await
    .unwrap_or(false))
}
