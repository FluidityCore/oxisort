use std::path::Path;
use std::process::Command;

use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;

/// Starts the game from its folder. Doesn't wait for it to exit.
#[tauri::command]
#[specta::specta]
pub fn launch_game(state: State<'_, AppState>, game_id: String) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    let program = adapter.executable(&paths).ok_or_else(|| {
        CommandError::GameNotFound(format!(
            "no game executable found in {}",
            paths.game_dir.display()
        ))
    })?;
    command_for(&program)
        .current_dir(&paths.game_dir)
        .spawn()
        .map(|_| ())
        .map_err(|error| CommandError::File(format!("{}: {error}", program.display())))
}

/// macOS apps are bundles, started through `open`; anything else runs directly.
fn command_for(program: &Path) -> Command {
    if cfg!(target_os = "macos") && program.extension().is_some_and(|ext| ext == "app") {
        let mut open = Command::new("open");
        open.arg(program);
        open
    } else {
        Command::new(program)
    }
}
