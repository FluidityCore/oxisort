use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{GameId, Mod, SortRules};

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

/// A mod folder that couldn't be read. Scanning continues past it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ScanIssue {
    pub path: PathBuf,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ScanReport {
    pub mods: Vec<Mod>,
    pub issues: Vec<ScanIssue>,
}

#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    #[error("game installation not found: {0}")]
    GameNotFound(String),
}

/// Implemented once per supported game.
pub trait GameAdapter: Send + Sync {
    fn id(&self) -> GameId;
    fn detect_paths(&self) -> Result<GamePaths, AdapterError>;
    fn scan_mods(&self, paths: &GamePaths) -> ScanReport;
    fn sort_rules(&self) -> SortRules;
    /// Installed game version, used to check mods' supported versions.
    fn game_version(&self, paths: &GamePaths) -> Option<String>;
}
