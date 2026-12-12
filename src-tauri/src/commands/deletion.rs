use std::collections::HashSet;
use std::path::PathBuf;

use oxisort_core::Mod;
use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;

/// Sources whose mods are never deleted from here: the game's own content, and
/// the workshop's, which is unsubscribed rather than deleted.
pub(crate) const PROTECTED_SOURCES: [&str; 2] = ["official", "workshop"];

/// A mod whose folder couldn't be moved to the recycle bin.
#[derive(Debug, Serialize, specta::Type)]
pub struct DeleteFailure {
    pub mod_id: String,
    pub reason: String,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct DeleteResult {
    /// Ids of the mods whose folder is now in the recycle bin.
    pub deleted: Vec<String>,
    pub failed: Vec<DeleteFailure>,
}

/// Moves the folders of scanned local mods to the recycle bin. Nothing is
/// deleted if any id isn't scanned or comes from a protected source.
#[tauri::command]
#[specta::specta]
pub async fn delete_mods(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<DeleteResult, CommandError> {
    let folders = state.with_game(&game_id, |game| plan(&game.mods, &mod_ids))??;
    tauri::async_runtime::spawn_blocking(move || trash_all(folders))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// The id and folder of each mod to delete (once each, the selected copy
/// placed first by the scan), or why one of them can't be deleted.
pub(crate) fn plan(mods: &[Mod], ids: &[String]) -> Result<Vec<(String, PathBuf)>, CommandError> {
    let mut seen = HashSet::new();
    let mut folders = Vec::new();
    for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
        let found = mods
            .iter()
            .find(|found| found.id.id == *id)
            .ok_or_else(|| CommandError::UnknownMod(id.clone()))?;
        if PROTECTED_SOURCES.contains(&found.source.as_str()) {
            return Err(CommandError::Unavailable(format!("{id} can't be deleted")));
        }
        folders.push((id.clone(), found.path.clone()));
    }
    Ok(folders)
}

pub(crate) fn trash_all(folders: Vec<(String, PathBuf)>) -> DeleteResult {
    let mut result = DeleteResult {
        deleted: Vec::new(),
        failed: Vec::new(),
    };
    for (mod_id, path) in folders {
        match trash::delete(&path) {
            Ok(()) => result.deleted.push(mod_id),
            Err(error) => result.failed.push(DeleteFailure {
                mod_id,
                reason: format!("{}: {error}", path.display()),
            }),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use oxisort_core::{GameId, ModId};

    use super::*;

    fn installed(id: &str, source: &str) -> Mod {
        Mod {
            id: ModId::new(GameId::new("testgame"), id),
            name: id.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: PathBuf::from("mods").join(source).join(id),
            source: source.into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::Value::Null,
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn plans_the_folders_of_local_mods_once_each() {
        let mods = [installed("a", "local"), installed("b", "local")];
        let folders = plan(&mods, &ids(&["b", "a", "b"])).expect("local mods can be deleted");
        let planned: Vec<&str> = folders.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(planned, ["b", "a"]);
        assert_eq!(folders[0].1, PathBuf::from("mods").join("local").join("b"));
    }

    #[test]
    fn refuses_official_and_workshop_mods() {
        let mods = [
            installed("core", "official"),
            installed("shared", "workshop"),
            installed("mine", "local"),
        ];
        for protected in ["core", "shared"] {
            let refused = plan(&mods, &ids(&["mine", protected]));
            assert!(matches!(refused, Err(CommandError::Unavailable(_))));
        }
    }

    #[test]
    fn refuses_bannerlord_official_modules_but_not_local_ones() {
        let game = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../crates/games/bannerlord/tests/fixtures/steam-library/steamapps/common/Mount & Blade II Bannerlord",
        );
        let mods = oxisort_bannerlord::scan(&oxisort_bannerlord::paths_for_game(game, None)).mods;
        for official in ["Native", "SandBoxCore"] {
            let refused = plan(&mods, &ids(&[official]));
            assert!(matches!(refused, Err(CommandError::Unavailable(_))));
        }
        assert!(plan(&mods, &ids(&["test.mod.a"])).is_ok());
    }

    #[test]
    fn refuses_mods_that_were_not_scanned() {
        let mods = [installed("a", "local")];
        let refused = plan(&mods, &ids(&["a", "ghost"]));
        assert!(matches!(refused, Err(CommandError::UnknownMod(id)) if id == "ghost"));
    }

    #[test]
    fn deletes_the_first_copy_of_a_duplicated_id() {
        let mut second = installed("a", "local");
        second.path = PathBuf::from("elsewhere").join("a");
        let mods = [installed("a", "local"), second];
        let folders = plan(&mods, &ids(&["a"])).expect("local mods can be deleted");
        assert_eq!(folders[0].1, PathBuf::from("mods").join("local").join("a"));
    }

    #[test]
    fn a_protected_first_copy_blocks_the_id() {
        let mods = [installed("a", "workshop"), installed("a", "local")];
        assert!(plan(&mods, &ids(&["a"])).is_err());
    }
}
