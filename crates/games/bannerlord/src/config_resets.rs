//! The Bannerlord config files a user can reset when troubleshooting, all in
//! `<Documents>/Mount and Blade II Bannerlord/Configs` (checked on v1.4.8).

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::ConfigReset;

pub const GAME_OPTIONS_ID: &str = "bannerlord-game-options";
pub const MODULE_SETTINGS_ID: &str = "bannerlord-module-settings";

/// The game's options, graphics and key bindings.
const GAME_FILES: [&str; 3] = [
    "BannerlordConfig.txt",
    "engine_config.txt",
    "BannerlordGameKeys.xml",
];

/// Never reset: the active mod list, Oxisort's own files, logs and the news feed.
const KEPT: [&str; 3] = ["LauncherData.xml", "ModLogs", "NewsFeedConfig.xml"];

/// The reset groups with at least one entry in `config_dir`. Module settings
/// are MCM's `ModSettings` folder and every other folder or file a module saved.
pub fn config_resets(config_dir: &Path) -> Vec<ConfigReset> {
    let (game, modules): (Vec<PathBuf>, Vec<PathBuf>) = entries(config_dir)
        .into_iter()
        .filter(|path| !name_in(path, &KEPT) && !name_of(path).starts_with(".oxisort"))
        .partition(|path| name_in(path, &GAME_FILES));
    [(GAME_OPTIONS_ID, game), (MODULE_SETTINGS_ID, modules)]
        .into_iter()
        .filter(|(_, files)| !files.is_empty())
        .map(|(id, files)| ConfigReset {
            id: id.into(),
            files,
        })
        .collect()
}

fn name_of(path: &Path) -> &str {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
}

fn name_in(path: &Path, names: &[&str]) -> bool {
    names.contains(&name_of(path))
}

/// Files and folders directly inside `dir`, sorted by name. Empty if it can't be read.
fn entries(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    fn names(reset: &ConfigReset) -> Vec<&str> {
        reset.files.iter().map(|path| name_of(path)).collect()
    }

    #[test]
    fn splits_game_options_from_module_settings_and_keeps_the_mod_list() {
        let tmp = TempDir::new("bannerlord-resets");
        for file in [
            "BannerlordConfig.txt",
            "BannerlordGameKeys.xml",
            "engine_config.txt",
            "LauncherData.xml",
            "NewsFeedConfig.xml",
            ".oxisort-active.lock",
            "ModLogs/TestMod.log",
            "ModSettings/Global/TestMod/settings.json",
            "TestModule/config.xml",
        ] {
            tmp.write(file, "test");
        }
        let resets = config_resets(tmp.path());
        let ids: Vec<&str> = resets.iter().map(|reset| reset.id.as_str()).collect();
        assert_eq!(ids, [GAME_OPTIONS_ID, MODULE_SETTINGS_ID]);
        assert_eq!(
            names(&resets[0]),
            [
                "BannerlordConfig.txt",
                "BannerlordGameKeys.xml",
                "engine_config.txt"
            ]
        );
        assert_eq!(names(&resets[1]), ["ModSettings", "TestModule"]);
    }

    #[test]
    fn a_missing_or_empty_folder_has_nothing_to_reset() {
        let tmp = TempDir::new("bannerlord-resets-empty");
        tmp.write("LauncherData.xml", "test");
        assert!(config_resets(tmp.path()).is_empty());
        assert!(config_resets(&tmp.path().join("missing")).is_empty());
    }
}
