use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{GameId, Issue, Mod, RuleSet, SortRules};

/// A folder that contains one mod per subfolder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ModRoot {
    /// Short label shown to the user and copied to [`Mod::source`].
    pub label: String,
    pub path: PathBuf,
}

/// Where a game and its mods live on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct GamePaths {
    pub game_dir: PathBuf,
    pub mod_roots: Vec<ModRoot>,
    /// Folder holding the game's config (e.g. the active mod list). It may
    /// not exist yet if the game was never launched.
    pub config_dir: Option<PathBuf>,
}

/// Crash reports a game leaves outside its log folder: the files of `dir`
/// whose names start with `prefix` and have one of the log extensions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashFiles {
    pub dir: PathBuf,
    /// Start of their file names, e.g. `hs_err_pid`.
    pub prefix: &'static str,
}

/// How a game keeps each saved game in a folder of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveFolders {
    /// Folder levels from the saves folder to each save: 1 for `Saves/<save>`,
    /// 2 for `Saves/<mode>/<save>`.
    pub depth: usize,
    /// File inside a save that lists its mods, read with `parse_mod_list`.
    pub mod_list: &'static str,
}

/// How an adapter links a private data folder to configuration and launch options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceData {
    pub config_dir: PathBuf,
    /// Arguments passed to the game, each as one word (without shell quoting).
    pub launch_args: Vec<String>,
    /// Relative config file names that can seed a new instance from existing config.
    pub seed_files: Vec<PathBuf>,
    /// Mod roots inside the private folder. Each replaces the game's root
    /// with the same label (e.g. local mods the game reads from there).
    pub mod_roots: Vec<ModRoot>,
}

/// How a game tests a list without playing: it starts with the list, Oxisort
/// waits until the game says it reached the end of loading, and its log then
/// says which mods failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListProbe {
    /// A mod loaded last that reports back, or `None` when the log is enough.
    pub probe_mod: Option<ProbeMod>,
    /// How the test knows the game reached the end of loading.
    pub ready: ProbeReady,
    /// Where the game logs the test's run.
    pub log: ProbeLog,
    /// Case-insensitive regular expression for the log line the game writes
    /// when it crashes, if it writes one. Seeing it ends the test and closes
    /// the game by force: a crash window would keep it from closing politely.
    pub crashed_pattern: Option<&'static str>,
    /// Windows of the game that wait for the user, so nobody would answer them.
    pub windows: ProbeWindows,
    /// A question the game logs that it waits on before loading. A test that
    /// times out while it waits ends `blocked`, naming it.
    pub log_prompt: Option<LogPrompt>,
    /// Regular expression for the log line of each mod the game loads; its
    /// first group is the mod's id or, when the group is named `folder`, the
    /// name of the mod's folder. `None` when the game doesn't log them: the
    /// test then can't say which mods of the list weren't loaded. With a
    /// [`LocalServer::loaded_request`] it reads that reply instead of the log.
    pub loaded_pattern: Option<&'static str>,
    /// Case-insensitive regular expressions for the log lines of a mod that
    /// turned itself off while loading; group 1 is the label the mod gives
    /// itself, group 2 its message.
    pub disabled_patterns: &'static [&'static str],
    /// The same for a mod that kept loading but turned part of what it does
    /// off, e.g. a feature that needs something another mod no longer has.
    pub limited_patterns: &'static [&'static str],
    /// Regular expression for the log line of a mod whose code the game left
    /// out because the user hasn't approved it; group 1 is the mod's id.
    pub unapproved_pattern: Option<&'static str>,
}

impl ListProbe {
    /// Whether the test runs in a private data folder (see
    /// [`GameAdapter::instance_data`]). Otherwise it uses the game's own
    /// folders and leaves its saved list alone, so the game must take the
    /// list on the command line ([`GameAdapter::launch_args`]).
    pub fn needs_private_data(&self) -> bool {
        self.probe_mod.is_some()
            || matches!(self.ready, ProbeReady::File(_) | ProbeReady::LocalServer(_))
            || matches!(self.log, ProbeLog::DataFile(_))
    }
}

/// How a game tests a list past its main menu: the probe mod starts a new game,
/// plays it for a few seconds, saves it and closes; the game then starts again
/// in the same private data folder and continues that save. The probe mod does
/// it by itself, or Oxisort asks its server for each [`WorldRound::steps`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldProbe {
    /// Options the game needs to keep playing with nobody at its window.
    pub options: Vec<ProbeOptions>,
    /// The probe mod's own settings in the test folder, for a mod the user
    /// installs that would otherwise ask them something there.
    pub probe_mod_settings: Option<ProbeModSettings>,
    /// Its probe mod is the one both rounds run: the folder isn't prepared again.
    pub new_game: WorldRound,
    pub continue_game: WorldRound,
    /// How its rounds play as long as asked and the game is continued more
    /// than once, or `None` when its probe mod always plays the same.
    pub long_play: Option<LongPlay>,
    /// Arguments that start the game in its debug mode for a test that asks,
    /// or none when a test can't start it that way.
    pub debug_args: Vec<String>,
}

/// What a probe mod needs to play each round of a [`WorldProbe`] for a set
/// number of minutes and to continue the game more times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LongPlay {
    /// A file the probe mod reads the minutes from, given like
    /// [`ProbeReady::File`]: Oxisort writes it at each path.
    pub minutes_file: Vec<PathBuf>,
    /// A file that asks the probe mod to stress the game as it plays (hordes,
    /// storms, vehicles…), given like `minutes_file`. Oxisort writes it only
    /// in debug mode, where the player can't die.
    pub stress_file: Vec<PathBuf>,
    /// The rounds that continue the game after `continue_game`, in turn. A
    /// test continues it at most once more for each.
    pub more_continues: Vec<WorldRound>,
}

/// Values set in the test folder's copy of a config file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeOptions {
    /// Relative to the data folder.
    pub file: PathBuf,
    pub format: OptionsFormat,
    pub values: &'static [(&'static str, &'static str)],
}

/// How a config file of [`ProbeOptions`] holds its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsFormat {
    /// `key=value` lines.
    Lines,
    /// `<key>value</key>` elements of the XML root element named here.
    XmlElements(&'static str),
}

/// A settings file of the probe mod, written whole in the test folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeModSettings {
    /// Relative to the data folder; `{folder}` stands for the name of the
    /// folder the mod is installed in.
    pub file: &'static str,
    pub text: &'static str,
}

/// One run of the game in a [`WorldProbe`]. Each round has files of its own:
/// the second one finds the first one's still there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldRound {
    /// How the round runs, and how it says the game was played and is closing.
    pub probe: ListProbe,
    /// A file the probe mod writes when it asks for the game, given like
    /// [`ProbeReady::File`]. From then until `entered` the game may wait for
    /// a click to start, and Oxisort clicks its window.
    pub asked: Vec<PathBuf>,
    /// A file the probe mod writes once the player is in the world.
    pub entered: Vec<PathBuf>,
    /// What Oxisort asks the probe mod's [`ProbeReady::LocalServer`] to do,
    /// in turn, once the game is ready, before it closes the game. The first
    /// one takes the player into the world. Empty when the probe mod plays by itself.
    pub steps: Vec<ProbeStep>,
}

/// A request to the probe mod's server, which answers once it is done. A step
/// that isn't, or takes longer than `timeout`, ends the round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeStep {
    /// Sent like [`LocalServer::request`].
    pub request: &'static str,
    /// Regular expression for a reply that says it went through.
    pub done: &'static str,
    /// Regular expression for a reply that says it stopped short, even if it
    /// matches `done`.
    pub failed: &'static str,
    pub timeout: Duration,
}

/// Windows that stop a list test, by the start of their titles (ignoring
/// case). Seeing one ends the test and closes the game by force.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProbeWindows {
    /// A crash report (the game's or a mod's): the game crashed.
    pub crash: &'static [&'static str],
    /// A question asked before loading (e.g. an offer of a safe mode).
    pub prompt: &'static [&'static str],
}

/// A question the game asks before loading, seen in its log: one it may ask
/// inside its own window, where no title shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogPrompt {
    /// Case-insensitive regular expression for the line logged when it asks.
    pub asked: &'static str,
    /// Case-insensitive regular expression for the line logged once answered.
    pub answered: &'static str,
    /// What the report calls it.
    pub dialog: &'static str,
}

impl ProbeWindows {
    pub fn is_empty(&self) -> bool {
        self.crash.is_empty() && self.prompt.is_empty()
    }
}

/// A mod that tests a list, added at the end of it in a private data folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeMod {
    pub id: String,
    /// The mod's files, relative to the data folder, with their contents.
    /// Empty when Oxisort doesn't ship the mod but needs the user to have it
    /// installed: the test then refuses to start the game without it.
    pub files: Vec<(PathBuf, &'static str)>,
}

impl ProbeMod {
    /// The user has to install the mod: Oxisort doesn't write it.
    pub fn is_external(&self) -> bool {
        self.files.is_empty()
    }
}

/// How a list test knows the game reached the end of loading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeReady {
    /// A file the probe mod writes, relative to the data folder: any of
    /// these, for game versions that keep a mod's files in different
    /// folders. The game then closes itself.
    File(Vec<PathBuf>),
    /// Regular expression for a line of the run's log. Oxisort then closes
    /// the game.
    LogLine(&'static str),
    /// A local server the probe mod runs inside the game. Oxisort asks it
    /// until it says loading is over, then closes the game.
    LocalServer(LocalServer),
}

/// A probe mod's server on `127.0.0.1`. The mod writes a JSON descriptor with
/// `port` and `token` to the file the `descriptor_env` variable names, which
/// Oxisort points at `descriptor` in the data folder. Oxisort POSTs `request`
/// with the token in the `token_header` header; the game has loaded once the
/// reply matches `ready` and doesn't match `busy` (regular expressions).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalServer {
    pub descriptor_env: &'static str,
    pub descriptor: &'static str,
    pub token_header: &'static str,
    pub request: &'static str,
    pub ready: &'static str,
    pub busy: &'static str,
    /// Asked once the game has loaded: the reply names the mods it runs,
    /// found with [`ListProbe::loaded_pattern`].
    pub loaded_request: Option<&'static str>,
}

/// Where the game logs a list test's run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeLog {
    /// A file in the private data folder, relative to it.
    DataFile(PathBuf),
    /// One file per run in [`GameAdapter::log_dir`] of the game's own
    /// folders, even when the test runs in a private data folder (the game
    /// may keep its log in the shared one): the newest whose name matches
    /// this regular expression, written since the game started.
    NewestInLogDir(&'static str),
}

/// A group of game config files the user can reset (move to the trash) when troubleshooting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ConfigReset {
    /// Stable identifier the UI uses to request this group and to name it in its own language.
    pub id: String,
    /// Existing files in this group.
    pub files: Vec<PathBuf>,
}

/// A mod folder that couldn't be read. Scanning continues past it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScanIssue {
    pub path: PathBuf,
    pub kind: ScanIssueKind,
    /// The technical reason, as reported by the system or the parser.
    pub message: String,
}

/// Why a mod folder couldn't be read, for causes the UI words itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum ScanIssueKind {
    /// The folder has no file describing the mod.
    MissingManifest,
    /// Anything else: `message` says what went wrong.
    Failed,
}

/// Content that ships with the game itself (the base game, its expansions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct OfficialContent {
    /// Game-specific mod identifier.
    pub id: String,
    /// The game can't run without it, whether or not the active list names it.
    pub required: bool,
    /// Found in the game's own content folder.
    pub installed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ScanReport {
    pub mods: Vec<Mod>,
    pub issues: Vec<ScanIssue>,
    /// Every official content the game has, installed or not. Empty if it has none.
    pub official: Vec<OfficialContent>,
}

/// An installed mod that comes from a remote catalog, with when the local copy was last updated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RemoteVersion {
    pub mod_id: String,
    pub remote_id: String,
    /// Seconds since the Unix epoch.
    pub local_updated: u64,
}

/// A mod in a remote catalog, whether or not it is installed locally.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct CatalogMod {
    /// Identifier assigned by the remote catalog.
    pub remote_id: String,
    /// Game-specific mod identifier, if known.
    pub mod_id: Option<String>,
    /// Display name from the remote catalog.
    pub name: String,
    /// Remote ids of mods this mod requires.
    pub requires: Vec<String>,
    /// Remote ids of the mods this mod translates.
    pub translation_of: Vec<String>,
    /// The catalog advises against this mod: why (possibly empty).
    pub blacklist: Option<String>,
}

/// A suggested replacement for a mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct Replacement {
    /// Game-specific identifier of the outdated mod.
    pub mod_id: String,
    /// Game-specific identifier of its replacement.
    pub replacement_id: String,
    /// Display name of the replacement.
    pub name: String,
    /// Remote catalog id of the replacement, if known.
    pub remote_id: Option<String>,
}

/// How a game's mod list files appear in open and save dialogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileFilter {
    pub name: &'static str,
    /// Without the leading dot, e.g. `xml`.
    pub extensions: &'static [&'static str],
    /// Suggested file name when exporting a mod list, e.g. `modlist.xml`.
    pub default_file_name: &'static str,
}

/// What a mod's folder holds that a text search can leave out, named as the
/// game names it. A field is `None` when the game has no such thing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchLayout {
    /// Extension (without the dot) of the game's data files, e.g. `xml`.
    pub data_extension: Option<&'static str>,
    /// Folder holding a mod's translations.
    pub translations_folder: Option<&'static str>,
    /// Folder holding a mod's source code.
    pub source_folder: Option<&'static str>,
    /// Folder holding a mod's textures.
    pub textures_folder: Option<&'static str>,
}

/// Log lines only this game writes, as case-insensitive regular expressions.
/// Empty when the game has none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LogRules {
    /// Lines reporting two controls bound to the same key.
    pub key_conflicts: &'static [&'static str],
    /// Lines reporting a problem with a mod.
    pub mod_problems: &'static [&'static str],
    /// Known problems whose explanations are supplied by the UI's translations.
    pub known_issues: &'static [KnownIssue],
    /// Lines at error level, for games that mark each line's level (e.g.
    /// `^ERROR\s*:`). Unset, a line is an error when it says "error" or "exception".
    pub error_level: Option<&'static str>,
    /// Lines at warning level; unset, a line is a warning when it says "warning".
    pub warning_level: Option<&'static str>,
}

/// A game-provided, case-insensitive regular expression identifying a known problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownIssue {
    pub id: &'static str,
    pub pattern: &'static str,
}

#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    #[error("game installation not found: {0}")]
    GameNotFound(String),
    #[error("{path}: {message}")]
    Io { path: PathBuf, message: String },
    /// A game file exists but can't be understood.
    #[error("{path} is malformed: {message}")]
    Malformed { path: PathBuf, message: String },
}

/// Implemented once per supported game.
pub trait GameAdapter: Send + Sync {
    fn id(&self) -> GameId;
    /// The game's name shown to the user.
    fn display_name(&self) -> &'static str;
    /// The game's Steam App ID, if it is sold on Steam.
    fn steam_app_id(&self) -> Option<u32> {
        None
    }
    fn detect_paths(&self) -> Result<GamePaths, AdapterError>;
    /// Private data support, or `None` if this game cannot isolate its data.
    /// Describes paths and arguments only; it must not create files.
    fn instance_data(&self, _data_dir: &Path) -> Option<InstanceData> {
        None
    }
    /// How the game tests a list without playing, or `None` if it can't. One
    /// that [needs private data](ListProbe::needs_private_data) needs
    /// [`GameAdapter::instance_data`] too.
    fn list_probe(&self) -> Option<ListProbe> {
        None
    }
    /// An environment variable for a test's run of the `active` mods, and text
    /// to put before any value it already has, so the game skips what it would
    /// ask the user about. It must never answer for them.
    fn unattended_env(
        &self,
        _paths: &GamePaths,
        _active: &[Mod],
    ) -> Option<(&'static str, String)> {
        None
    }
    /// Ids of the `active` mods whose code the game runs without asking the
    /// user, even if [`GameAdapter::unattended_env`] makes a test skip it.
    fn trusted_code(&self, _active: &[Mod]) -> Vec<String> {
        Vec::new()
    }
    /// How the game tests a list inside a game of its own, or `None` if it
    /// can't. It needs [`GameAdapter::instance_data`].
    fn world_probe(&self) -> Option<WorldProbe> {
        None
    }
    /// How the game measures a list, or `None` if it can't. It needs
    /// [`GameAdapter::instance_data`].
    fn bench_probe(&self) -> Option<crate::bench::BenchProbe> {
        None
    }
    /// Game-specific version checks beyond the generic declared-version validator.
    fn additional_version_issues(&self, _active: &[Mod], _version: &str) -> Vec<Issue> {
        Vec::new()
    }
    /// Game-specific checks of the active list against the game's files and
    /// the user's (e.g. a mod loader the list needs). Reads files, so it
    /// may be slow; run it outside locks.
    fn install_issues(&self, _paths: &GamePaths, _active: &[Mod]) -> Vec<Issue> {
        Vec::new()
    }
    /// Folder holding the game's log files, if known.
    fn log_dir(&self, _paths: &GamePaths) -> Option<PathBuf> {
        None
    }
    /// Extensions of the log files in [`Self::log_dir`], without the dot.
    fn log_extensions(&self) -> &'static [&'static str] {
        &["log"]
    }
    /// Crash reports the game leaves outside [`Self::log_dir`], if any.
    fn crash_files(&self, _paths: &GamePaths) -> Option<CrashFiles> {
        None
    }
    /// How to recognize the game's own kinds of log lines.
    fn log_rules(&self) -> LogRules {
        LogRules::default()
    }
    /// Folder holding the game's saved games, if known.
    fn saves_dir(&self, _paths: &GamePaths) -> Option<PathBuf> {
        None
    }
    /// Folders inside `found` whose files the game takes by relative path, the
    /// mod loaded last winning. Empty for games that don't load mods that way.
    fn content_dirs(&self, _found: &Mod) -> Vec<PathBuf> {
        Vec::new()
    }
    /// Whether [`Self::content_dirs`] names folders, so mods can conflict over files.
    fn has_file_conflicts(&self) -> bool {
        false
    }
    /// Whether the game has an official mod portal Oxisort can browse and
    /// install from (the game crate provides it).
    fn has_mod_portal(&self) -> bool {
        false
    }
    /// Set when each saved game is a folder rather than a file in [`Self::saves_dir`].
    fn save_folders(&self) -> Option<SaveFolders> {
        None
    }
    /// File type of the saves (or save lists) the user picks to import a list
    /// from, and of the files in [`Self::saves_dir`] when each save is a file.
    /// By default the other lists' type, else the mod list's.
    fn save_filter(&self) -> FileFilter {
        self.other_list_filter()
            .unwrap_or_else(|| self.mod_list_filter())
    }
    /// Mod ids in load order from a save's file, which may be binary. By
    /// default it is read as text with [`Self::parse_mod_list`].
    fn parse_save_list(&self, bytes: &[u8]) -> Result<Vec<String>, AdapterError> {
        let text = std::str::from_utf8(bytes).map_err(|error| AdapterError::Malformed {
            path: PathBuf::from("saved game"),
            message: error.to_string(),
        })?;
        self.parse_mod_list(text)
    }
    /// Folder where mods installed outside the platform's workshop go so the game loads them
    /// (e.g. downloaded archives, cloned repositories, links to SteamCMD downloads). None if unknown.
    fn install_dir(&self, _paths: &GamePaths) -> Option<PathBuf> {
        None
    }
    /// Name of the folder inside a mod that holds its textures, if the game's
    /// textures can be converted to a faster format. None if they can't.
    fn texture_folder(&self) -> Option<&'static str> {
        None
    }
    /// How a mod's folder is laid out, for searching text in its files.
    fn search_layout(&self) -> SearchLayout {
        SearchLayout::default()
    }
    /// Config files the user can reset, grouped. Empty if the game has none.
    fn config_resets(&self, _paths: &GamePaths) -> Vec<ConfigReset> {
        Vec::new()
    }
    /// Paths for a game folder chosen by the user, if it really is this game.
    fn paths_from_game_dir(&self, game_dir: &Path) -> Result<GamePaths, AdapterError>;
    /// The folders of a downloaded Workshop item to link into
    /// [`Self::install_dir`], each with the name its link gets. By default
    /// the item itself, named by its id; empty when it holds nothing to link.
    fn workshop_item_links(&self, item_dir: &Path, item_id: &str) -> Vec<(PathBuf, String)> {
        vec![(item_dir.to_path_buf(), item_id.to_string())]
    }
    fn scan_mods(&self, paths: &GamePaths) -> ScanReport;
    /// Gives the scanned `mods` whose preview image sits inside an archive a
    /// file to show, extracted to `cache_dir` (a folder of this game's own,
    /// which the adapter may also prune). By default there is nothing to do.
    fn cache_previews(&self, _mods: &mut [Mod], _cache_dir: &Path) {}
    /// Installed mods that come from a remote catalog, with their local update time. Empty if the game has none.
    fn installed_remote_versions(
        &self,
        _paths: &GamePaths,
    ) -> Result<Vec<RemoteVersion>, AdapterError> {
        Ok(Vec::new())
    }
    /// Where to download the game's catalog of remote mods (metadata for mods that may not be installed), if any.
    fn catalog_url(&self) -> Option<&'static str> {
        None
    }
    /// Parses a downloaded catalog.
    fn parse_catalog(&self, _bytes: &[u8]) -> Result<Vec<CatalogMod>, AdapterError> {
        Ok(Vec::new())
    }
    /// Where to download suggested replacements for outdated mods, if any.
    fn replacements_url(&self) -> Option<&'static str> {
        None
    }
    /// Parses a downloaded replacements file.
    fn parse_replacements(&self, _bytes: &[u8]) -> Result<Vec<Replacement>, AdapterError> {
        Ok(Vec::new())
    }
    /// Where to download the list of mods that work on the current game version even though they don't declare it, if any.
    fn no_version_warning_url(&self) -> Option<&'static str> {
        None
    }
    /// Parses a downloaded list into the ids of the mods it names.
    fn parse_no_version_warning(&self, _bytes: &[u8]) -> Result<Vec<String>, AdapterError> {
        Ok(Vec::new())
    }
    /// Milliseconds each mod took to load the last time the game started, by
    /// mod id. Empty if the game doesn't report it or no report exists.
    fn mod_load_times(&self, _paths: &GamePaths) -> HashMap<String, u64> {
        HashMap::new()
    }
    fn sort_rules(&self) -> SortRules;
    /// Set when the game decides the load order and the user only enables or
    /// disables mods: `ids` in the order the game loads mods with no relation
    /// between them, for [`crate::sort`] to place dependencies around.
    /// `None` (the default) when the user orders mods.
    fn game_decides_order(&self, _ids: &[String]) -> Option<Vec<String>> {
        None
    }
    /// Compare mod versions using this game's syntax. `None` means unknown or
    /// unsupported; core never guesses an ordering for free-form versions.
    fn compare_versions(&self, _installed: &str, _required: &str) -> Option<std::cmp::Ordering> {
        None
    }
    /// Installed game version, used to check mods' supported versions.
    fn game_version(&self, paths: &GamePaths) -> Option<String>;
    /// Converts an external list entry to the installed mod's stable identifier.
    fn canonical_mod_id(&self, id: &str) -> String {
        id.to_string()
    }
    /// The installed copy requested by an external list entry, if it names one.
    fn preferred_mod_copy(&self, _id: &str, _mods: &[Mod]) -> Option<PathBuf> {
        None
    }
    /// Serializes a list using the first (selected) installed copy of each mod.
    /// Unknown ids are retained so saving does not discard missing mods.
    fn mod_list_ids(&self, ids: &[String], _mods: &[Mod]) -> Vec<String> {
        ids.to_vec()
    }
    /// The game's patch format, for patches over other mods kept in the
    /// user's own patch mod; `None` when the game has none.
    fn patches(&self) -> Option<&dyn crate::PatchFormat> {
        None
    }
    /// The game's active mod ids in load order, or `None` if the game hasn't
    /// written its active list yet.
    fn read_active(&self, paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError>;
    /// Replaces the game's active list, backing up the previous one first.
    /// Creates the list if the game hasn't written it yet.
    fn write_active(&self, paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError>;
    /// Where to download community load-order rules, if the game has any.
    fn community_rules_url(&self) -> Option<&'static str>;
    /// Web page where the user can look for a mod that isn't installed, if the game has one.
    fn mod_search_url(&self, _mod_id: &str) -> Option<String> {
        None
    }
    /// Parses a downloaded community rules file.
    fn parse_community_rules(&self, text: &str) -> Result<RuleSet, AdapterError>;
    /// The program that starts the game, if one is installed in `paths.game_dir`.
    /// On macOS it may be an `.app` bundle.
    fn executable(&self, paths: &GamePaths) -> Option<PathBuf>;
    /// Arguments needed to start the game with `active_ids`, if the game takes
    /// its module list on the command line. Empty by default.
    fn launch_args(&self, _paths: &GamePaths, _active_ids: &[String]) -> Vec<String> {
        Vec::new()
    }
    /// File type for importing and exporting mod lists.
    fn mod_list_filter(&self) -> FileFilter;
    /// File type of the other mod lists the game keeps besides its active one
    /// (a saved game's, a server's), if it keeps any.
    fn other_list_filter(&self) -> Option<FileFilter> {
        None
    }
    /// Writes `ids` into one of those other lists at `path`, changing only its
    /// mods; `mods` are the installed ones. A file it doesn't recognize is left untouched.
    fn write_other_list(
        &self,
        path: &Path,
        _ids: &[String],
        _mods: &[Mod],
    ) -> Result<(), AdapterError> {
        Err(AdapterError::Malformed {
            path: path.to_path_buf(),
            message: "this game keeps no other mod lists".into(),
        })
    }
    /// Mod ids in load order from a shared mod list file.
    fn parse_mod_list(&self, text: &str) -> Result<Vec<String>, AdapterError>;
    /// A mod list file with `ids` in load order, readable by [`Self::parse_mod_list`].
    fn export_mod_list(&self, ids: &[String], game_version: Option<&str>) -> String;
}

#[cfg(test)]
#[path = "adapter_tests.rs"]
mod tests;
