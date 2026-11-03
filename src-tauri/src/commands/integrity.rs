//! Resolving duplicate and unreadable mods: deleting one folder at a time and
//! the settings of the panels that do it.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use tauri::{AppHandle, Emitter, State};

use crate::commands::deletion::{DeleteResult, PROTECTED_SOURCES, trash_all};
use crate::error::CommandError;
use crate::folder_stats::{FolderStats, folder_stats};
use crate::settings::{self, GameSettings};
use crate::state::{AppState, LoadedGame};

#[tauri::command]
#[specta::specta]
pub fn choose_mod_copy(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
    path: PathBuf,
) -> Result<(), CommandError> {
    let mods = crate::mod_copies::choose(&state, &game_id, &mod_id, &path)?;
    notify_copies(&app, &game_id, mods)
}

pub(crate) fn notify_copies(
    app: &AppHandle,
    game_id: &str,
    mods: Vec<oxisort_core::Mod>,
) -> Result<(), CommandError> {
    app.emit("mod-copies-changed", (game_id, mods))
        .map_err(|error| CommandError::Internal(error.to_string()))
}

pub(crate) fn import_copies(
    app: &AppHandle,
    state: &AppState,
    game_id: &str,
    ids: &[String],
) -> Result<(), CommandError> {
    let mods = crate::mod_copies::import(state, game_id, ids)?;
    notify_copies(app, game_id, mods)
}

/// Moves the folders at `paths` to the recycle bin. Each is either a scanned mod's
/// folder (one copy of a duplicated id) or something inside a mod root that the
/// scan couldn't read as a mod. Nothing is deleted if one is anywhere else or
/// in a protected source.
#[tauri::command]
#[specta::specta]
pub async fn delete_mod_folders(
    state: State<'_, AppState>,
    game_id: String,
    paths: Vec<String>,
) -> Result<DeleteResult, CommandError> {
    let folders = state.with_game(&game_id, |game| plan(game, &paths))??;
    tauri::async_runtime::spawn_blocking(move || trash_all(folders))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// Folder stats of the scanned mods at `paths`, by path. Paths that aren't a
/// scanned mod's folder are left out, so the UI can't have others measured.
#[tauri::command]
#[specta::specta]
pub async fn copy_stats(
    state: State<'_, AppState>,
    game_id: String,
    paths: Vec<String>,
) -> Result<HashMap<String, FolderStats>, CommandError> {
    let known = state.with_game(&game_id, |game| scanned_folders(game, &paths))?;
    tauri::async_runtime::spawn_blocking(move || {
        known
            .into_iter()
            .map(|(path, folder)| (path, folder_stats(&folder)))
            .collect()
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))
}

/// Saves whether the panels open by themselves after a scan that finds something to review.
#[tauri::command]
#[specta::specta]
pub fn set_review_integrity_after_scan(
    state: State<'_, AppState>,
    game_id: String,
    enabled: bool,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.review_integrity_after_scan = enabled;
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// Saves the folders of unreadable mods the user doesn't want to be told about.
#[tauri::command]
#[specta::specta]
pub fn set_ignored_unreadable(
    state: State<'_, AppState>,
    game_id: String,
    paths: Vec<String>,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.ignored_unreadable = paths;
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// The requested paths that are a scanned mod's folder, each with that folder.
fn scanned_folders(game: &LoadedGame, paths: &[String]) -> Vec<(String, PathBuf)> {
    paths
        .iter()
        .filter(|path| game.mods.iter().any(|found| found.path == Path::new(path)))
        .map(|path| (path.clone(), PathBuf::from(path)))
        .collect()
}

/// The path and mod folder to delete for each requested path (once each), or
/// why one of them can't be deleted.
fn plan(game: &LoadedGame, paths: &[String]) -> Result<Vec<(String, PathBuf)>, CommandError> {
    let mut seen = HashSet::new();
    let mut folders = Vec::new();
    for path in paths {
        let folder = mod_folder(game, Path::new(path))?;
        if seen.insert(folder.clone()) {
            folders.push((path.clone(), folder));
        }
    }
    Ok(folders)
}

/// The mod folder `path` belongs to: the scanned mod's own, or the subfolder of
/// a mod root that holds `path` (an unreadable mod's `About.xml` is inside it).
fn mod_folder(game: &LoadedGame, path: &Path) -> Result<PathBuf, CommandError> {
    let (source, folder) = match game.mods.iter().find(|found| found.path == path) {
        Some(found) => (found.source.as_str(), path.to_path_buf()),
        None => game
            .paths
            .mod_roots
            .iter()
            .find_map(|root| {
                let inside = path.strip_prefix(&root.path).ok()?;
                let mut parts = inside.components();
                let Some(Component::Normal(first)) = parts.next() else {
                    return None;
                };
                parts
                    .all(|part| matches!(part, Component::Normal(_)))
                    .then(|| (root.label.as_str(), root.path.join(first)))
            })
            .ok_or_else(|| {
                CommandError::Unavailable(format!("{} isn't a mod folder", path.display()))
            })?,
    };
    if PROTECTED_SOURCES.contains(&source) {
        return Err(CommandError::Unavailable(format!(
            "{} can't be deleted",
            path.display()
        )));
    }
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use oxisort_core::{GameId, GamePaths, Mod, ModId, ModRoot};

    use super::*;

    fn installed(id: &str, source: &str, folder: &str) -> Mod {
        Mod {
            id: ModId::new(GameId::new("testgame"), id),
            name: id.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: PathBuf::from("roots").join(source).join(folder),
            source: source.into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: HashMap::new(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::Value::Null,
        }
    }

    fn game(mods: Vec<Mod>) -> LoadedGame {
        let root = |label: &str| ModRoot {
            label: label.into(),
            path: PathBuf::from("roots").join(label),
        };
        LoadedGame {
            paths: GamePaths {
                game_dir: PathBuf::from("roots"),
                mod_roots: vec![root("official"), root("local"), root("workshop")],
                config_dir: None,
            },
            mods,
            version: None,
            rules: None,
        }
    }

    fn path(source: &str, rest: &[&str]) -> String {
        let mut path = PathBuf::from("roots").join(source);
        path.extend(rest);
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn plans_one_copy_of_a_duplicated_id() {
        let game = game(vec![
            installed("a", "local", "first"),
            installed("a", "local", "second"),
        ]);
        let second = path("local", &["second"]);
        let folders =
            plan(&game, std::slice::from_ref(&second)).expect("a local copy can be deleted");
        assert_eq!(folders, [(second, PathBuf::from("roots/local/second"))]);
    }

    #[test]
    fn plans_the_mod_folder_of_an_unreadable_file() {
        let game = game(Vec::new());
        let about = path("local", &["broken", "About", "About.xml"]);
        let folders = plan(&game, &[about.clone(), path("local", &["broken"])]).expect("plan");
        assert_eq!(folders, [(about, PathBuf::from("roots/local/broken"))]);
    }

    #[test]
    fn refuses_protected_sources_and_other_places() {
        let game = game(vec![installed("a", "workshop", "shared")]);
        for refused in [
            path("workshop", &["shared"]),
            path("official", &["Core"]),
            path("workshop", &["unread", "About"]),
            "elsewhere/mod".to_string(),
            "roots/local".to_string(),
            path("local", &[".."]),
            path("local", &["ok", "..", "..", "official", "Core"]),
            path("local", &["ok", "..", "other"]),
        ] {
            let result = plan(&game, &[path("local", &["ok"]), refused]);
            assert!(matches!(result, Err(CommandError::Unavailable(_))));
        }
    }

    #[test]
    fn only_scanned_folders_are_measured() {
        let game = game(vec![installed("a", "local", "first")]);
        let asked = [path("local", &["first"]), path("local", &["other"])];
        let known = scanned_folders(&game, &asked);
        assert_eq!(known.len(), 1);
        assert_eq!(known[0].0, asked[0]);
    }
}
