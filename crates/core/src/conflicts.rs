//! Files that more than one active mod provides at the same path, where the
//! mod loaded last wins. Pure: callers list each mod's files.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// One path several active mods provide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct FileConflict {
    /// Path relative to the game's content root, with `/` separators.
    pub path: String,
    /// Ids of the mods that provide it, in load order: the last one wins.
    pub mods: Vec<String>,
}

/// The paths more than one mod in `active` provides, sorted by path.
/// `active` is in load order, each mod with its relative file paths. Paths
/// are compared ignoring case, as the games run on Windows.
pub fn file_conflicts(active: &[(String, Vec<String>)]) -> Vec<FileConflict> {
    let mut providers: HashMap<String, (String, Vec<String>)> = HashMap::new();
    for (mod_id, files) in active {
        for file in files {
            let path = file.replace('\\', "/");
            let entry = providers
                .entry(path.to_lowercase())
                .or_insert_with(|| (path, Vec::new()));
            if !entry.1.contains(mod_id) {
                entry.1.push(mod_id.clone());
            }
        }
    }
    let mut conflicts: Vec<FileConflict> = providers
        .into_values()
        .filter(|(_, mods)| mods.len() > 1)
        .map(|(path, mods)| FileConflict { path, mods })
        .collect();
    conflicts.sort_by_key(|conflict| conflict.path.to_lowercase());
    conflicts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mod_files(id: &str, files: &[&str]) -> (String, Vec<String>) {
        (id.into(), files.iter().map(|f| f.to_string()).collect())
    }

    #[test]
    fn lists_shared_paths_in_load_order() {
        let active = [
            mod_files("test.a", &["media/lua/a.lua", "media/ui/Logo.png"]),
            mod_files("test.b", &["media/lua/b.lua"]),
            mod_files("test.c", &["media\\UI\\logo.png", "media/lua/a.lua"]),
        ];
        assert_eq!(
            file_conflicts(&active),
            [
                FileConflict {
                    path: "media/lua/a.lua".into(),
                    mods: vec!["test.a".into(), "test.c".into()],
                },
                FileConflict {
                    path: "media/ui/Logo.png".into(),
                    mods: vec!["test.a".into(), "test.c".into()],
                },
            ]
        );
    }

    #[test]
    fn a_mod_listing_a_file_twice_is_no_conflict() {
        let active = [mod_files("test.a", &["media/a.txt", "media/A.txt"])];
        assert!(file_conflicts(&active).is_empty());
    }
}
