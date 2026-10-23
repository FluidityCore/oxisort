use std::path::Path;
use std::process::{Command, Stdio};

use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;

/// Starts the game from its folder unless the copy Oxisort started is still
/// running. Doesn't wait for it to exit.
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
    // The game logs to its own files; its console output would otherwise
    // stream into Oxisort's and keep its handles open.
    state.running.start(&game_id, || {
        command_for(&program)
            .current_dir(&paths.game_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| CommandError::File(format!("{}: {error}", program.display())))
    })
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
