//! User settings: per game in `<app config dir>/<game_id>/settings.json`, and
//! the app's own in `<app config dir>/app.json`.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, GamePaths, ModRoot};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::database_source::DatabaseSource;
use crate::error::CommandError;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default)]
pub struct GameSettings {
    /// Game folder chosen by the user; `None` means auto-detect.
    pub game_dir: Option<PathBuf>,
    /// Data owned by this instance; forces a direct launch of its own installation.
    pub private_data_dir: Option<PathBuf>,
    /// External mod folders retained when a game installation is copied elsewhere.
    pub extra_mod_roots: Vec<ModRoot>,
    /// Start the game through Steam instead of running its executable.
    pub launch_via_steam: bool,
    /// Extra launch arguments as the user typed them, split like a shell would
    /// (see `launch_options::split_args`) and added after the game's own.
    pub launch_args: String,
    /// Where this game's community rules come from.
    pub community_rules_source: DatabaseSource,
    /// Where this game's Steam DB (the mod catalog) comes from.
    pub catalog_source: DatabaseSource,
    /// Where this game's Use This Instead replacements come from.
    pub replacements_source: DatabaseSource,
    /// Where this game's No Version Warning list comes from.
    pub no_version_warning_source: DatabaseSource,
    /// Sort without first reviewing the active mods' unmet dependencies.
    pub skip_dependency_review: bool,
    /// How many saved lists the history keeps; `None` keeps the default.
    pub history_limit: Option<u32>,
    /// Don't let a mod's `alternatives` satisfy a requirement. Off by default,
    /// so alternatives count.
    pub ignore_alternative_dependencies: bool,
    /// Open the duplicate and unreadable mods panels after a scan that finds some.
    pub review_integrity_after_scan: bool,
    /// Folders of unreadable mods the user chose to ignore, as the scan reported them.
    pub ignored_unreadable: Vec<String>,
    /// Mark the mods that differ from the ones the latest saved game was made with.
    pub compare_last_save: bool,
    /// How many days back a mod counts as recently updated; `None` keeps the default.
    pub recent_update_days: Option<u32>,
    /// The first time the game is launched each day, back up its newest saves.
    pub backup_saves: bool,
    /// How many of the newest saves each backup holds; `None` keeps the default.
    pub backup_saves_count: Option<u32>,
    /// How many backups are kept; `None` keeps the default.
    pub backup_saves_keep: Option<u32>,
    /// Folder holding the game's config (e.g. its active mod list) instead of
    /// the one the game uses by default; `None` keeps the default. Active
    /// lists remain independent even when instances share this folder.
    pub config_dir: Option<PathBuf>,
    /// Leave the mods' load times out of the list. Off by default, so they
    /// show when the game reports them.
    pub hide_load_times: bool,
    /// Offer to install the mod zips that appear in the Downloads folder (games
    /// with a mod portal). Off by default.
    pub offer_downloads: bool,
}

/// Settings that belong to the app, not to one game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default)]
pub struct AppSettings {
    /// Id of the game the user last picked in the game selector.
    pub selected_game: Option<String>,
    /// Start at the game library instead of reopening the selected instance.
    pub start_on_games_screen: bool,
    pub check_updates_on_start: bool,
    /// Look for newer versions of the installed mods when a game's list loads.
    pub check_mod_updates_on_start: bool,
    /// Download the databases again in the background when the app starts.
    pub update_databases_on_start: bool,
    /// Language of the interface (e.g. `en`, `es`); `None` follows the system's.
    pub language: Option<String>,
    /// Light or dark, color theme, font and font size.
    pub appearance: Appearance,
    /// Text editor that opens mod folders and logs; `None` means none is set up.
    pub editor_path: Option<PathBuf>,
    /// Arguments of the editor as the user typed them, split like the launch
    /// options. `%path%` stands for the folder or file to open; without it the
    /// path goes last.
    pub editor_args: String,
    /// Scan again when the mod folders or the Workshop `.acf` change on disk.
    pub watch_mod_folders: bool,
    /// Log debug detail to Oxisort's log file, not only warnings and errors.
    pub diagnostic_log: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            selected_game: None,
            start_on_games_screen: false,
            check_updates_on_start: true,
            check_mod_updates_on_start: false,
            update_databases_on_start: false,
            language: None,
            appearance: Appearance::default(),
            editor_path: None,
            editor_args: String::new(),
            watch_mod_folders: false,
            diagnostic_log: false,
        }
    }
}

fn settings_path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("settings.json")
}

fn app_settings_path(base: &Path) -> PathBuf {
    base.join("app.json")
}

/// Missing or unreadable settings fall back to the defaults.
pub fn load(base: &Path, game_id: &str) -> GameSettings {
    read_json(&settings_path(base, game_id))
}

pub fn save(base: &Path, game_id: &str, settings: &GameSettings) -> Result<(), CommandError> {
    write_json(&settings_path(base, game_id), settings)
}

/// Missing or unreadable settings fall back to the defaults.
pub fn load_app(base: &Path) -> AppSettings {
    read_json(&app_settings_path(base))
}

pub fn save_app(base: &Path, settings: &AppSettings) -> Result<(), CommandError> {
    write_json(&app_settings_path(base), settings)
}

/// Finds the game: the user's folder when set, otherwise auto-detect. The
/// user's config folder, when set, replaces the game's own.
pub fn resolve_paths(
    adapter: &dyn GameAdapter,
    settings: &GameSettings,
) -> Result<GamePaths, CommandError> {
    let mut paths = match &settings.game_dir {
        Some(dir) => adapter.paths_from_game_dir(dir)?,
        None => adapter.detect_paths()?,
    };
    if let Some(config_dir) = &settings.config_dir {
        paths.config_dir = Some(config_dir.clone());
    }
    if let Some(data) = settings
        .private_data_dir
        .as_deref()
        .and_then(|dir| adapter.instance_data(dir))
    {
        paths.config_dir = Some(data.config_dir);
        replace_roots(&mut paths.mod_roots, data.mod_roots);
    }
    for root in &settings.extra_mod_roots {
        if !paths
            .mod_roots
            .iter()
            .any(|existing| existing.path == root.path)
        {
            paths.mod_roots.push(root.clone());
        }
    }
    Ok(paths)
}

/// Puts each instance root in place of the game's root with its label.
fn replace_roots(roots: &mut Vec<ModRoot>, own: Vec<ModRoot>) {
    roots.retain(|root| !own.iter().any(|mine| mine.label == root.label));
    roots.extend(own);
}

pub(crate) fn read_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub(crate) fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), CommandError> {
    let file_error =
        |error: std::io::Error| CommandError::File(format!("{}: {error}", path.display()));
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(file_error)?;
    }
    let json = serde_json::to_string_pretty(value)
        .map_err(|error| CommandError::Internal(error.to_string()))?;
    fs::write(path, json).map_err(file_error)
}
