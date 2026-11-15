//! [`GameAdapter`] for Project Zomboid.

use std::path::{Path, PathBuf};

use oxisort_core::{
    AdapterError, FileFilter, GameAdapter, GameId, GamePaths, Pull, RemoteVersion, RuleSet,
    ScanReport, SortRules, Tier,
};

use crate::{STEAM_APP_ID, default_txt, game_id, paths, scanner, workshop};

/// Launchers in the game folder.
// ponytail: Windows only (verified on 42.21); add the Linux and macOS launchers once checked on an install.
const EXECUTABLES: [&str; 1] = ["ProjectZomboid64.exe"];

pub struct Zomboid;

impl GameAdapter for Zomboid {
    fn id(&self) -> GameId {
        game_id()
    }

    fn display_name(&self) -> &'static str {
        "Project Zomboid"
    }

    fn steam_app_id(&self) -> Option<u32> {
        Some(STEAM_APP_ID)
    }

    fn detect_paths(&self) -> Result<GamePaths, AdapterError> {
        paths::detect()
    }

    fn saves_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths.config_dir.as_deref()?.join("Saves"))
    }

    fn install_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths.config_dir.as_deref()?.join("mods"))
    }

    fn paths_from_game_dir(&self, game_dir: &Path) -> Result<GamePaths, AdapterError> {
        paths::from_game_dir(game_dir)
    }

    fn scan_mods(&self, paths: &GamePaths) -> ScanReport {
        scanner::scan(paths)
    }

    fn workshop_item_links(&self, item_dir: &Path, _item_id: &str) -> Vec<(PathBuf, String)> {
        workshop::item_links(item_dir)
    }

    fn installed_remote_versions(
        &self,
        paths: &GamePaths,
    ) -> Result<Vec<RemoteVersion>, AdapterError> {
        workshop::remote_versions(paths, &self.scan_mods(paths).mods)
    }

    /// No official mods or frameworks to place first: `require`,
    /// `loadModAfter` and `loadModBefore` decide the order.
    fn sort_rules(&self) -> SortRules {
        SortRules {
            tiers: vec![Tier {
                name: "default".into(),
                members: Vec::new(),
                pull: Pull::None,
            }],
            default_tier: 0,
        }
    }

    fn game_version(&self, paths: &GamePaths) -> Option<String> {
        paths::game_version(paths.config_dir.as_deref()?)
    }

    fn read_active(&self, paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
        default_txt::read(paths)
    }

    fn write_active(&self, paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
        default_txt::write(paths, ids)
    }

    fn community_rules_url(&self) -> Option<&'static str> {
        None
    }

    fn parse_community_rules(&self, _text: &str) -> Result<RuleSet, AdapterError> {
        Ok(RuleSet::default())
    }

    fn executable(&self, paths: &GamePaths) -> Option<PathBuf> {
        EXECUTABLES
            .iter()
            .map(|name| paths.game_dir.join(name))
            .find(|path| path.is_file())
    }

    fn mod_list_filter(&self) -> FileFilter {
        FileFilter {
            name: "Project Zomboid mod list",
            extensions: &["txt"],
            default_file_name: "default.txt",
        }
    }

    fn parse_mod_list(&self, text: &str) -> Result<Vec<String>, AdapterError> {
        default_txt::parse(text).map_err(|message| AdapterError::Malformed {
            path: PathBuf::from("mod list"),
            message,
        })
    }

    fn export_mod_list(&self, ids: &[String], _game_version: Option<&str>) -> String {
        default_txt::render(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn finds_the_windows_launcher() {
        let tmp = TempDir::new("executable");
        let paths = crate::paths_for_game(tmp.path().into(), None);
        assert_eq!(Zomboid.executable(&paths), None);
        tmp.write("ProjectZomboid64.exe", "");
        assert_eq!(
            Zomboid.executable(&paths),
            Some(tmp.path().join("ProjectZomboid64.exe"))
        );
    }

    #[test]
    fn exported_lists_import_back() {
        let ids = vec!["TestA".to_string(), "Test B".to_string()];
        let text = Zomboid.export_mod_list(&ids, Some("42.21.0"));
        assert_eq!(Zomboid.parse_mod_list(&text).expect("valid list"), ids);
        assert!(Zomboid.parse_mod_list("not a list").is_err());
    }
}
