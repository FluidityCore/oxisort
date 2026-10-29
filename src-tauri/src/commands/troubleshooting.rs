use std::path::{Path, PathBuf};

use oxisort_core::{ConfigReset, GameAdapter};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::state::AppState;
use crate::steam_utilities::{self, SteamUtility, validate_url};
use crate::url::open_url;

/// A group of config files that can be reset, as the UI shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ConfigResetInfo {
    pub id: String,
    pub label: String,
    pub description: String,
    /// Names of the files that would go to the trash.
    pub files: Vec<String>,
}

/// A file that couldn't be moved to the trash.
#[derive(Debug, Serialize, specta::Type)]
pub struct ResetFailure {
    pub file: String,
    pub reason: String,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct ConfigResetResult {
    /// Names of the files now in the trash.
    pub moved: Vec<String>,
    pub failed: Vec<ResetFailure>,
}

/// The config file groups that can be reset, omitting groups with no files.
#[tauri::command]
#[specta::specta]
pub fn list_config_resets(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<ConfigResetInfo>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let resets = resets_of(&state, adapter.as_ref(), &game_id)?;
    Ok(resets.iter().map(info).collect())
}

/// Moves the files of one reset group to the trash. The files are found again
/// here, so the UI only names the group.
#[tauri::command]
#[specta::specta]
pub async fn reset_config(
    state: State<'_, AppState>,
    game_id: String,
    reset_id: String,
) -> Result<ConfigResetResult, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let resets = resets_of(&state, adapter.as_ref(), &game_id)?;
    let files = find_reset(resets, &reset_id)?.files;
    tauri::async_runtime::spawn_blocking(move || trash_all(files))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// Asks Steam to verify the game's files.
#[tauri::command]
#[specta::specta]
pub fn verify_game_files(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), CommandError> {
    let app_id = state
        .adapter(&game_id)?
        .steam_app_id()
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} is not on Steam")))?;
    open_url(&app, &validate_url(app_id))
}

/// What a Steam utility did.
#[derive(Debug, Serialize, specta::Type)]
pub struct SteamUtilityResult {
    /// Files and folders deleted, or `.acf` entries dropped.
    pub removed: u32,
    /// `steam://` URLs handed to Steam.
    pub opened: u32,
    pub failed: Vec<ResetFailure>,
}

/// What a Steam utility would delete or ask Steam to do, for the confirmation:
/// names of files and folders, Workshop item ids or Steam app ids. Empty if
/// there is nothing to do. Nothing is changed.
#[tauri::command]
#[specta::specta]
pub async fn preview_steam_utility(
    state: State<'_, AppState>,
    game_id: String,
    utility: SteamUtility,
) -> Result<Vec<String>, CommandError> {
    let context = steam_context(&state, &game_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        steam_utilities::plan(utility, &context).map(|plan| plan.items)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Runs a Steam utility: deletes what it plans to and hands its `steam://`
/// URLs to Steam. The plan is made again here, so the UI only names the utility.
#[tauri::command]
#[specta::specta]
pub async fn run_steam_utility(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    utility: SteamUtility,
) -> Result<SteamUtilityResult, CommandError> {
    let context = steam_context(&state, &game_id)?;
    let (plan, outcome) = tauri::async_runtime::spawn_blocking(move || {
        let plan = steam_utilities::plan(utility, &context)?;
        let outcome = steam_utilities::apply(&plan)?;
        Ok::<_, CommandError>((plan, outcome))
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    for url in &plan.urls {
        open_url(&app, url)?;
    }
    Ok(SteamUtilityResult {
        removed: outcome.removed,
        opened: u32::try_from(plan.urls.len()).unwrap_or(u32::MAX),
        failed: outcome.failed,
    })
}

fn steam_context(
    state: &AppState,
    game_id: &str,
) -> Result<steam_utilities::Context, CommandError> {
    let adapter = state.adapter(game_id)?;
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    steam_utilities::context(adapter.as_ref(), &paths)
}

fn resets_of(
    state: &AppState,
    adapter: &dyn GameAdapter,
    game_id: &str,
) -> Result<Vec<ConfigReset>, CommandError> {
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    Ok(adapter.config_resets(&paths))
}

fn info(reset: &ConfigReset) -> ConfigResetInfo {
    ConfigResetInfo {
        id: reset.id.clone(),
        label: reset.label.clone(),
        description: reset.description.clone(),
        files: reset.files.iter().map(|file| file_name(file)).collect(),
    }
}

fn find_reset(resets: Vec<ConfigReset>, id: &str) -> Result<ConfigReset, CommandError> {
    resets
        .into_iter()
        .find(|reset| reset.id == id)
        .ok_or_else(|| CommandError::Unavailable(format!("nothing to reset for {id}")))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn trash_all(files: Vec<PathBuf>) -> ConfigResetResult {
    let mut result = ConfigResetResult {
        moved: Vec::new(),
        failed: Vec::new(),
    };
    for path in files {
        let file = file_name(&path);
        match trash::delete(&path) {
            Ok(()) => result.moved.push(file),
            Err(error) => result.failed.push(ResetFailure {
                file,
                reason: error.to_string(),
            }),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reset(id: &str, files: &[&str]) -> ConfigReset {
        ConfigReset {
            id: id.into(),
            label: format!("{id} label"),
            description: format!("{id} description"),
            files: files
                .iter()
                .map(|file| PathBuf::from("Config").join(file))
                .collect(),
        }
    }

    #[test]
    fn describes_a_group_by_file_names_not_paths() {
        let described = info(&reset("mods", &["A.xml", "B.xml"]));
        assert_eq!(described.files, ["A.xml", "B.xml"]);
        assert_eq!(described.label, "mods label");
    }

    #[test]
    fn finds_only_groups_the_adapter_lists() {
        let resets = vec![reset("mods", &["A.xml"]), reset("game", &["B.xml"])];
        let found = find_reset(resets.clone(), "game").expect("listed group");
        assert_eq!(found.files, [PathBuf::from("Config").join("B.xml")]);
        let refused = find_reset(resets, "../elsewhere");
        assert!(matches!(refused, Err(CommandError::Unavailable(_))));
    }

    #[test]
    fn reports_files_that_cannot_be_trashed() {
        let name = format!("oxisort-no-such-{}.xml", std::process::id());
        let result = trash_all(vec![std::env::temp_dir().join(name)]);
        assert!(result.moved.is_empty());
        assert_eq!(result.failed.len(), 1);
        assert!(result.failed[0].file.starts_with("oxisort-no-such-"));
    }
}
