//! The RimWorld config files a user can reset when troubleshooting.
//!
//! Adapted from RimSort app/views/troubleshooting_dialog.py (GPL-3.0)

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::ConfigReset;

pub const MOD_SETTINGS_ID: &str = "mod-settings";
pub const GAME_SETTINGS_ID: &str = "game-settings";

/// Files that hold the game's own settings; every other config file belongs to a mod.
const GAME_FILES: [&str; 3] = ["ModsConfig.xml", "Prefs.xml", "KeyPrefs.xml"];

/// The reset groups with at least one file in `config_dir`.
pub fn config_resets(config_dir: &Path) -> Vec<ConfigReset> {
    let (game, mods): (Vec<PathBuf>, Vec<PathBuf>) = files_in(config_dir)
        .into_iter()
        .partition(|path| is_game_file(path));
    [
        ConfigReset {
            id: MOD_SETTINGS_ID.into(),
            label: "Mod settings".into(),
            description: "Deletes the settings mods saved in the Config folder, so every mod \
                starts with its defaults. The game's own settings and your active mod list stay."
                .into(),
            files: mods,
        },
        ConfigReset {
            id: GAME_SETTINGS_ID.into(),
            label: "Game settings".into(),
            description: "Deletes ModsConfig.xml, Prefs.xml and KeyPrefs.xml, which resets the \
                game's options, key bindings and active mod list. Launch the game once through \
                Steam afterwards to regenerate ModsConfig.xml."
                .into(),
            files: game,
        },
    ]
    .into_iter()
    .filter(|reset| !reset.files.is_empty())
    .collect()
}

fn is_game_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| GAME_FILES.contains(&name))
}

/// The files directly inside `dir`, sorted by name. Empty if it can't be read.
fn files_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    fn names(reset: &ConfigReset) -> Vec<&str> {
        reset
            .files
            .iter()
            .filter_map(|path| path.file_name()?.to_str())
            .collect()
    }

    #[test]
    fn splits_game_files_from_mod_files() {
        let tmp = TempDir::new("resets-split");
        for name in [
            "ModsConfig.xml",
            "Prefs.xml",
            "KeyPrefs.xml",
            "Mod_Harmony_Settings.xml",
            "Mod_A_Settings.xml",
        ] {
            tmp.write(name, "<x/>");
        }
        let resets = config_resets(tmp.path());
        assert_eq!(resets.len(), 2);
        assert_eq!(resets[0].id, "mod-settings");
        assert_eq!(
            names(&resets[0]),
            ["Mod_A_Settings.xml", "Mod_Harmony_Settings.xml"]
        );
        assert_eq!(resets[1].id, "game-settings");
        assert_eq!(
            names(&resets[1]),
            ["KeyPrefs.xml", "ModsConfig.xml", "Prefs.xml"]
        );
    }

    #[test]
    fn omits_groups_without_files() {
        let tmp = TempDir::new("resets-omit");
        tmp.write("Prefs.xml", "<x/>");
        let resets = config_resets(tmp.path());
        assert_eq!(resets.len(), 1);
        assert_eq!(resets[0].id, "game-settings");
        assert_eq!(names(&resets[0]), ["Prefs.xml"]);
    }

    #[test]
    fn ignores_folders_and_a_missing_config_dir() {
        let tmp = TempDir::new("resets-folders");
        tmp.write("Backups/Mod_Old.xml", "<x/>");
        assert!(config_resets(tmp.path()).is_empty());
        assert!(config_resets(&tmp.path().join("missing")).is_empty());
    }
}
