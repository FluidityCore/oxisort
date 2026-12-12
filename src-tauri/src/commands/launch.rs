use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, Stdio};

use oxisort_core::{GameAdapter, GamePaths, Mod};
use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::launch_options::{LaunchCommand, parse_launch, steam_url};
use crate::saves_backup;
use crate::settings;
use crate::state::AppState;
use crate::url::open_url;

/// Starts the game as the game's settings say: through Steam, or from its
/// folder unless the copy Oxisort started is still running. The user's
/// arguments go after the adapter's; their variables and wrapper only apply to
/// a direct launch, since Steam takes just the arguments. Doesn't wait for the
/// game to exit. Returns the active ids left out because they aren't
/// installed (see [`list_arguments`]).
#[tauri::command]
#[specta::specta]
pub fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<String>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let options = settings::load(&state.config_dir, &game_id);
    let paths = settings::resolve_paths(adapter.as_ref(), &options)?;
    let (active, mods) =
        crate::active_list::synchronize(&state.config_dir, &game_id, adapter.as_ref(), &paths)?;
    let (list, left_out) = list_arguments(adapter.as_ref(), &paths, &active, &mods);
    let (args, launch) = launch_arguments(adapter.as_ref(), &options, list);
    let launched = if via_steam(&options) {
        launch_via_steam(&app, &state, &game_id, adapter.as_ref(), &paths, &args)
    } else {
        launch_directly(&state, &game_id, adapter.as_ref(), &paths, &args, &launch)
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
    launched.map(|()| left_out)
}

/// The adapter's arguments for `active` without the ids no installed mod has,
/// and those ids. A game that takes its list on the command line would try to
/// load them; for one that reads its own list file, which skips them, the
/// arguments stay the same and nothing counts as left out.
pub(crate) fn list_arguments(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    active: &[String],
    mods: &[Mod],
) -> (Vec<String>, Vec<String>) {
    let installed: HashSet<&str> = mods.iter().map(|found| found.id.id.as_str()).collect();
    let (kept, missing): (Vec<String>, Vec<String>) = active
        .iter()
        .cloned()
        .partition(|id| installed.contains(id.as_str()));
    let args = adapter.launch_args(paths, &kept);
    if missing.is_empty() || adapter.launch_args(paths, active) == args {
        return (args, Vec::new());
    }
    (args, missing)
}

/// The adapter's `args`, then the user's.
fn launch_arguments(
    adapter: &dyn GameAdapter,
    options: &settings::GameSettings,
    mut args: Vec<String>,
) -> (Vec<String>, LaunchCommand) {
    let mut launch = parse_launch(&crate::separate_version::launch_options(
        adapter,
        options,
        &options.launch_args,
    ));
    args.append(&mut launch.args);
    (args, launch)
}

fn via_steam(options: &settings::GameSettings) -> bool {
    options.launch_via_steam && options.private_data_dir.is_none()
}

fn launch_directly(
    state: &AppState,
    game_id: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    args: &[String],
    launch: &LaunchCommand,
) -> Result<(), CommandError> {
    let program = adapter.executable(paths).ok_or_else(|| {
        CommandError::GameNotFound(format!(
            "no game executable found in {}",
            paths.game_dir.display()
        ))
    })?;
    // The game logs to its own files; its console output would otherwise
    // stream into Oxisort's and keep its handles open.
    state.running.start_tracked(&state.config_dir, game_id, || {
        let mut command = launch_command(&program, args, cfg!(target_os = "macos"), launch);
        // From the executable's own folder: Bannerlord's lives in bin/, and the
        // others sit in the game folder, which stays their working directory.
        let started = command
            .current_dir(program.parent().unwrap_or(&paths.game_dir))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        started.map_err(|error| {
            let name = Path::new(command.get_program()).display().to_string();
            CommandError::File(format!("{name}: {error}"))
        })
    })
}

/// Steam starts the game, so there's no child process to track.
fn launch_via_steam(
    app: &AppHandle,
    state: &AppState,
    game_id: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    args: &[String],
) -> Result<(), CommandError> {
    let app_id = adapter.steam_app_id().ok_or_else(|| {
        CommandError::Unavailable(format!("{} isn't on Steam", adapter.display_name()))
    })?;
    open_url(app, &steam_url(app_id, args))?;
    if let Some(program) = adapter.executable(paths) {
        state
            .running
            .watch_external(state.config_dir.clone(), game_id.into(), program);
    }
    Ok(())
}

/// The game's command with the user's variables, and behind their wrapper
/// (`wrapper args... game game_args...`) except on macOS, where wrappers are
/// ignored.
pub(crate) fn launch_command(
    program: &Path,
    game_args: &[String],
    macos: bool,
    launch: &LaunchCommand,
) -> Command {
    let mut command = match launch.wrapper.split_first() {
        Some((wrapper, wrapper_args)) if !macos => {
            let mut command = Command::new(wrapper);
            command.args(wrapper_args).arg(program).args(game_args);
            command
        }
        _ => command_for(program, game_args, macos),
    };
    command.envs(launch.env.iter().map(|(name, value)| (name, value)));
    command
}

/// macOS apps are bundles, started through `open`, which hands everything after
/// `--args` to the game; anything else runs directly with `game_args`.
fn command_for(program: &Path, game_args: &[String], macos: bool) -> Command {
    if macos && program.extension().is_some_and(|ext| ext == "app") {
        let mut open = Command::new("open");
        open.arg("-W").arg(program);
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
    fn private_data_always_launches_directly_even_if_old_settings_request_steam() {
        let options = settings::GameSettings {
            launch_via_steam: true,
            private_data_dir: Some("private".into()),
            ..settings::GameSettings::default()
        };
        assert!(!via_steam(&options));
    }

    fn fake_game(base: &Path) {
        let name = if cfg!(windows) {
            "RimWorldWin64.exe"
        } else if cfg!(target_os = "macos") {
            "RimWorldMac.app"
        } else {
            "RimWorldLinux"
        };
        let shell = if cfg!(windows) {
            std::env::var_os("COMSPEC").unwrap()
        } else {
            "/bin/sh".into()
        };
        std::fs::copy(shell, base.join(name)).unwrap();
    }

    #[test]
    fn a_fake_executable_receives_environment_and_private_data_arguments() {
        let base = std::env::temp_dir().join(format!("oxisort-fake-launch-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        fake_game(&base);
        let adapter = oxisort_rimworld::RimWorld;
        let paths = oxisort_rimworld::paths_for_game(base.clone(), None);
        let program = adapter.executable(&paths).unwrap();
        let managed = adapter
            .instance_data(&base.join("own data"))
            .unwrap()
            .launch_args;
        let text = if cfg!(windows) {
            r#"OXISORT_TEST=fixture %command% /d /c echo %OXISORT_TEST%"#
        } else {
            r#"OXISORT_TEST=fixture %command% -c 'printf "%s %s" "$OXISORT_TEST" "$1"' fake"#
        };
        let launch = crate::launch_options::with_managed_args(text, &managed);
        let mut command = launch_command(&program, &launch.args, false, &launch);
        let output = command.current_dir(&base).output().unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("fixture"), "{stdout}");
        assert!(stdout.contains(&managed[0]), "{stdout}");
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn a_game_that_reads_its_own_list_file_leaves_nothing_out() {
        let paths = oxisort_rimworld::paths_for_game("game".into(), None);
        let ids = vec!["test.mod.gone".to_string()];
        let (args, left_out) = list_arguments(&oxisort_rimworld::RimWorld, &paths, &ids, &[]);
        assert!(args.is_empty());
        assert!(left_out.is_empty());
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
        assert_eq!(args_of(&command), ["-W", "Game.app", "--args", "-modlist"]);
    }

    #[test]
    fn app_bundles_without_args_skip_args_flag() {
        let command = command_for(Path::new("Game.app"), &[], true);
        assert_eq!(args_of(&command), ["-W", "Game.app"]);
    }

    fn launch(env: &[(&str, &str)], wrapper: &[&str]) -> LaunchCommand {
        parse_launch(&format!(
            "{} {} %command%",
            env.iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join(" "),
            wrapper.join(" ")
        ))
    }

    #[test]
    fn a_wrapper_starts_the_game_with_its_arguments() {
        let args = vec!["-a".to_string()];
        let command = launch_command(
            Path::new("Game.exe"),
            &args,
            false,
            &launch(&[], &["gamemoderun", "-x"]),
        );
        assert_eq!(command.get_program(), "gamemoderun");
        assert_eq!(args_of(&command), ["-x", "Game.exe", "-a"]);
    }

    #[test]
    fn variables_reach_the_process() {
        let command = launch_command(
            Path::new("Game.exe"),
            &[],
            false,
            &launch(&[("A", "1")], &[]),
        );
        assert_eq!(command.get_program(), "Game.exe");
        let envs: Vec<_> = command.get_envs().collect();
        assert_eq!(envs, [(OsStr::new("A"), Some(OsStr::new("1")))]);
    }

    #[test]
    fn macos_ignores_the_wrapper_and_keeps_the_variables() {
        let command = launch_command(
            Path::new("Game.app"),
            &[],
            true,
            &launch(&[("A", "1")], &["gamemoderun"]),
        );
        assert_eq!(command.get_program(), "open");
        assert_eq!(args_of(&command), ["-W", "Game.app"]);
        assert_eq!(command.get_envs().count(), 1);
    }

    #[test]
    fn app_bundles_run_directly_off_macos() {
        let command = command_for(Path::new("Game.app"), &[], false);
        assert_eq!(command.get_program(), "Game.app");
    }
}
