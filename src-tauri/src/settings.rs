//! Per-game user settings, stored as `<app config dir>/<game_id>/settings.json`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CommandError;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct GameSettings {
    /// Game folder chosen by the user; `None` means auto-detect.
    pub game_dir: Option<PathBuf>,
}

fn settings_path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("settings.json")
}

/// Missing or unreadable settings fall back to the defaults.
pub fn load(base: &Path, game_id: &str) -> GameSettings {
    fs::read_to_string(settings_path(base, game_id))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(base: &Path, game_id: &str, settings: &GameSettings) -> Result<(), CommandError> {
    let path = settings_path(base, game_id);
    let file_error =
        |error: std::io::Error| CommandError::File(format!("{}: {error}", path.display()));
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(file_error)?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|error| CommandError::Internal(error.to_string()))?;
    fs::write(&path, json).map_err(file_error)
}
