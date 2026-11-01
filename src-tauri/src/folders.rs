//! Resolves folder identifiers exclusively from backend-owned paths.

use std::path::{Path, PathBuf};

use oxisort_core::GamePaths;
use serde::{Deserialize, Serialize};

use crate::diagnostic_log;
use crate::error::CommandError;
use crate::state::AppState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind")]
pub enum FolderId {
    Game,
    Config,
    Logs,
    /// Oxisort's own log files.
    AppLogs,
    ModRoot {
        label: String,
    },
    App,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct Folder {
    pub id: FolderId,
}

/// Pure resolution: unknown paths are omitted; existence is checked separately.
fn resolve(paths: Option<&GamePaths>, logs: Option<&Path>, app: &Path) -> Vec<(Folder, PathBuf)> {
    let mut folders = Vec::new();
    if let Some(paths) = paths {
        folders.push(entry(FolderId::Game, &paths.game_dir));
        if let Some(config) = &paths.config_dir {
            folders.push(entry(FolderId::Config, config));
        }
        if let Some(logs) = logs {
            folders.push(entry(FolderId::Logs, logs));
        }
        folders.extend(paths.mod_roots.iter().map(|root| {
            entry(
                FolderId::ModRoot {
                    label: root.label.clone(),
                },
                &root.path,
            )
        }));
    }
    folders.push(entry(FolderId::App, app));
    folders.push(entry(FolderId::AppLogs, &diagnostic_log::logs_dir(app)));
    folders
}

fn entry(id: FolderId, path: &Path) -> (Folder, PathBuf) {
    (Folder { id }, path.to_path_buf())
}

fn known_folders(state: &AppState, game_id: &str) -> Result<Vec<(Folder, PathBuf)>, CommandError> {
    let adapter = state.adapter(game_id)?;
    let paths = match state.with_game(game_id, |game| game.paths.clone()) {
        Ok(paths) => Some(paths),
        Err(CommandError::NotScanned(_)) => None,
        Err(error) => return Err(error),
    };
    let logs = paths.as_ref().and_then(|paths| adapter.log_dir(paths));
    Ok(resolve(paths.as_ref(), logs.as_deref(), &state.config_dir))
}

pub fn list(state: &AppState, game_id: &str) -> Result<Vec<Folder>, CommandError> {
    Ok(known_folders(state, game_id)?
        .into_iter()
        .filter(|(_, path)| path.is_dir())
        .map(|(folder, _)| folder)
        .collect())
}

pub fn path(state: &AppState, game_id: &str, id: &FolderId) -> Result<PathBuf, CommandError> {
    known_folders(state, game_id)?
        .into_iter()
        .find(|(folder, path)| &folder.id == id && path.is_dir())
        .map(|(_, path)| path)
        .ok_or_else(|| CommandError::File(format!("Folder {id:?} is unavailable")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{EXAMPLE_ID, example_state};
    use oxisort_core::ModRoot;

    #[test]
    fn resolves_all_known_folders_and_mod_roots() {
        let paths = GamePaths {
            game_dir: "game".into(),
            config_dir: Some("config".into()),
            mod_roots: vec![ModRoot {
                label: "local".into(),
                path: "mods".into(),
            }],
        };
        let folders = resolve(Some(&paths), Some(Path::new("logs")), Path::new("app"));
        let actual: Vec<_> = folders
            .iter()
            .map(|(folder, path)| (folder.id.clone(), path.as_path()))
            .collect();
        assert_eq!(
            actual,
            vec![
                (FolderId::Game, Path::new("game")),
                (FolderId::Config, Path::new("config")),
                (FolderId::Logs, Path::new("logs")),
                (
                    FolderId::ModRoot {
                        label: "local".into()
                    },
                    Path::new("mods")
                ),
                (FolderId::App, Path::new("app")),
                (FolderId::AppLogs, Path::new("app").join("logs").as_path()),
            ]
        );
    }

    #[test]
    fn omits_unknown_config_and_logs() {
        let paths = GamePaths {
            game_dir: "game".into(),
            config_dir: None,
            mod_roots: vec![],
        };
        let folders = resolve(Some(&paths), None, Path::new("app"));
        assert_eq!(folders.len(), 3);
        assert_eq!(folders[0].0.id, FolderId::Game);
        assert_eq!(folders[1].0.id, FolderId::App);
        assert_eq!(folders[2].0.id, FolderId::AppLogs);
    }

    #[test]
    fn app_folders_are_available_before_scanning() {
        let folders = resolve(None, None, Path::new("app"));
        assert_eq!(folders.len(), 2);
        assert_eq!(folders[0].0.id, FolderId::App);
        assert_eq!(folders[1].0.id, FolderId::AppLogs);
    }

    #[test]
    fn missing_folders_are_filtered_and_cannot_be_opened() {
        let state = example_state(PathBuf::new());
        assert!(list(&state, EXAMPLE_ID).unwrap().is_empty());
        assert!(matches!(
            path(&state, EXAMPLE_ID, &FolderId::App),
            Err(CommandError::File(_))
        ));
        let arbitrary = FolderId::ModRoot {
            label: "../arbitrary".into(),
        };
        assert!(matches!(
            path(&state, EXAMPLE_ID, &arbitrary),
            Err(CommandError::File(_))
        ));
    }

    #[test]
    fn opening_re_resolves_the_current_backend_paths() {
        let existing = std::env::temp_dir();
        let state = example_state(existing.clone());
        let loaded = |game_dir| crate::state::LoadedGame {
            paths: GamePaths {
                game_dir,
                config_dir: None,
                mod_roots: vec![],
            },
            mods: vec![],
            version: None,
            rules: None,
        };
        state.store(EXAMPLE_ID, loaded(existing.clone())).unwrap();
        assert_eq!(path(&state, EXAMPLE_ID, &FolderId::Game).unwrap(), existing);
        state.store(EXAMPLE_ID, loaded(PathBuf::new())).unwrap();
        assert!(matches!(
            path(&state, EXAMPLE_ID, &FolderId::Game),
            Err(CommandError::File(_))
        ));
        let listed = list(&state, EXAMPLE_ID).unwrap();
        assert!(listed.iter().any(|folder| folder.id == FolderId::App));
        assert!(!listed.iter().any(|folder| folder.id == FolderId::Game));
    }

    #[test]
    fn regular_files_are_not_folder_targets() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let state = example_state(file);
        assert!(list(&state, EXAMPLE_ID).unwrap().is_empty());
        assert!(matches!(
            path(&state, EXAMPLE_ID, &FolderId::App),
            Err(CommandError::File(_))
        ));
    }
}
