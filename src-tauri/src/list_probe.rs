//! Tests a mod list without playing: the game starts with its own data in a
//! throwaway folder, loads the list plus the adapter's probe mod, and closes
//! itself once every mod has loaded. Its log then says which mods failed.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use oxisort_core::{GameAdapter, GamePaths, InstanceData, ListProbe, Mod};
use regex::RegexBuilder;
use serde::Serialize;

use crate::commands::launch::launch_command;
use crate::error::CommandError;
use crate::game_process;
use crate::launch_options::with_managed_args;
use crate::log_analysis::{self, Entry, Level, LogMod, Matcher};
use crate::logs::{self, LogContent, LogDir};
use crate::mod_actions::files::copy_folder;
use crate::separate_version::seed_config;
use crate::settings::{self, GameSettings};
use crate::state::AppState;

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
    /// Ids of the list the game didn't load (not installed, not for this
    /// version, a missing dependency…). Only when it reached the end.
    pub not_loaded: Vec<String>,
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

/// A test of one game or instance, taken from Oxisort's state so it can run
/// on another thread: the game, and its `list-test` folder.
pub struct ProbeSetup {
    adapter: Arc<dyn GameAdapter>,
    settings: GameSettings,
    paths: GamePaths,
    mods: Vec<Mod>,
    dir: PathBuf,
    running: bool,
}

/// What testing the list of `key` (a game or instance) needs.
pub fn setup(state: &AppState, key: &str) -> Result<ProbeSetup, CommandError> {
    let (paths, mods) = state.with_game(key, |game| (game.paths.clone(), game.mods.clone()))?;
    Ok(ProbeSetup {
        adapter: state.adapter(key)?,
        settings: settings::load(&state.config_dir, key),
        paths,
        mods,
        dir: state.config_dir.join(key).join("list-test"),
        running: state.running.is_running(key),
    })
}

impl ProbeSetup {
    /// Tests `ids` (the active list, in load order, saved or not). Refuses
    /// while the game runs; waits for the game otherwise.
    pub fn run(self, ids: &[String]) -> Result<ProbeReport, CommandError> {
        let executable = self.adapter.executable(&self.paths);
        if self.running || executable.is_some_and(|exe| game_process::executable_is_running(&exe)) {
            return Err(CommandError::Unavailable(
                "close the game before testing the list".into(),
            ));
        }
        let game = ProbeGame {
            adapter: self.adapter.as_ref(),
            settings: &self.settings,
            paths: &self.paths,
            mods: &self.mods,
        };
        run(&game, &self.dir, ids, TIMEOUT)
    }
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
    Ok(report(game, dir, &probe, ids, outcome, seconds))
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
    ids: &[String],
    outcome: ProbeOutcome,
    seconds: u32,
) -> ProbeReport {
    let log = read_log(game, &dir.join(&probe.log_file));
    let entries = log
        .as_ref()
        .map(|content| log_entries(game, content))
        .unwrap_or_default();
    let not_loaded = match &log {
        // A cut log may have lost the start, where the game names what it loads.
        Some(content) if outcome == ProbeOutcome::Loaded && !content.truncated => {
            not_loaded(&content.text, probe.loaded_pattern, ids)
        }
        _ => Vec::new(),
    };
    let (mods_with_errors, errors) = summarize(&entries);
    ProbeReport {
        outcome,
        seconds,
        mods_with_errors,
        errors,
        not_loaded,
        folder: dir.display().to_string(),
    }
}

/// The mods errors name, and the distinct errors, most frequent first.
fn summarize(entries: &[Entry]) -> (Vec<ModErrors>, Vec<ProbeError>) {
    let count = |value: usize| u32::try_from(value).unwrap_or(u32::MAX);
    let mods = log_analysis::mods_with_errors(entries)
        .into_iter()
        .map(|(id, errors)| ModErrors {
            id,
            errors: count(errors),
        })
        .collect();
    let errors = log_analysis::problems(entries)
        .into_iter()
        .filter(|problem| problem.level == Level::Error)
        .take(ERRORS_SHOWN)
        .map(|problem| ProbeError {
            text: problem.text,
            count: count(problem.count),
            mods: problem.mods,
        })
        .collect();
    (mods, errors)
}

/// The ids of `ids` that no line of `log` matching `pattern` names.
fn not_loaded(log: &str, pattern: &str, ids: &[String]) -> Vec<String> {
    let Ok(regex) = RegexBuilder::new(pattern).multi_line(true).build() else {
        return Vec::new();
    };
    let loaded: HashSet<&str> = regex
        .captures_iter(log)
        .filter_map(|found| found.get(1))
        .map(|id| id.as_str())
        .collect();
    ids.iter()
        .filter(|id| !loaded.contains(id.as_str()))
        .cloned()
        .collect()
}

/// The game's log (its end, if it is very large); none if it is missing.
fn read_log(game: &ProbeGame, log: &Path) -> Option<LogContent> {
    let (folder, name) = (log.parent()?, log.file_name()?);
    let source = LogDir {
        path: folder.to_path_buf(),
        extensions: game.adapter.log_extensions(),
        crashes: None,
    };
    logs::read(&source, &name.to_string_lossy()).ok()
}

/// The log read the way the Log tab reads it.
fn log_entries(game: &ProbeGame, content: &LogContent) -> Vec<Entry> {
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
