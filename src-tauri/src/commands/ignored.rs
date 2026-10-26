use tauri::State;

use crate::error::CommandError;
use crate::ignored_issues::{self, IgnoredIssue};
use crate::state::AppState;

#[tauri::command]
#[specta::specta]
pub fn list_ignored_issues(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<IgnoredIssue>, CommandError> {
    state.adapter(&game_id)?;
    Ok(ignored_issues::load(&state.config_dir, &game_id))
}

/// Hides `entry` from validation results. Returns the ignored list.
#[tauri::command]
#[specta::specta]
pub fn ignore_issue(
    state: State<'_, AppState>,
    game_id: String,
    entry: IgnoredIssue,
) -> Result<Vec<IgnoredIssue>, CommandError> {
    update(&state, &game_id, |list| {
        ignored_issues::with_entry(list, entry)
    })
}

/// Shows `entry` again. Returns the ignored list.
#[tauri::command]
#[specta::specta]
pub fn unignore_issue(
    state: State<'_, AppState>,
    game_id: String,
    entry: IgnoredIssue,
) -> Result<Vec<IgnoredIssue>, CommandError> {
    update(&state, &game_id, |list| {
        ignored_issues::without_entry(list, &entry)
    })
}

fn update(
    state: &AppState,
    game_id: &str,
    change: impl FnOnce(Vec<IgnoredIssue>) -> Vec<IgnoredIssue>,
) -> Result<Vec<IgnoredIssue>, CommandError> {
    state.adapter(game_id)?;
    let list = change(ignored_issues::load(&state.config_dir, game_id));
    ignored_issues::save(&state.config_dir, game_id, &list)?;
    Ok(list)
}
