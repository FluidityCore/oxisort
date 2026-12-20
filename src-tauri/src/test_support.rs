//! Test-only fake game, so app tests don't depend on a real adapter.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxisort_core::{
    AdapterError, FileFilter, GameAdapter, GameId, GamePaths, RuleSet, ScanReport, SortRules,
};

use crate::state::AppState;

pub const EXAMPLE_ID: &str = "example";
pub const EXAMPLE_NAME: &str = "Example Game";

/// A game that is never installed: it detects nothing and scans no mods.
pub struct ExampleGame;

fn not_found() -> AdapterError {
    AdapterError::GameNotFound(EXAMPLE_NAME.into())
}

impl GameAdapter for ExampleGame {
    fn id(&self) -> GameId {
        GameId::new(EXAMPLE_ID)
    }

    fn display_name(&self) -> &'static str {
        EXAMPLE_NAME
    }

    fn detect_paths(&self) -> Result<GamePaths, AdapterError> {
        Err(not_found())
    }

    fn paths_from_game_dir(&self, _game_dir: &Path) -> Result<GamePaths, AdapterError> {
        Err(not_found())
    }

    fn scan_mods(&self, _paths: &GamePaths) -> ScanReport {
        ScanReport {
            mods: vec![],
            issues: vec![],
            official: vec![],
        }
    }

    fn sort_rules(&self) -> SortRules {
        SortRules {
            tiers: vec![],
            default_tier: 0,
        }
    }

    fn game_version(&self, _paths: &GamePaths) -> Option<String> {
        None
    }

    fn read_active(&self, _paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
        Ok(None)
    }

    fn write_active(&self, _paths: &GamePaths, _ids: &[String]) -> Result<(), AdapterError> {
        Ok(())
    }

    fn community_rules_url(&self) -> Option<&'static str> {
        None
    }

    fn parse_community_rules(&self, _text: &str) -> Result<RuleSet, AdapterError> {
        Ok(RuleSet::default())
    }

    /// Runs the code of every active mod without asking.
    fn trusted_code(&self, active: &[oxisort_core::Mod]) -> Vec<String> {
        active.iter().map(|found| found.id.id.clone()).collect()
    }

    fn executable(&self, _paths: &GamePaths) -> Option<PathBuf> {
        None
    }

    fn mod_list_filter(&self) -> FileFilter {
        FileFilter {
            name: "Example mod list",
            extensions: &["txt"],
            default_file_name: "modlist.txt",
        }
    }

    fn parse_mod_list(&self, text: &str) -> Result<Vec<String>, AdapterError> {
        Ok(text.lines().map(str::to_string).collect())
    }

    fn export_mod_list(&self, ids: &[String], _game_version: Option<&str>) -> String {
        ids.join("\n")
    }
}

/// An app state whose only game is [`ExampleGame`].
pub fn example_state(config_dir: PathBuf) -> AppState {
    AppState::with_adapters(config_dir, vec![Arc::new(ExampleGame)])
}

/// Records what the app logs, to assert on it. The `log` crate allows one
/// logger per process, so tests share this one and look for their own text.
struct CaptureLog;

static CAPTURED: std::sync::Mutex<Vec<(log::Level, String)>> = std::sync::Mutex::new(Vec::new());

impl log::Log for CaptureLog {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        if let Ok(mut captured) = CAPTURED.lock() {
            captured.push((record.level(), record.args().to_string()));
        }
    }

    fn flush(&self) {}
}

/// Installs the capturing logger (once) at the debug level.
pub fn capture_logs() {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    INSTALLED.call_once(|| {
        if log::set_logger(&CaptureLog).is_ok() {
            log::set_max_level(log::LevelFilter::Debug);
        }
    });
}

/// Every captured record at `level` or more severe whose text has all of `parts`.
pub fn logged(level: log::Level, parts: &[&str]) -> bool {
    CAPTURED.lock().is_ok_and(|captured| {
        captured
            .iter()
            .any(|(found, text)| *found <= level && parts.iter().all(|part| text.contains(part)))
    })
}
