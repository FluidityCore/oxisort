use std::path::PathBuf;

use oxisort_core::{GameAdapter, GamePaths, Issue, ScanIssue, ScanReport, sort, validate};
use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::settings;
use crate::state::{AppState, LoadedGame};

#[derive(Debug, Serialize, specta::Type)]
pub struct ScanResult {
    pub paths: GamePaths,
    pub game_version: Option<String>,
    pub report: ScanReport,
    /// The game's own active list in load order, or `None` if it doesn't
    /// exist yet (then it can't be saved either).
    pub active: Option<Vec<String>>,
}

#[tauri::command]
#[specta::specta]
pub fn detect_paths(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<GamePaths, CommandError> {
    Ok(state.adapter(&game_id)?.detect_paths()?)
}

/// Finds the game (manual folder or auto-detect), scans its mods and reads
/// its active list off the main thread.
#[tauri::command]
#[specta::specta]
pub async fn scan_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ScanResult, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let game_dir = settings::load(&state.config_dir, &game_id).game_dir;
    let result = tauri::async_runtime::spawn_blocking(move || load(adapter.as_ref(), game_dir))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))??;
    let game = LoadedGame {
        paths: result.paths.clone(),
        mods: result.report.mods.clone(),
        version: result.game_version.clone(),
    };
    state.store(&game_id, game)?;
    Ok(result)
}

/// Returns `active_ids` in a valid load order.
#[tauri::command]
#[specta::specta]
pub fn sort_mods(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<Vec<String>, CommandError> {
    let rules = state.adapter(&game_id)?.sort_rules();
    let active = state.with_game(&game_id, |game| game.select(&active_ids))?;
    let order = sort(&active, &rules)?;
    Ok(order.into_iter().map(|id| id.id).collect())
}

#[tauri::command]
#[specta::specta]
pub fn validate_mods(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<Vec<Issue>, CommandError> {
    state.with_game(&game_id, |game| {
        validate(
            &game.select(&active_ids),
            &game.mods,
            game.version.as_deref(),
        )
    })
}

/// Writes `active_ids` as the game's active list. Only allowed once the game
/// has created that list itself.
#[tauri::command]
#[specta::specta]
pub fn save_active(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    if adapter.read_active(&paths)?.is_none() {
        return Err(CommandError::NoActiveList);
    }
    Ok(adapter.write_active(&paths, &active_ids)?)
}

/// Uses the user's game folder when set, otherwise auto-detects.
fn load(adapter: &dyn GameAdapter, game_dir: Option<PathBuf>) -> Result<ScanResult, CommandError> {
    let paths = match game_dir {
        Some(dir) => adapter.paths_from_game_dir(&dir)?,
        None => adapter.detect_paths()?,
    };
    let mut report = adapter.scan_mods(&paths);
    let game_version = adapter.game_version(&paths);
    // A broken active list shouldn't hide the mods: report it and go on.
    let active = adapter.read_active(&paths).unwrap_or_else(|error| {
        report.issues.push(ScanIssue {
            path: paths.config_dir.clone().unwrap_or_default(),
            message: error.to_string(),
        });
        None
    });
    Ok(ScanResult {
        paths,
        game_version,
        report,
        active,
    })
}
