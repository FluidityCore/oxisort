use std::path::Path;
use std::process::{Command, Stdio};

use oxisort_core::{GameAdapter, GamePaths};
use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::launch_options::{split_args, steam_url};
use crate::saves_backup;
use crate::settings;
use crate::state::AppState;
use crate::url::open_url;

/// Starts the game as the game's settings say: through Steam, or from its
/// folder unless the copy Oxisort started is still running. The user's
/// arguments go after the adapter's. Doesn't wait for the game to exit.
#[tauri::command]
#[specta::specta]
pub fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    let options = settings::load(&state.config_dir, &game_id);
    let active = adapter.read_active(&paths)?.unwrap_or_default();
    let mut args = adapter.launch_args(&paths, &active);
    args.extend(split_args(&options.launch_args));
    let launched = if options.launch_via_steam {
        launch_via_steam(&app, adapter.as_ref(), &args)
    } else {
        launch_directly(&state, &game_id, adapter.as_ref(), &paths, &args)
    };
    if launched.is_ok()
        && let Some(job) = saves_backup::job_for(
            &state.config_dir,
            &game_id,
            &options,
            adapter.as_ref(),
            &paths,
        )
    {
        saves_backup::start(job);
    }
    launched
}

fn launch_directly(
    state: &AppState,
    game_id: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    args: &[String],
) -> Result<(), CommandError> {
    let program = adapter.executable(paths).ok_or_else(|| {
        CommandError::GameNotFound(format!(
            "no game executable found in {}",
            paths.game_dir.display()
        ))
    })?;
    // The game logs to its own files; its console output would otherwise
    // stream into Oxisort's and keep its handles open.
    state.running.start(game_id, || {
        command_for(&program, args, cfg!(target_os = "macos"))
            .current_dir(&paths.game_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| CommandError::File(format!("{}: {error}", program.display())))
    })
}

/// Steam starts the game, so there's no child process to track.
fn launch_via_steam(
    app: &AppHandle,
    adapter: &dyn GameAdapter,
    args: &[String],
) -> Result<(), CommandError> {
    let app_id = adapter.steam_app_id().ok_or_else(|| {
        CommandError::Unavailable(format!("{} isn't on Steam", adapter.display_name()))
    })?;
    open_url(app, &steam_url(app_id, args))
}

/// macOS apps are bundles, started through `open`, which hands everything after
/// `--args` to the game; anything else runs directly with `game_args`.
fn command_for(program: &Path, game_args: &[String], macos: bool) -> Command {
    if macos && program.extension().is_some_and(|ext| ext == "app") {
        let mut open = Command::new("open");
        open.arg(program);
        if !game_args.is_empty() {
            open.arg("--args").args(game_args);
        }
        open
    } else {
        let mut command = Command::new(program);
        command.args(game_args);
        command
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    fn args_of(command: &Command) -> Vec<&OsStr> {
        command.get_args().collect()
    }

    #[test]
    fn game_args_reach_the_executable() {
        let args = vec!["-modlist".to_string(), "a,b".to_string()];
        let command = command_for(Path::new("Game.exe"), &args, false);
        assert_eq!(command.get_program(), "Game.exe");
        assert_eq!(args_of(&command), ["-modlist", "a,b"]);
    }

    #[test]
    fn no_game_args_means_no_arguments() {
        let command = command_for(Path::new("Game.exe"), &[], false);
        assert!(args_of(&command).is_empty());
    }

    #[test]
    fn app_bundles_get_game_args_after_args() {
        let args = vec!["-modlist".to_string()];
        let command = command_for(Path::new("Game.app"), &args, true);
        assert_eq!(command.get_program(), "open");
        assert_eq!(args_of(&command), ["Game.app", "--args", "-modlist"]);
    }

    #[test]
    fn app_bundles_without_args_skip_args_flag() {
        let command = command_for(Path::new("Game.app"), &[], true);
        assert_eq!(args_of(&command), ["Game.app"]);
    }

    #[test]
    fn app_bundles_run_directly_off_macos() {
        let command = command_for(Path::new("Game.app"), &[], false);
        assert_eq!(command.get_program(), "Game.app");
    }
}
