//! Tests a mod list without playing: the game starts with its own data in a
//! throwaway folder, loads the list plus the adapter's probe mod, and closes
//! itself once every mod has loaded. Its log then says which mods failed.

use std::fs;
use std::path::Path;
use std::process::{Child, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use oxisort_core::{GameAdapter, GamePaths, InstanceData, ListProbe, Mod};
use serde::Serialize;

use crate::commands::launch::launch_command;
use crate::error::CommandError;
use crate::launch_options::with_managed_args;
use crate::log_analysis::{self, Entry, Level, LogMod, Matcher};
use crate::logs::{self, LogDir};
use crate::mod_actions::files::copy_folder;
use crate::separate_version::seed_config;
use crate::settings::{self, GameSettings};

/// How long the game may take to load the list before Oxisort closes it.
pub const TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// Distinct errors returned, most frequent first.
const ERRORS_SHOWN: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum ProbeOutcome {
    /// The game loaded every mod and closed itself.
    Loaded,
    /// The game closed before it finished loading (a crash, or closed by hand).
    Closed,
    /// Oxisort closed the game after [`TIMEOUT`].
    TimedOut,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct ModErrors {
    /// A mod id, or `label:<text>` for a name the log gives that isn't a mod.
    pub id: String,
    pub errors: u32,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct ProbeError {
    pub text: String,
    pub count: u32,
    pub mods: Vec<String>,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct ProbeReport {
    pub outcome: ProbeOutcome,
    pub seconds: u32,
    pub mods_with_errors: Vec<ModErrors>,
    pub errors: Vec<ProbeError>,
    /// The folder the test ran in; it keeps the game's log until the next test.
    pub folder: String,
}

/// The game a list is tested on, as Oxisort knows it.
pub struct ProbeGame<'a> {
    pub adapter: &'a dyn GameAdapter,
    pub settings: &'a GameSettings,
    pub paths: &'a GamePaths,
    pub mods: &'a [Mod],
}

/// Tests `ids` (the active list, in load order) in `dir`, emptied first.
pub fn run(
    game: &ProbeGame,
    dir: &Path,
    ids: &[String],
    timeout: Duration,
) -> Result<ProbeReport, CommandError> {
    let unsupported = || CommandError::Unavailable("this game can't test a mod list".into());
    let probe = game.adapter.list_probe().ok_or_else(unsupported)?;
    let layout = game.adapter.instance_data(dir).ok_or_else(unsupported)?;
    let paths = prepare(game, dir, &layout, &probe, ids)?;
    let started = Instant::now();
    let exited = launch_and_wait(game, &layout, &paths, ids, timeout)?;
    let outcome = if dir.join(&probe.ready_file).is_file() {
        ProbeOutcome::Loaded
    } else if exited {
        ProbeOutcome::Closed
    } else {
        ProbeOutcome::TimedOut
    };
    let seconds = u32::try_from(started.elapsed().as_secs()).unwrap_or(u32::MAX);
    Ok(report(game, dir, &probe, outcome, seconds))
}

/// The test folder with the game's config, the active mods that live in the
/// game's own folders, the probe mod and the list. Returns the paths it uses.
fn prepare(
    game: &ProbeGame,
    dir: &Path,
    layout: &InstanceData,
    probe: &ListProbe,
    ids: &[String],
) -> Result<GamePaths, CommandError> {
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(|error| file_error(dir, error))?;
    }
    fs::create_dir_all(dir).map_err(|error| file_error(dir, error))?;
    if let Some(config) = game.paths.config_dir.as_deref() {
        seed_config(config, layout)?;
    }
    copy_own_mods(game.mods, ids, layout)?;
    for (name, text) in &probe.files {
        write_file(&dir.join(name), text)?;
    }
    let mut settings = game.settings.clone();
    settings.private_data_dir = Some(dir.to_path_buf());
    let paths = settings::resolve_paths(game.adapter, &settings)?;
    let mut list = ids.to_vec();
    list.push(probe.mod_id.clone());
    game.adapter.write_active(&paths, &list)?;
    Ok(paths)
}

/// Copies each active mod from a root the test folder replaces (e.g. local
/// mods) into that folder's own root. Shared roots like the Workshop stay put.
// ponytail: copies whole folders; links would avoid it if large local mods make tests slow.
fn copy_own_mods(mods: &[Mod], ids: &[String], layout: &InstanceData) -> Result<(), CommandError> {
    for found in mods.iter().filter(|found| ids.contains(&found.id.id)) {
        let Some(root) = layout
            .mod_roots
            .iter()
            .find(|root| root.label == found.source)
        else {
            continue;
        };
        let Some(folder) = found.path.file_name() else {
            continue;
        };
        let target = root.path.join(folder);
        if target.exists() {
            continue;
        }
        fs::create_dir_all(&root.path).map_err(|error| file_error(&root.path, error))?;
        copy_folder(&found.path, &target).map_err(|error| file_error(&found.path, error))?;
    }
    Ok(())
}

fn write_file(path: &Path, text: &str) -> Result<(), CommandError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| file_error(parent, error))?;
    }
    fs::write(path, text).map_err(|error| file_error(path, error))
}

/// Starts the game directly with the test folder's arguments and the user's
/// launch options. True if it exited by itself before `timeout`.
fn launch_and_wait(
    game: &ProbeGame,
    layout: &InstanceData,
    paths: &GamePaths,
    ids: &[String],
    timeout: Duration,
) -> Result<bool, CommandError> {
    let program = game.adapter.executable(paths).ok_or_else(|| {
        CommandError::GameNotFound(format!(
            "no game executable found in {}",
            paths.game_dir.display()
        ))
    })?;
    let launch = with_managed_args(&game.settings.launch_args, &layout.launch_args);
    let mut args = game.adapter.launch_args(paths, ids);
    args.extend(launch.args.iter().cloned());
    let mut command = launch_command(&program, &args, cfg!(target_os = "macos"), &launch);
    let mut child = command
        .current_dir(program.parent().unwrap_or(&paths.game_dir))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| file_error(&program, error))?;
    wait(&mut child, timeout).map_err(|error| file_error(&program, error))
}

/// Waits for `child` to exit; past `timeout` it is killed and this returns false.
fn wait(child: &mut Child, timeout: Duration) -> std::io::Result<bool> {
    let deadline = Instant::now() + timeout;
    loop {
        if child.try_wait()?.is_some() {
            return Ok(true);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(false);
        }
        thread::sleep(Duration::from_millis(500));
    }
}

fn report(
    game: &ProbeGame,
    dir: &Path,
    probe: &ListProbe,
    outcome: ProbeOutcome,
    seconds: u32,
) -> ProbeReport {
    let entries = log_entries(game, &dir.join(&probe.log_file));
    let count = |value: usize| u32::try_from(value).unwrap_or(u32::MAX);
    let mods_with_errors = log_analysis::mods_with_errors(&entries)
        .into_iter()
        .map(|(id, errors)| ModErrors {
            id,
            errors: count(errors),
        })
        .collect();
    let errors = log_analysis::problems(&entries)
        .into_iter()
        .filter(|problem| problem.level == Level::Error)
        .take(ERRORS_SHOWN)
        .map(|problem| ProbeError {
            text: problem.text,
            count: count(problem.count),
            mods: problem.mods,
        })
        .collect();
    ProbeReport {
        outcome,
        seconds,
        mods_with_errors,
        errors,
        folder: dir.display().to_string(),
    }
}

/// The game's log read the way the Log tab reads it; none if it is missing.
fn log_entries(game: &ProbeGame, log: &Path) -> Vec<Entry> {
    let (Some(folder), Some(name)) = (log.parent(), log.file_name()) else {
        return Vec::new();
    };
    let source = LogDir {
        path: folder.to_path_buf(),
        extensions: game.adapter.log_extensions(),
        crashes: None,
    };
    let Ok(content) = logs::read(&source, &name.to_string_lossy()) else {
        return Vec::new();
    };
    let mods: Vec<LogMod> = game
        .mods
        .iter()
        .map(|found| LogMod {
            id: found.id.id.clone(),
            name: found.name.clone(),
        })
        .collect();
    let matcher = Matcher::new(&game.adapter.log_rules(), &mods);
    log_analysis::entries(&content.text, content.first_line, &matcher)
}

fn file_error(path: &Path, error: std::io::Error) -> CommandError {
    CommandError::File(format!("{}: {error}", path.display()))
}

#[cfg(test)]
#[path = "list_probe_tests.rs"]
mod tests;
