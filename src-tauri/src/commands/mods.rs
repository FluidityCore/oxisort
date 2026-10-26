use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, GamePaths, Issue, RuleSet, ScanIssue, ScanReport, sort, validate};
use serde::Serialize;
use tauri::State;

use crate::community_rules::{self, CommunityRules};
use crate::error::CommandError;
use crate::history;
use crate::ignored_issues;
use crate::settings;
use crate::state::{AppState, LoadedGame};
use crate::user_rules;

#[derive(Debug, Serialize, specta::Type)]
pub struct ScanResult {
    pub paths: GamePaths,
    pub game_version: Option<String>,
    pub report: ScanReport,
    /// The game's own active list in load order, or `None` if it doesn't
    /// exist yet (then it can't be saved either).
    pub active: Option<Vec<String>>,
    /// Downloaded community rules, limited to the installed mods.
    pub community_rules: Option<CommunityRules>,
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
/// its active list and cached community rules off the main thread.
#[tauri::command]
#[specta::specta]
pub async fn scan_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ScanResult, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let game_dir = settings::load(&state.config_dir, &game_id).game_dir;
    let base = state.config_dir.clone();
    let id = game_id.clone();
    let (result, rules) =
        tauri::async_runtime::spawn_blocking(move || load(adapter.as_ref(), game_dir, &base, &id))
            .await
            .map_err(|error| CommandError::Internal(error.to_string()))??;
    let game = LoadedGame {
        paths: result.paths.clone(),
        mods: result.report.mods.clone(),
        version: result.game_version.clone(),
        rules,
    };
    state.store(&game_id, game)?;
    Ok(result)
}

/// Returns `active_ids` in a valid load order, community and user rules included.
#[tauri::command]
#[specta::specta]
pub fn sort_mods(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<Vec<String>, CommandError> {
    let base = state.adapter(&game_id)?.sort_rules();
    let (active, rules) = state.with_game(&game_id, |game| {
        (game.select_with_rules(&active_ids), game.sort_rules(base))
    })?;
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
    let issues = state.with_game(&game_id, |game| {
        validate(
            &game.select_with_rules(&active_ids),
            &game.mods,
            game.version.as_deref(),
        )
    })?;
    let ignored = ignored_issues::load(&state.config_dir, &game_id);
    Ok(ignored_issues::without_ignored(issues, &ignored))
}

/// Ids of installed mods outside `active_ids` that the list requires,
/// directly or through each other. Community rules add no requirements, so
/// they don't matter here.
#[tauri::command]
#[specta::specta]
pub fn inactive_dependencies(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<Vec<String>, CommandError> {
    state.with_game(&game_id, |game| {
        oxisort_core::inactive_dependencies(&game.select(&active_ids), &game.mods)
    })
}

/// Writes `active_ids` as the game's active list, then adds it to the history.
/// Only allowed once the game has created that list itself.
#[tauri::command]
#[specta::specta]
pub fn save_active(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let (paths, version) =
        state.with_game(&game_id, |game| (game.paths.clone(), game.version.clone()))?;
    if adapter.read_active(&paths)?.is_none() {
        return Err(CommandError::NoActiveList);
    }
    adapter.write_active(&paths, &active_ids)?;
    // The game's file is already written: a history failure must not fail the save.
    if let Err(error) =
        history::record(&state.config_dir, &game_id, version.as_deref(), &active_ids)
    {
        eprintln!("failed to record the mod list history: {error:?}");
    }
    Ok(())
}

/// Uses the user's game folder when set, otherwise auto-detects.
fn load(
    adapter: &dyn GameAdapter,
    game_dir: Option<PathBuf>,
    base: &Path,
    game_id: &str,
) -> Result<(ScanResult, Option<RuleSet>), CommandError> {
    let paths = settings::resolve_paths(adapter, game_dir)?;
    let mut report = adapter.scan_mods(&paths);
    let game_version = adapter.game_version(&paths);
    // Broken optional files shouldn't hide the mods: report them and go on.
    let active = adapter.read_active(&paths).unwrap_or_else(|error| {
        report.issues.push(issue(
            paths.config_dir.clone().unwrap_or_default(),
            error.to_string(),
        ));
        None
    });
    let rules = community_rules::load(base, game_id, adapter).unwrap_or_else(|error| {
        report
            .issues
            .push(issue(base.join(game_id), describe(&error)));
        None
    });
    let community_rules = rules.as_ref().map(|(rules, downloaded_at)| CommunityRules {
        downloaded_at: *downloaded_at,
        total_mods: community_rules::mod_count(rules),
        rules: rules.restricted_to(report.mods.iter().map(|m| m.id.id.as_str())),
    });
    let result = ScanResult {
        paths,
        game_version,
        report,
        active,
        community_rules,
    };
    let user = user_rules::load(base, game_id);
    let effective = user_rules::effective(rules.map(|(rules, _)| rules), &user);
    Ok((result, effective))
}

fn issue(path: PathBuf, message: String) -> ScanIssue {
    ScanIssue { path, message }
}

fn describe(error: &CommandError) -> String {
    format!("community rules: {error:?}")
}
