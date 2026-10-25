use tauri::State;

use crate::game_process;
use crate::state::AppState;

/// Whether the game's executable or Oxisort's own launched child is alive.
#[tauri::command]
#[specta::specta]
pub fn is_game_running(state: State<'_, AppState>, game_id: String) -> bool {
    if state.running.is_running(&game_id) {
        return true;
    }
    let Ok(adapter) = state.adapter(&game_id) else {
        return false;
    };
    let Ok(paths) = state.with_game(&game_id, |game| game.paths.clone()) else {
        return false;
    };
    let Some(executable) = adapter.executable(&paths) else {
        return false;
    };
    game_process::executable_is_running(&executable)
}
