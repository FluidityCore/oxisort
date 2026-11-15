//! Files that more than one active mod provides at the same path.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{FileConflict, GameAdapter, Mod, file_conflicts};
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;

/// The files more than one mod of `ids` (the active list, in load order)
/// provides, by the folders the game merges. Empty for games without them.
#[tauri::command]
#[specta::specta]
pub async fn list_file_conflicts(
    state: State<'_, AppState>,
    game_id: String,
    ids: Vec<String>,
) -> Result<Vec<FileConflict>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let mods = state.with_game(&game_id, |game| game.mods.clone())?;
    tauri::async_runtime::spawn_blocking(move || conflicts(adapter.as_ref(), &mods, &ids))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// The conflicts among `ids`, each read from the first scanned copy of the mod.
fn conflicts(adapter: &dyn GameAdapter, mods: &[Mod], ids: &[String]) -> Vec<FileConflict> {
    let active: Vec<(String, Vec<String>)> = ids
        .iter()
        .filter_map(|id| mods.iter().find(|found| found.id.id == *id))
        .map(|found| {
            let files = adapter
                .content_dirs(found)
                .iter()
                .flat_map(|dir| relative_files(dir))
                .collect();
            (found.id.id.clone(), files)
        })
        .collect();
    file_conflicts(&active)
}

/// Every file under `dir`, relative to it with `/` separators; none if it doesn't exist.
fn relative_files(dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut pending: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current).into_iter().flatten().flatten() {
            let path = entry.path();
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => pending.push(path),
                Ok(kind) if kind.is_file() => {
                    if let Ok(relative) = path.strip_prefix(dir) {
                        files.push(relative.to_string_lossy().replace('\\', "/"));
                    }
                }
                _ => {}
            }
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_zomboid::{Zomboid, paths_for_game};

    #[test]
    fn zomboid_mods_conflict_over_media_files() {
        let root = std::env::temp_dir().join(format!("oxisort-conflicts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().expect("parent")).expect("create folders");
            fs::write(path, text).expect("write file");
        };
        write("Zomboid/mods/TestA/42/mod.info", "id=TestA");
        write("Zomboid/mods/TestA/42/media/lua/shared/a.lua", "a");
        write("Zomboid/mods/TestA/common/media/ui/logo.png", "a");
        write("Zomboid/mods/TestB/mod.info", "id=TestB");
        write("Zomboid/mods/TestB/media/lua/shared/a.lua", "b");
        write("Zomboid/mods/TestB/mod.info.bak", "not content");
        write("Zomboid/mods/TestC/42/mod.info", "id=TestC");
        write("Zomboid/mods/TestC/42/media/UI/Logo.png", "c");

        let paths = paths_for_game(root.join("game"), Some(root.join("Zomboid")));
        let mods = Zomboid.scan_mods(&paths).mods;
        let ids = ["TestA", "TestB", "TestC"].map(String::from);
        let found = conflicts(&Zomboid, &mods, &ids);
        let listed: Vec<(&str, Vec<&str>)> = found
            .iter()
            .map(|c| (c.path.as_str(), c.mods.iter().map(String::as_str).collect()))
            .collect();
        assert_eq!(
            listed,
            [
                ("lua/shared/a.lua", vec!["TestA", "TestB"]),
                ("ui/logo.png", vec!["TestA", "TestC"]),
            ]
        );
        assert!(conflicts(&oxisort_rimworld::RimWorld, &mods, &ids).is_empty());
        let _ = fs::remove_dir_all(root);
    }
}
