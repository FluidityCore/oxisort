//! Tests a mod list without playing: the game starts with the list and loads
//! it until it says it reached the end (its main menu). Its log then says which
//! mods failed. A game with a probe mod runs with its own data in a throwaway
//! folder and closes itself; one without runs with its own folders, the list on
//! the command line, and Oxisort closes it once its log shows the end.
//!
//! A game whose probe mod can enter a game is also tested past its menu
//! ([`run_world`]): it plays a new game, then starts again and continues it,
//! by itself or step by step as Oxisort asks its server.
//! One whose probe mod measures the game compares lists and options ([`bench`]).

mod bench;

use std::cell::{Cell, OnceCell};
use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use oxisort_core::bench::rounded;
use oxisort_core::{
    GameAdapter, GamePaths, InstanceData, ListProbe, LocalServer, Mod, OptionsFormat, ProbeLog,
    ProbeMod, ProbeModSettings, ProbeOptions, ProbeReady, ProbeStep, ProbeWindows, WorldProbe,
    WorldRound,
};
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};

use crate::commands::launch::launch_command;
use crate::error::CommandError;
use crate::game_process;
use crate::game_windows::{self, WindowOwner};
use crate::launch_options::with_managed_args;
use crate::log_analysis::{self, Entry, Level, LogMod, Matcher};
use crate::logs::{self, LogContent, LogDir};
use crate::memory;
use crate::mod_actions::files::copy_folder;
use crate::separate_version::seed_config;
use crate::settings::{self, GameSettings};
use crate::state::AppState;

pub use bench::{BenchReport, BenchRequest};

/// How long the game may take to load the list before Oxisort closes it.
pub const TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// The same for a measured run, which also has its phases to go through: 100
/// mods took over 6 minutes to enter the world.
const BENCH_TIMEOUT: Duration = Duration::from_secs(20 * 60);
/// How long the game may take to close when asked before it is killed.
const CLOSE_GRACE: Duration = Duration::from_secs(30);
/// How often the game and its log are checked while it loads.
const POLL: Duration = Duration::from_millis(500);
/// A log written this long before the launch still counts as the run's, for
/// file systems that keep coarse modification times.
const LOG_TIME_SLACK: Duration = Duration::from_secs(2);
/// How long the probe mod's server may take to answer one question.
const SERVER_TIMEOUT: Duration = Duration::from_secs(2);
/// Distinct errors returned, most frequent first.
const ERRORS_SHOWN: usize = 20;
const MEGABYTE: f64 = 1024.0 * 1024.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum ProbeOutcome {
    /// The game loaded every mod and reached its main menu.
    Loaded,
    /// The game closed before it finished loading (a crash, or closed by hand).
    Closed,
    /// The game's log or a crash window showed a crash before it finished
    /// loading, and Oxisort closed it.
    Crashed,
    /// The game stopped at a window that waits for the user (see `dialog`),
    /// and Oxisort closed it. In a test inside a game, also a step the game
    /// answered it couldn't take (see the round's `failed_step`).
    Blocked,
    /// Oxisort closed the game after [`TIMEOUT`], or after a step of a test
    /// inside a game went unanswered.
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

/// A mod that said in the log that it turned itself, or a part of it, off.
#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct DisabledMod {
    /// The label the mod gives itself in the log, which isn't always its id.
    pub tag: String,
    /// The installed mod the label names exactly (id, name, or name without spaces).
    pub id: Option<String>,
    /// What the mod said.
    pub text: String,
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
    /// Mods that turned themselves off. Only when it reached the end.
    pub disabled: Vec<DisabledMod>,
    /// Mods that kept loading but turned a part of them off, each message once
    /// and none of `disabled`. Only when it reached the end.
    pub limited: Vec<DisabledMod>,
    /// Ids of the mods whose code the game left out because the user hasn't
    /// approved it: the test says nothing about them.
    pub not_approved: Vec<String>,
    /// Ids of the mods whose code the game runs without asking, but the test
    /// left out to run without asking about the code in `not_approved`: the
    /// test says nothing about them either.
    pub skipped: Vec<String>,
    /// The throwaway folder the test ran in, which keeps the game's log until
    /// the next test. None when the game ran with its own folders.
    pub folder: Option<String>,
    /// The game's log of the test, if it wrote one.
    pub log: Option<String>,
    /// The title the game's window had when the test ended at it (a crash
    /// report, or a question nobody answered).
    pub dialog: Option<String>,
}

/// What a test inside a game asks for besides the list, for a game whose
/// probe mod can play longer (see [`oxisort_core::LongPlay`]).
#[derive(Debug, Default, Deserialize)]
pub struct WorldRequest {
    /// Minutes each round plays; the probe mod's own time without it.
    pub minutes: Option<u32>,
    /// Times the game is continued, each in a start of its own; once without it.
    pub continues: Option<u32>,
    /// Starts the game in its debug mode ([`oxisort_core::WorldProbe::debug_args`]).
    #[serde(default)]
    pub debug: bool,
    /// Stresses the game as each round plays ([`oxisort_core::LongPlay::stress_file`]).
    #[serde(default)]
    pub stress: bool,
}

impl WorldRequest {
    fn asks_for_long_play(&self) -> bool {
        self.minutes.is_some() || self.continues.is_some() || self.stress
    }

    /// Stress only in debug mode, where the player can't die, and for some
    /// minutes, which its phases take.
    fn check_stress(&self) -> Result<(), CommandError> {
        if !self.stress || (self.debug && self.minutes.is_some()) {
            return Ok(());
        }
        Err(CommandError::Unavailable(
            "a test stresses a game only in debug mode, where the player can't die, \
             and playing some minutes"
                .into(),
        ))
    }
}

/// What testing a list inside a game found, one report per start of the game.
#[derive(Debug, Serialize)]
pub struct WorldReport {
    pub new_game: RoundReport,
    /// None when the new game didn't end well: there is nothing to continue.
    pub continue_game: Option<RoundReport>,
    /// The continues after the first one, while each one before ended well.
    /// Left out when there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub more_continues: Vec<RoundReport>,
}

/// `loaded` means the game was played and saved, not just that its menu opened.
#[derive(Debug, Serialize)]
pub struct RoundReport {
    #[serde(flatten)]
    pub report: ProbeReport,
    /// How long the player was in the world. None when they never got there.
    pub played_seconds: Option<u32>,
    /// The step Oxisort asked the game for that ended the round, for a game
    /// whose rounds have steps. Left out when there was none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_step: Option<FailedStep>,
    /// The most memory the game committed in the round, as [`bench`] reads
    /// it. Only in a test that asked for long play, and where it can be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_memory_mb: Option<f64>,
}

/// A step of a round that didn't go through.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FailedStep {
    pub request: String,
    /// What the game answered; None when it didn't answer in time.
    pub reply: Option<String>,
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
        self.start(|game, dir| run(game, dir, ids, TIMEOUT))
    }

    /// Tests `ids` inside a game: a new one, then continuing it as `request`
    /// asks. Refuses and waits like [`ProbeSetup::run`], up to [`TIMEOUT`]
    /// plus the minutes played for each start.
    pub fn run_world(
        self,
        ids: &[String],
        request: &WorldRequest,
    ) -> Result<WorldReport, CommandError> {
        self.start(|game, dir| run_world(game, dir, ids, request, TIMEOUT))
    }

    /// Measures `ids` and the variants of `request`, each in a new game per
    /// run. Refuses and waits like [`ProbeSetup::run`], up to [`BENCH_TIMEOUT`]
    /// for each run.
    pub fn run_bench(
        self,
        ids: &[String],
        request: &BenchRequest,
    ) -> Result<BenchReport, CommandError> {
        self.start(|game, dir| bench::run(game, dir, ids, request, BENCH_TIMEOUT))
    }

    fn start<T>(
        &self,
        test: impl FnOnce(&ProbeGame, &Path) -> Result<T, CommandError>,
    ) -> Result<T, CommandError> {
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
        test(&game, &self.dir)
    }
}

/// How waiting for the game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waited {
    /// It exited by itself.
    Exited,
    /// Its log showed the end of loading, and Oxisort closed it.
    Ready,
    /// Its log showed a crash, and Oxisort killed it.
    Crashed,
    /// It showed a window that waits for the user, and Oxisort killed it.
    Window(Stopper),
    /// Oxisort killed it after the timeout.
    TimedOut,
}

/// What the run's log, or the game's windows, show so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seen {
    Nothing,
    /// The end of loading.
    Ready,
    /// A crash in the log, before the end of loading.
    Crashed,
    /// A window that waits for the user.
    Window(Stopper),
}

/// A window of the game that stops the test (see [`ProbeWindows`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stopper {
    /// The start of its title, as the probe gives it.
    title: &'static str,
    /// The process showing it.
    pid: u32,
    /// A crash report, rather than a question.
    crash: bool,
}

/// What the test's run left behind, for the report.
struct Ran {
    outcome: ProbeOutcome,
    seconds: u32,
    /// The game's log of the run.
    log: Option<PathBuf>,
    /// The throwaway folder, for a game that ran in one.
    folder: Option<PathBuf>,
    /// The title of the window the run stopped at.
    dialog: Option<&'static str>,
    /// The probe server's reply naming the mods the game runs, for a probe that asks.
    loaded: Option<String>,
}

/// Tests `ids` (the active list, in load order) in `dir`, emptied first, or
/// with the game's own folders when the game's probe needs no private data.
pub fn run(
    game: &ProbeGame,
    dir: &Path,
    ids: &[String],
    timeout: Duration,
) -> Result<ProbeReport, CommandError> {
    let probe = game.adapter.list_probe().ok_or_else(unsupported)?;
    let place = place(game, dir, &probe, ids)?;
    test(&RunLog::new(game, dir, &probe), &place, ids, timeout)
}

fn unsupported() -> CommandError {
    CommandError::Unavailable("this game can't test a mod list".into())
}

/// Tests `ids` inside a game in `dir`, emptied first: a new one, then
/// continuing the save it left there as `request` asks. Each start may take
/// `timeout` plus the minutes it plays.
pub fn run_world(
    game: &ProbeGame,
    dir: &Path,
    ids: &[String],
    request: &WorldRequest,
    timeout: Duration,
) -> Result<WorldReport, CommandError> {
    let world = world_probe(game, request)?;
    let probe = &world.new_game.probe;
    let mut place = place(game, dir, probe, ids)?;
    place
        .managed
        .extend(asked_args(&world, request).iter().cloned());
    set_all_options(dir, &world.options)?;
    write_probe_mod_settings(game, dir, probe, world.probe_mod_settings.as_ref())?;
    write_minutes(dir, &world, request.minutes)?;
    write_stress(dir, &world, request.stress)?;
    let play_time = Duration::from_secs(60 * u64::from(request.minutes.unwrap_or(0)));
    let continues = request.continues.map_or(1, |continues| continues as usize);
    let long = request.asks_for_long_play();
    in_turn(&world, continues, |name, round| {
        let watch = RunLog {
            round: Some(round),
            ..RunLog::new(game, dir, &round.probe)
        };
        let report = test(&watch, &place, ids, timeout + play_time)?;
        Ok(RoundReport {
            report: keep_log(report, dir, name),
            played_seconds: watch.played_seconds(),
            failed_step: watch.failed_step().cloned(),
            peak_memory_mb: watch.peak_memory_mb().filter(|_| long).map(rounded),
        })
    })
}

/// The game's world probe, if it can play what `request` asks for.
fn world_probe(game: &ProbeGame, request: &WorldRequest) -> Result<WorldProbe, CommandError> {
    request.check_stress()?;
    let world = game.adapter.world_probe();
    let long_play = world.as_ref().and_then(|world| world.long_play.as_ref());
    if request.asks_for_long_play() && long_play.is_none() {
        return Err(CommandError::Unavailable(format!(
            "{} can't play a test inside a game for some minutes or continue it more times: \
             only Project Zomboid can",
            game.adapter.display_name()
        )));
    }
    let can_debug = world
        .as_ref()
        .is_some_and(|world| !world.debug_args.is_empty());
    if request.debug && !can_debug {
        return Err(CommandError::Unavailable(format!(
            "{} can't start a test inside a game in debug mode: only Project Zomboid can",
            game.adapter.display_name()
        )));
    }
    let most = 1 + long_play.map_or(0, |long| long.more_continues.len());
    if request
        .continues
        .is_some_and(|continues| continues as usize > most)
    {
        return Err(CommandError::Unavailable(format!(
            "a test continues a {} game at most {most} times",
            game.adapter.display_name()
        )));
    }
    world.ok_or_else(|| {
        CommandError::Unavailable("this game can't test a mod list inside a game".into())
    })
}

/// The arguments `request` adds to each start of the game.
fn asked_args<'a>(world: &'a WorldProbe, request: &WorldRequest) -> &'a [String] {
    if request.debug {
        &world.debug_args
    } else {
        &[]
    }
}

/// Tells the probe mod how many minutes each round plays, for a test that asks.
fn write_minutes(dir: &Path, world: &WorldProbe, minutes: Option<u32>) -> Result<(), CommandError> {
    let (Some(long), Some(minutes)) = (&world.long_play, minutes) else {
        return Ok(());
    };
    let text = minutes.to_string();
    long.minutes_file
        .iter()
        .try_for_each(|file| write_file(&dir.join(file), &text))
}

/// Asks the probe mod to stress the game, for a test that asks.
fn write_stress(dir: &Path, world: &WorldProbe, stress: bool) -> Result<(), CommandError> {
    let Some(long) = world.long_play.as_ref().filter(|_| stress) else {
        return Ok(());
    };
    long.stress_file
        .iter()
        .try_for_each(|file| write_file(&dir.join(file), "stress"))
}

/// Sets the options a test inside a game needs, in its folder's files.
fn set_all_options(dir: &Path, files: &[ProbeOptions]) -> Result<(), CommandError> {
    files.iter().try_for_each(|options| {
        let file = dir.join(&options.file);
        match options.format {
            OptionsFormat::Lines => set_options(&file, options.values),
            OptionsFormat::XmlElements(root) => set_xml_options(&file, root, options.values),
        }
    })
}

/// The text of `file`, empty if it's missing.
fn read_or_empty(file: &Path) -> Result<String, CommandError> {
    match fs::read_to_string(file) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(file_error(file, error)),
        found => Ok(found.unwrap_or_default()),
    }
}

/// Sets `values` in a file of `key=value` lines, which keeps its other lines
/// and is created if it's missing.
fn set_options(file: &Path, values: &[(&str, &str)]) -> Result<(), CommandError> {
    let text = read_or_empty(file)?;
    let sets = |line: &str| {
        let key = line.split_once('=').map(|(key, _)| key.trim());
        values.iter().any(|(set, _)| key == Some(*set))
    };
    let kept = text.lines().filter(|line| !sets(line)).map(str::to_string);
    let set = values.iter().map(|(key, value)| format!("{key}={value}"));
    let lines: Vec<String> = kept.chain(set).collect();
    write_file(file, &(lines.join("\n") + "\n"))
}

/// Sets `values` as `<key>value</key>` elements of the XML root element `root`
/// in `file`, which keeps its other elements and is created if it's missing.
fn set_xml_options(file: &Path, root: &str, values: &[(&str, &str)]) -> Result<(), CommandError> {
    let found = read_or_empty(file)?;
    let end = format!("</{root}>");
    let mut text = if found.contains(&end) {
        found
    } else {
        format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<{root}>\n{end}\n")
    };
    for (key, value) in values {
        text = set_element(&text, &end, key, value);
    }
    write_file(file, &text)
}

/// `text` with its element `key` set to `value`, or with one added before
/// `end` (the root's end tag) if it has none.
fn set_element(text: &str, end: &str, key: &str, value: &str) -> String {
    let element = format!("<{key}>{value}</{key}>");
    let name = regex::escape(key);
    let existing = Regex::new(&format!(r"<{name}\s*/>|<{name}>[^<]*</{name}>")).ok();
    if let Some(found) = existing.as_ref().and_then(|regex| regex.find(text)) {
        return format!(
            "{}{element}{}",
            &text[..found.start()],
            &text[found.end()..]
        );
    }
    let at = text.rfind(end).unwrap_or(text.len());
    format!("{}  {element}\n{}", &text[..at], &text[at..])
}

/// Writes the probe mod's own settings in the test folder `dir`, named after
/// the folder the mod is installed in.
fn write_probe_mod_settings(
    game: &ProbeGame,
    dir: &Path,
    probe: &ListProbe,
    settings: Option<&ProbeModSettings>,
) -> Result<(), CommandError> {
    let folder = installed_probe_mod(game, probe).and_then(|found| found.path.file_name());
    let (Some(settings), Some(folder)) = (settings, folder) else {
        return Ok(());
    };
    let file = settings.file.replace("{folder}", &folder.to_string_lossy());
    write_file(&dir.join(file), settings.text)
}

/// Runs the new game and `continues` rounds that continue it with `run`,
/// given each one's name. Each one needs the save the one before leaves when
/// it ends well.
fn in_turn(
    world: &WorldProbe,
    continues: usize,
    mut run: impl FnMut(&str, &WorldRound) -> Result<RoundReport, CommandError>,
) -> Result<WorldReport, CommandError> {
    let new_game = run("new_game", &world.new_game)?;
    let mut continued: Vec<RoundReport> = Vec::new();
    for (name, round) in continue_rounds(world, continues) {
        let last = continued.last().unwrap_or(&new_game);
        if last.report.outcome != ProbeOutcome::Loaded {
            break;
        }
        continued.push(run(&name, round)?);
    }
    let mut continued = continued.into_iter();
    Ok(WorldReport {
        new_game,
        continue_game: continued.next(),
        more_continues: continued.collect(),
    })
}

/// `continue_game`, then as many more rounds as make `continues`, with their
/// names: `continue_game_2` for the second continue, and so on.
fn continue_rounds(world: &WorldProbe, continues: usize) -> Vec<(String, &WorldRound)> {
    let more = world.long_play.iter().flat_map(|long| &long.more_continues);
    let more = more.take(continues.saturating_sub(1)).enumerate();
    let more = more.map(|(index, round)| (format!("continue_game_{}", index + 2), round));
    let first = ("continue_game".to_string(), &world.continue_game);
    std::iter::once(first).chain(more).collect()
}

/// Keeps a round's log in the test folder `dir` under the round's name: the
/// next start of the game would write over it, and its own would be read as
/// the next's. One in the folder is moved; one in the game's own log folder is
/// copied, as the game moves it aside itself.
fn keep_log(mut report: ProbeReport, dir: &Path, round: &str) -> ProbeReport {
    let kept = report.log.as_deref().map(Path::new).and_then(|log| {
        let kept = dir.join(format!("{round}-{}", log.file_name()?.to_string_lossy()));
        if log.starts_with(dir) {
            fs::rename(log, &kept).ok()?;
        } else {
            fs::copy(log, &kept).ok()?;
        }
        Some(kept.display().to_string())
    });
    report.log = kept.or(report.log);
    report
}

/// Where a test's game runs.
struct Place {
    paths: GamePaths,
    /// The arguments that point the game at the test folder.
    managed: Vec<String>,
    /// The throwaway folder, for a game that keeps its log in one.
    folder: Option<PathBuf>,
}

/// Prepares `dir` for `probe` and `ids`, or the game's own folders when it
/// needs no private data.
fn place(
    game: &ProbeGame,
    dir: &Path,
    probe: &ListProbe,
    ids: &[String],
) -> Result<Place, CommandError> {
    require_probe_mod(game, probe)?;
    let private = probe.needs_private_data();
    let layout = game.adapter.instance_data(dir).filter(|_| private);
    let paths = match &layout {
        Some(layout) => prepare(game, dir, layout, probe, ids)?,
        // The list goes on the command line: the game's own list stays as it is.
        None if !private => game.paths.clone(),
        None => return Err(unsupported()),
    };
    let managed = layout.as_ref().map(|layout| layout.launch_args.clone());
    // The folder is named when it keeps the log; a log kept in the game's own folder says its path.
    let folder = layout
        .filter(|_| matches!(probe.log, ProbeLog::DataFile(_)))
        .map(|_| dir.to_path_buf());
    Ok(Place {
        paths,
        managed: managed.unwrap_or_default(),
        folder,
    })
}

/// Starts the game once in `place` and reports how it went.
fn test(
    watch: &RunLog,
    place: &Place,
    ids: &[String],
    timeout: Duration,
) -> Result<ProbeReport, CommandError> {
    let started = Instant::now();
    let waited = launch_and_wait(watch, place, ids, timeout)?;
    let (outcome, dialog) = ending(watch, waited);
    let ran = Ran {
        outcome,
        seconds: u32::try_from(started.elapsed().as_secs()).unwrap_or(u32::MAX),
        log: watch.path(),
        folder: place.folder.clone(),
        dialog,
        loaded: watch.loaded.get().cloned(),
    };
    Ok(report(watch.game, watch.probe, ids, ran))
}

/// Starts the game and waits for it, watching its log and its windows, and
/// clicking them while it waits for that.
fn launch_and_wait(
    watch: &RunLog,
    place: &Place,
    ids: &[String],
    timeout: Duration,
) -> Result<Waited, CommandError> {
    let mut child = launch(watch.game, &place.managed, &place.paths, ids, watch)?;
    let program = watch.game.adapter.executable(&place.paths);
    let shown = GameProcess {
        pid: child.id(),
        image: program
            .and_then(|program| Some(program.file_name()?.to_string_lossy().into_owned())),
    };
    let seen = || {
        if watch.waits_for_a_click() {
            shown.click();
        }
        watch.note_memory(&shown);
        match watch.seen() {
            Seen::Nothing => shown
                .stopper(&watch.probe.windows, game_windows::owners)
                .map_or(Seen::Nothing, Seen::Window),
            seen => seen,
        }
    };
    wait(&mut child, timeout, &seen)
        .map_err(|error| CommandError::File(format!("the game: {error}")))
}

/// The launched game, to find the windows it shows.
struct GameProcess {
    pid: u32,
    /// The image name of the game's executable, e.g. `Bannerlord.exe`.
    image: Option<String>,
}

impl GameProcess {
    /// The first of `windows` the game shows, crash reports first, as
    /// `owners` finds the processes showing a window by title.
    fn stopper(
        &self,
        windows: &ProbeWindows,
        owners: impl Fn(&str) -> Vec<WindowOwner>,
    ) -> Option<Stopper> {
        let crash = windows.crash.iter().map(|title| (*title, true));
        let prompt = windows.prompt.iter().map(|title| (*title, false));
        crash.chain(prompt).find_map(|(title, crash)| {
            let owner = owners(title).into_iter().find(|owner| self.owns(owner))?;
            Some(Stopper {
                title,
                pid: owner.pid,
                crash,
            })
        })
    }

    /// Clicks the launched process's windows or, if it has none, those of the
    /// process with the game's image name: the game under a wrapper.
    fn click(&self) {
        if !game_windows::click(self.pid) {
            let image = self.image.as_deref().map(Path::new);
            image
                .and_then(game_process::running_pid)
                .map(game_windows::click);
        }
    }

    /// The process running the game: the one with its image name, as the
    /// launched one may be a wrapper.
    fn running_pid(&self) -> u32 {
        let image = self.image.as_deref().map(Path::new);
        image
            .and_then(game_process::running_pid)
            .unwrap_or(self.pid)
    }

    /// The launched process, or one with the game's image name: the game
    /// under a wrapper. Oxisort doesn't test while the game already runs.
    fn owns(&self, owner: &WindowOwner) -> bool {
        owner.pid == self.pid
            || self
                .image
                .as_deref()
                .is_some_and(|image| owner.image.eq_ignore_ascii_case(image))
    }
}

/// How the run ended, and the question it stopped at: a window, or one the
/// log shows the game still waited on when the time ran out.
fn ending(watch: &RunLog, waited: Waited) -> (ProbeOutcome, Option<&'static str>) {
    if let Some(failed) = watch.failed_step() {
        let outcome = if failed.reply.is_some() {
            ProbeOutcome::Blocked
        } else {
            ProbeOutcome::TimedOut
        };
        return (outcome, None);
    }
    let outcome = outcome(watch, waited);
    match waited {
        Waited::Window(stopper) => (outcome, Some(stopper.title)),
        _ if outcome == ProbeOutcome::TimedOut => match watch.unanswered() {
            Some(dialog) => (ProbeOutcome::Blocked, Some(dialog)),
            None => (outcome, None),
        },
        _ => (outcome, None),
    }
}

fn outcome(watch: &RunLog, waited: Waited) -> ProbeOutcome {
    let seen = match waited {
        Waited::Ready => Seen::Ready,
        Waited::Crashed => Seen::Crashed,
        Waited::Window(stopper) => Seen::Window(stopper),
        // The game may have written it between the last check and its exit.
        Waited::Exited | Waited::TimedOut => watch.seen(),
    };
    // A game played and then stuck while it saves and closes isn't saved.
    let stuck = watch.round.is_some() && waited == Waited::TimedOut;
    if seen == Seen::Ready || (watch.ready_file_written() && !stuck) {
        ProbeOutcome::Loaded
    } else if let Seen::Window(stopper) = seen {
        if stopper.crash {
            ProbeOutcome::Crashed
        } else {
            ProbeOutcome::Blocked
        }
    } else if seen == Seen::Crashed {
        ProbeOutcome::Crashed
    } else if waited == Waited::Exited {
        ProbeOutcome::Closed
    } else {
        ProbeOutcome::TimedOut
    }
}

/// Where a run writes its log and says it reached the end, found as it goes.
struct RunLog<'a> {
    game: &'a ProbeGame<'a>,
    probe: &'a ListProbe,
    /// The round `probe` is for, in a test inside a game.
    round: Option<&'a WorldRound>,
    dir: &'a Path,
    /// The game's log folder, for logs kept there.
    log_dir: Option<PathBuf>,
    /// Logs modified before this, in milliseconds since the epoch, are older runs'.
    since_ms: u64,
    /// The probe server's answer to its `loaded_request`, once the game has loaded.
    loaded: OnceCell<String>,
    /// What the round's steps did, once the game has loaded, for a round that has them.
    played: OnceCell<Played>,
    memory: PeakMemory,
}

/// What a round's steps did.
#[derive(Debug, PartialEq, Eq)]
struct Played {
    /// The step that didn't go through, which ended the round.
    failed: Option<FailedStep>,
    /// From the reply to the first step, which took the player into the
    /// world, to the reply to the last one that went through.
    time: Option<Duration>,
}

/// The most memory the game has committed in a run inside a game.
#[derive(Default)]
struct PeakMemory {
    /// The game's process, looked for once.
    pid: OnceCell<u32>,
    bytes: Cell<Option<u64>>,
}

impl<'a> RunLog<'a> {
    fn new(game: &'a ProbeGame, dir: &'a Path, probe: &'a ListProbe) -> Self {
        let since = SystemTime::now()
            .checked_sub(LOG_TIME_SLACK)
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
        Self {
            game,
            probe,
            round: None,
            dir,
            // The game's own: it may keep its log there even when it runs in the test folder.
            log_dir: game.adapter.log_dir(game.paths),
            since_ms: since.map_or(0, |since| since.as_millis() as u64),
            loaded: OnceCell::new(),
            played: OnceCell::new(),
            memory: PeakMemory::default(),
        }
    }

    /// The run's log, once the game has written it.
    fn path(&self) -> Option<PathBuf> {
        match &self.probe.log {
            ProbeLog::DataFile(file) => Some(self.dir.join(file)),
            ProbeLog::NewestInLogDir(pattern) => {
                let folder = self.log_dir.as_deref()?;
                newest_log(
                    folder,
                    pattern,
                    self.game.adapter.log_extensions(),
                    self.since_ms,
                )
            }
        }
    }

    /// Whether the log shows the end of loading or a crash, for games that
    /// say them there. The end wins: a crash after the menu isn't the list's.
    fn seen(&self) -> Seen {
        let ready = match &self.probe.ready {
            ProbeReady::LogLine(pattern) => Some(*pattern),
            ProbeReady::LocalServer(server) if self.server_ready(server) => return Seen::Ready,
            ProbeReady::File(_) | ProbeReady::LocalServer(_) => None,
        };
        if ready.is_none() && self.probe.crashed_pattern.is_none() {
            return Seen::Nothing;
        }
        let Some(content) = self.path().and_then(|log| read_log(self.game, &log)) else {
            return Seen::Nothing;
        };
        let shows = |pattern: &str, ignore_case: bool| {
            RegexBuilder::new(pattern)
                .multi_line(true)
                .case_insensitive(ignore_case)
                .build()
                .is_ok_and(|regex| regex.is_match(&content.text))
        };
        if ready.is_some_and(|pattern| shows(pattern, false)) {
            Seen::Ready
        } else if self
            .probe
            .crashed_pattern
            .is_some_and(|pattern| shows(pattern, true))
        {
            Seen::Crashed
        } else {
            Seen::Nothing
        }
    }

    /// The question the log shows the game asked last and no answer after it.
    fn unanswered(&self) -> Option<&'static str> {
        let prompt = self.probe.log_prompt?;
        let content = self.path().and_then(|log| read_log(self.game, &log))?;
        let last = |pattern: &str| {
            let regex = RegexBuilder::new(pattern)
                .multi_line(true)
                .case_insensitive(true)
                .build()
                .ok()?;
            regex
                .find_iter(&content.text)
                .last()
                .map(|found| found.start())
        };
        let asked = last(prompt.asked)?;
        let answered = last(prompt.answered).is_some_and(|answered| answered > asked);
        (!answered).then_some(prompt.dialog)
    }

    /// Whether the probe mod wrote its file, for games that say it that way.
    fn ready_file_written(&self) -> bool {
        self.ready_time().is_some()
    }

    /// When the probe mod wrote the file that says the run is over.
    fn ready_time(&self) -> Option<SystemTime> {
        match &self.probe.ready {
            ProbeReady::File(files) => self.written(files),
            ProbeReady::LogLine(_) | ProbeReady::LocalServer(_) => None,
        }
    }

    /// What the probe mod wrote in the file that says the run is over.
    fn ready_text(&self) -> String {
        let ProbeReady::File(files) = &self.probe.ready else {
            return String::new();
        };
        files
            .iter()
            .find_map(|file| fs::read_to_string(self.dir.join(file)).ok())
            .unwrap_or_default()
    }

    /// When the probe mod wrote the first of `files` that exists.
    fn written(&self, files: &[PathBuf]) -> Option<SystemTime> {
        files.iter().find_map(|file| {
            let found = fs::metadata(self.dir.join(file)).ok()?;
            found.is_file().then(|| found.modified().ok())?
        })
    }

    /// Whether the probe mod asked for its game and isn't in the world yet.
    fn waits_for_a_click(&self) -> bool {
        self.round.is_some_and(|round| {
            self.written(&round.asked).is_some() && self.written(&round.entered).is_none()
        })
    }

    /// Reads the game's peak memory once the player is in the world: Windows
    /// keeps it since the process started.
    fn note_memory(&self, game: &GameProcess) {
        let entered = self.round.and_then(|round| self.written(&round.entered));
        if entered.is_none() {
            return;
        }
        let pid = self.memory.pid.get_or_init(|| game.running_pid());
        if let Some(bytes) = memory::peak_committed(*pid) {
            self.memory.bytes.set(Some(bytes));
        }
    }

    /// The game's peak memory in megabytes, where it could be read.
    fn peak_memory_mb(&self) -> Option<f64> {
        self.memory.bytes.get().map(|bytes| bytes as f64 / MEGABYTE)
    }

    /// How long the player was in the world, once the game has closed.
    fn played_seconds(&self) -> Option<u32> {
        let played = match self.played.get() {
            Some(played) => played.time?,
            None => {
                let entered = self.written(&self.round?.entered)?;
                let left = self.ready_time().unwrap_or_else(SystemTime::now);
                left.duration_since(entered).unwrap_or_default()
            }
        };
        Some(u32::try_from(played.as_secs()).unwrap_or(u32::MAX))
    }

    /// The step that ended the round, if one did.
    fn failed_step(&self) -> Option<&FailedStep> {
        self.played.get()?.failed.as_ref()
    }

    /// Where the probe mod's server writes its descriptor, for games that say it that way.
    fn descriptor(&self) -> Option<(&'static str, PathBuf)> {
        match &self.probe.ready {
            ProbeReady::LocalServer(server) => {
                Some((server.descriptor_env, self.dir.join(server.descriptor)))
            }
            ProbeReady::File(_) | ProbeReady::LogLine(_) => None,
        }
    }

    /// Whether the probe mod's server says the game has loaded. No answer
    /// (the server isn't up yet) is a no. Once it has, the round's steps are
    /// asked for, and the game is over when they are.
    fn server_ready(&self, server: &LocalServer) -> bool {
        let descriptor = self.dir.join(server.descriptor);
        let ask = |request, timeout| server_reply(&descriptor, server, request, timeout);
        let reply = ask(server.request, SERVER_TIMEOUT);
        let ready = reply.is_some_and(|reply| says(&reply, server.ready, server.busy));
        // Now: the game leaves its menu, or Oxisort closes it, next.
        let asks = server
            .loaded_request
            .filter(|_| ready && self.loaded.get().is_none());
        if let Some(reply) = asks.and_then(|request| ask(request, SERVER_TIMEOUT)) {
            self.loaded.get_or_init(|| reply);
        }
        let steps = self.round.map(|round| &round.steps[..]).unwrap_or_default();
        if ready && !steps.is_empty() {
            self.played
                .get_or_init(|| play(steps, |step| ask(step.request, step.timeout)));
        }
        ready
    }
}

/// Asks for `steps` in turn with `ask`, which gives the reply (none when it
/// didn't come in the step's time), until one doesn't go through.
fn play(steps: &[ProbeStep], ask: impl Fn(&ProbeStep) -> Option<String>) -> Played {
    let mut entered: Option<Instant> = None;
    let mut failed = None;
    for step in steps {
        let reply = ask(step);
        if !reply
            .as_deref()
            .is_some_and(|reply| says(reply, step.done, step.failed))
        {
            let request = step.request.to_string();
            failed = Some(FailedStep { request, reply });
            break;
        }
        entered.get_or_insert_with(Instant::now);
    }
    Played {
        failed,
        time: entered.map(|entered| entered.elapsed()),
    }
}

/// The port and token the probe mod's server writes to its descriptor.
#[derive(Deserialize)]
struct Descriptor {
    port: u16,
    token: String,
}

/// The server's answer to `request` within `timeout`, once its descriptor is written.
fn server_reply(
    descriptor: &Path,
    server: &LocalServer,
    request: &'static str,
    timeout: Duration,
) -> Option<String> {
    let text = fs::read_to_string(descriptor).ok()?;
    let found: Descriptor = serde_json::from_str(&text).ok()?;
    reqwest::blocking::Client::builder()
        .timeout(timeout)
        // A proxy would get the token, and a local server never needs one.
        .no_proxy()
        .build()
        .ok()?
        .post(format!("http://127.0.0.1:{}/", found.port))
        .header(server.token_header, found.token)
        .body(request)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .ok()?
        .text()
        .ok()
}

/// Whether the server's `reply` matches the regular expression `yes` and not `unless`.
fn says(reply: &str, yes: &str, unless: &str) -> bool {
    let shows = |pattern: &str| Regex::new(pattern).is_ok_and(|regex| regex.is_match(reply));
    shows(yes) && !shows(unless)
}

/// The newest log of `folder` whose name matches `pattern`, modified at or
/// after `since_ms`.
fn newest_log(
    folder: &Path,
    pattern: &str,
    extensions: &'static [&'static str],
    since_ms: u64,
) -> Option<PathBuf> {
    let regex = Regex::new(pattern).ok()?;
    let source = LogDir {
        path: folder.to_path_buf(),
        extensions,
        crashes: None,
    };
    logs::list(&source)
        .into_iter()
        .find(|log| regex.is_match(&log.name) && log.modified_ms >= since_ms)
        .map(|log| folder.join(log.name))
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
    let list = list_with_probe(dir, probe, ids)?;
    copy_own_mods(game.mods, &list, layout)?;
    let mut settings = game.settings.clone();
    settings.private_data_dir = Some(dir.to_path_buf());
    let paths = settings::resolve_paths(game.adapter, &settings)?;
    game.adapter.write_active(&paths, &list)?;
    Ok(paths)
}

/// `ids` with the probe mod last, after writing its files if Oxisort ships it.
/// A list that already has it keeps it where it is.
fn list_with_probe(
    dir: &Path,
    probe: &ListProbe,
    ids: &[String],
) -> Result<Vec<String>, CommandError> {
    let mut list = ids.to_vec();
    if let Some(ProbeMod { id, files }) = &probe.probe_mod {
        for (name, text) in files {
            write_file(&dir.join(name), text)?;
        }
        if !list.iter().any(|listed| listed.eq_ignore_ascii_case(id)) {
            list.push(id.clone());
        }
    }
    Ok(list)
}

/// A probe mod the user has to install must be installed: otherwise the game
/// would start for a test that can't end.
fn require_probe_mod(game: &ProbeGame, probe: &ListProbe) -> Result<(), CommandError> {
    let Some(probe_mod) = probe.probe_mod.as_ref().filter(|found| found.is_external()) else {
        return Ok(());
    };
    if installed_probe_mod(game, probe).is_some() {
        Ok(())
    } else {
        Err(CommandError::ProbeModMissing(probe_mod.id.clone()))
    }
}

/// The installed copy of the probe mod, for one the user installs.
fn installed_probe_mod<'a>(game: &ProbeGame<'a>, probe: &ListProbe) -> Option<&'a Mod> {
    let id = game.adapter.canonical_mod_id(&probe.probe_mod.as_ref()?.id);
    game.mods.iter().find(|found| found.id.id == id)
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

/// Starts the game directly with the list, the `managed` arguments (the test
/// folder's) and the user's launch options.
fn launch(
    game: &ProbeGame,
    managed: &[String],
    paths: &GamePaths,
    ids: &[String],
    watch: &RunLog,
) -> Result<Child, CommandError> {
    let program = game.adapter.executable(paths).ok_or_else(|| {
        CommandError::GameNotFound(format!(
            "no game executable found in {}",
            paths.game_dir.display()
        ))
    })?;
    let launch = with_managed_args(&game.settings.launch_args, managed);
    let mut args = game.adapter.launch_args(paths, ids);
    args.extend(launch.args.iter().cloned());
    let mut command = launch_command(&program, &args, cfg!(target_os = "macos"), &launch);
    if let Some((variable, descriptor)) = watch.descriptor() {
        command.env(variable, descriptor);
    }
    let active = active_mods(game, ids);
    if let Some((variable, value)) = game.adapter.unattended_env(paths, &active) {
        command.env(variable, before(value, std::env::var(variable).ok()));
    }
    command
        .current_dir(program.parent().unwrap_or(&paths.game_dir))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| file_error(&program, error))
}

/// Waits for `child` to exit or for `seen` to show the end of loading (then
/// asks it to close), a crash or a window waiting for the user (then kills
/// it: that window would keep it open). Past `timeout` it is killed.
fn wait(child: &mut Child, timeout: Duration, seen: &dyn Fn() -> Seen) -> std::io::Result<Waited> {
    let deadline = Instant::now() + timeout;
    loop {
        if child.try_wait()?.is_some() {
            return Ok(Waited::Exited);
        }
        match seen() {
            Seen::Ready => {
                close(child);
                return Ok(Waited::Ready);
            }
            Seen::Crashed => {
                kill_tree(child);
                return Ok(Waited::Crashed);
            }
            Seen::Window(stopper) => {
                // Not always the launched process: the game, under a wrapper.
                signal_close(stopper.pid, true);
                kill_tree(child);
                return Ok(Waited::Window(stopper));
            }
            Seen::Nothing => {}
        }
        if Instant::now() >= deadline {
            kill_tree(child);
            return Ok(Waited::TimedOut);
        }
        thread::sleep(POLL);
    }
}

/// Asks the game to close as its window's close button would: a killed game
/// may offer a safe mode on its next start. Past [`CLOSE_GRACE`] it is killed,
/// with the processes it started (the game itself, under a wrapper).
fn close(child: &mut Child) {
    signal_close(child.id(), false);
    let deadline = Instant::now() + CLOSE_GRACE;
    while Instant::now() < deadline {
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        thread::sleep(POLL);
    }
    kill_tree(child);
}

/// Kills `child` with the processes it started (the game itself, under a
/// wrapper), then `child` alone as a last resort.
fn kill_tree(child: &mut Child) {
    signal_close(child.id(), true);
    let _ = child.kill();
    let _ = child.wait();
}

/// `taskkill` for `pid` and its children (`/T`, for a wrapper in the launch
/// options). Without `force` (`/F`) their windows only get a close message.
#[cfg(windows)]
fn taskkill_args(pid: u32, force: bool) -> Vec<String> {
    let mut args = vec!["/PID".to_string(), pid.to_string(), "/T".to_string()];
    if force {
        args.push("/F".to_string());
    }
    args
}

#[cfg(windows)]
fn signal_close(pid: u32, force: bool) {
    let mut command = Command::new("taskkill");
    command.args(taskkill_args(pid, force));
    crate::process::hide_console(&mut command);
    quietly(&mut command);
}

/// SIGTERM to ask; forcing is left to [`Child::kill`].
#[cfg(not(windows))]
fn signal_close(pid: u32, force: bool) {
    if !force {
        quietly(Command::new("kill").args(["-TERM", &pid.to_string()]));
    }
}

/// Runs `command` and waits for it, ignoring what it says: a failure leaves
/// the game running, and [`close`] kills it later.
fn quietly(command: &mut Command) {
    let _ = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn report(game: &ProbeGame, probe: &ListProbe, ids: &[String], ran: Ran) -> ProbeReport {
    let log = ran.log.as_deref().and_then(|log| read_log(game, log));
    let matcher = matcher(game);
    let added = added_probe_mod(game, probe, ids);
    let entries: Vec<Entry> = log
        .as_ref()
        .map(|content| log_analysis::entries(&content.text, content.first_line, &matcher))
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| !added.as_ref().is_some_and(|id| entry.mods.contains(id)))
        .collect();
    let finished = log.as_ref().filter(|_| ran.outcome == ProbeOutcome::Loaded);
    let not_loaded = match (
        loaded_source(probe, &ran, log.as_ref()),
        probe.loaded_pattern,
    ) {
        (Some(text), Some(pattern)) => not_loaded(text, pattern, ids, game.mods),
        _ => Vec::new(),
    };
    let (disabled, limited) = finished
        .map(|content| turned_off(&content.text, probe, &matcher))
        .unwrap_or_default();
    let trusted = game.adapter.trusted_code(&active_mods(game, ids));
    let (skipped, not_approved) = log
        .as_ref()
        .zip(probe.unapproved_pattern)
        .map(|(content, pattern)| named_once(&content.text, pattern))
        .unwrap_or_default()
        .into_iter()
        .partition(|id| trusted.contains(id));
    let (mods_with_errors, errors) = summarize(&entries);
    ProbeReport {
        outcome: ran.outcome,
        seconds: ran.seconds,
        mods_with_errors,
        errors,
        not_loaded,
        disabled,
        limited,
        not_approved,
        skipped,
        folder: ran.folder.map(|folder| folder.display().to_string()),
        log: log.and(ran.log).map(|log| log.display().to_string()),
        dialog: ran.dialog.map(str::to_string),
    }
}

/// The installed mods of the list `ids`.
fn active_mods(game: &ProbeGame, ids: &[String]) -> Vec<Mod> {
    let listed = |found: &&Mod| ids.contains(&found.id.id);
    game.mods.iter().filter(listed).cloned().collect()
}

/// The probe mod's id when Oxisort added it to the list: its errors are the
/// test's, not the list's (Agent Bridge logs one per frame while RimWorld loads).
fn added_probe_mod(game: &ProbeGame, probe: &ListProbe, ids: &[String]) -> Option<String> {
    let id = &probe.probe_mod.as_ref()?.id;
    let listed = ids.iter().any(|listed| listed.eq_ignore_ascii_case(id));
    (!listed).then(|| game.adapter.canonical_mod_id(id))
}

/// Where a test that reached the end reads which mods loaded: the probe
/// server's reply when it names them, else the log unless it was cut (it may
/// have lost the start, where the game names what it loads). A reply that
/// names no mod is an error, not an empty game: it says nothing.
fn loaded_source<'a>(
    probe: &ListProbe,
    ran: &'a Ran,
    log: Option<&'a LogContent>,
) -> Option<&'a str> {
    if ran.outcome != ProbeOutcome::Loaded {
        return None;
    }
    match &probe.ready {
        ProbeReady::LocalServer(LocalServer {
            loaded_request: Some(_),
            ..
        }) => ran.loaded.as_deref().filter(|reply| {
            let pattern = probe
                .loaded_pattern
                .and_then(|pattern| Regex::new(pattern).ok());
            pattern.is_some_and(|pattern| pattern.is_match(reply))
        }),
        _ => log
            .filter(|content| !content.truncated)
            .map(|content| content.text.as_str()),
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
fn not_loaded(log: &str, pattern: &str, ids: &[String], mods: &[Mod]) -> Vec<String> {
    let Ok(regex) = RegexBuilder::new(pattern).multi_line(true).build() else {
        return Vec::new();
    };
    let loaded = loaded_ids(log, &regex, mods);
    ids.iter()
        .filter(|id| !loaded.contains(id.as_str()))
        .cloned()
        .collect()
}

/// The ids `regex` finds in `log`: group 1, or the installed mods in the
/// folders a group named `folder` gives (compared ignoring case, as Windows does).
fn loaded_ids(log: &str, regex: &Regex, mods: &[Mod]) -> HashSet<String> {
    let by_folder = regex.capture_names().flatten().any(|name| name == "folder");
    let names = regex
        .captures_iter(log)
        .filter_map(|found| found.name("folder").or_else(|| found.get(1)))
        .map(|name| name.as_str().to_string());
    if !by_folder {
        return names.collect();
    }
    let folders: HashSet<String> = names.map(|name| name.to_lowercase()).collect();
    mods.iter()
        .filter(|found| {
            found
                .path
                .file_name()
                .is_some_and(|folder| folders.contains(&folder.to_string_lossy().to_lowercase()))
        })
        .map(|found| found.id.id.clone())
        .collect()
}

/// The mods `log` says turned themselves off, and those that turned only a
/// part of them off.
fn turned_off(
    log: &str,
    probe: &ListProbe,
    matcher: &Matcher,
) -> (Vec<DisabledMod>, Vec<DisabledMod>) {
    let off = disabled(log, probe.disabled_patterns, matcher);
    let mut limited = disabled(log, probe.limited_patterns, matcher);
    limited.retain(|part| {
        !off.iter()
            .any(|whole| whole.tag == part.tag || (whole.id.is_some() && whole.id == part.id))
    });
    (off, limited)
}

/// The lines of `log` that `patterns` find (group 1 the mod's label, group 2
/// its message), each once.
fn disabled(log: &str, patterns: &[&str], matcher: &Matcher) -> Vec<DisabledMod> {
    let build = |pattern: &&str| {
        RegexBuilder::new(pattern)
            .multi_line(true)
            .case_insensitive(true)
            .build()
            .ok()
    };
    let mut found: Vec<DisabledMod> = Vec::new();
    for regex in patterns.iter().filter_map(build) {
        for line in regex.captures_iter(log) {
            let (Some(tag), Some(text)) = (line.get(1), line.get(2)) else {
                continue;
            };
            let tag = tag.as_str().trim();
            add_once(
                &mut found,
                DisabledMod {
                    tag: tag.to_string(),
                    id: matcher.mod_for(tag).map(str::to_string),
                    text: text.as_str().to_string(),
                },
            );
        }
    }
    found
}

/// Adds `line` unless it was found already. A message under two labels, only
/// one of them an installed mod's, is the same line said twice (42.23.0 puts
/// a Lua mod's id before its prints): it keeps the one that names the mod.
fn add_once(found: &mut Vec<DisabledMod>, line: DisabledMod) {
    let same = |seen: &&mut DisabledMod| {
        seen.text == line.text && (seen.tag == line.tag || seen.id.is_none() != line.id.is_none())
    };
    match found.iter_mut().find(same) {
        Some(seen) if seen.id.is_none() && line.id.is_some() => *seen = line,
        Some(_) => {}
        None => found.push(line),
    }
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

/// Reads the log the way the Log tab does: the game's rules and its installed mods.
fn matcher(game: &ProbeGame) -> Matcher {
    let mods: Vec<LogMod> = game
        .mods
        .iter()
        .map(|found| LogMod {
            id: found.id.id.clone(),
            name: found.name.clone(),
        })
        .collect();
    Matcher::new(&game.adapter.log_rules(), &mods)
}

/// `value` followed by what the variable already had.
fn before(value: String, had: Option<String>) -> String {
    match had.filter(|had| !had.is_empty()) {
        Some(had) => format!("{value} {had}"),
        None => value,
    }
}

/// Group 1 of each match of `pattern` in `log`, without repeats.
fn named_once(log: &str, pattern: &str) -> Vec<String> {
    let Ok(regex) = Regex::new(pattern) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    regex
        .captures_iter(log)
        .filter_map(|found| Some(found.get(1)?.as_str().to_string()))
        .filter(|id| seen.insert(id.clone()))
        .collect()
}

fn file_error(path: &Path, error: std::io::Error) -> CommandError {
    CommandError::File(format!("{}: {error}", path.display()))
}

#[cfg(test)]
#[path = "list_probe_tests.rs"]
mod tests;
