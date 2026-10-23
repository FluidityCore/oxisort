use oxisort_core::{GameAdapter, GamePaths, Issue, ScanReport, sort, validate};
use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::state::{AppState, LoadedGame};

#[derive(Debug, Serialize, specta::Type)]
pub struct ScanResult {
    pub paths: GamePaths,
    pub game_version: Option<String>,
    pub report: ScanReport,
}

#[tauri::command]
#[specta::specta]
pub fn detect_paths(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<GamePaths, CommandError> {
    Ok(state.adapter(&game_id)?.detect_paths()?)
}

/// Detects the game and scans its mods off the main thread.
#[tauri::command]
#[specta::specta]
pub async fn scan_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ScanResult, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let result = tauri::async_runtime::spawn_blocking(move || load(adapter.as_ref()))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))??;
    let game = LoadedGame {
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

fn load(adapter: &dyn GameAdapter) -> Result<ScanResult, CommandError> {
    let paths = adapter.detect_paths()?;
    let report = adapter.scan_mods(&paths);
    let game_version = adapter.game_version(&paths);
    Ok(ScanResult {
        paths,
        game_version,
        report,
    })
}
