use tauri::State;

use crate::error::CommandError;
use crate::game_process;
use crate::list_probe::{self, ProbeGame, ProbeReport};
use crate::settings;
use crate::state::AppState;

/// Tests `ids` (the active list, in load order, saved or not) by starting the
/// game in a throwaway folder until it has loaded every mod. Waits for the game.
#[tauri::command]
#[specta::specta]
pub async fn test_mod_list(
    state: State<'_, AppState>,
    game_id: String,
    ids: Vec<String>,
) -> Result<ProbeReport, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let options = settings::load(&state.config_dir, &game_id);
    let (paths, mods) =
        state.with_game(&game_id, |game| (game.paths.clone(), game.mods.clone()))?;
    let running = state.running.is_running(&game_id);
    let dir = state.config_dir.join(&game_id).join("list-test");
    tauri::async_runtime::spawn_blocking(move || {
        let executable = adapter.executable(&paths);
        if running || executable.is_some_and(|exe| game_process::executable_is_running(&exe)) {
            return Err(CommandError::Unavailable(
                "close the game before testing the list".into(),
            ));
        }
        let game = ProbeGame {
            adapter: adapter.as_ref(),
            settings: &options,
            paths: &paths,
            mods: &mods,
        };
        list_probe::run(&game, &dir, &ids, list_probe::TIMEOUT)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}
