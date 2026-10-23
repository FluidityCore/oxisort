//! RimWorld adapter for Oxisort.

mod about;
mod community;
mod modlist;
mod modsconfig;
mod paths;
mod rules;
mod scanner;
mod vdf;

use std::path::{Path, PathBuf};

use oxisort_core::{
    AdapterError, FileFilter, GameAdapter, GameId, GamePaths, RuleSet, ScanReport, SortRules,
};

pub use about::{About, AboutError, parse_about};
pub use community::{COMMUNITY_RULES_URL, parse_community_rules};
pub use paths::{STEAM_APP_ID, game_version, paths_for_game};

/// Stable id for RimWorld across caches, profiles and commands.
pub const GAME_ID: &str = "rimworld";

pub fn game_id() -> GameId {
    GameId::new(GAME_ID)
}

/// The RimWorld [`GameAdapter`].
#[derive(Debug, Default, Clone, Copy)]
pub struct RimWorld;

impl GameAdapter for RimWorld {
    fn id(&self) -> GameId {
        game_id()
    }

    fn detect_paths(&self) -> Result<GamePaths, AdapterError> {
        paths::detect()
    }

    fn paths_from_game_dir(&self, game_dir: &Path) -> Result<GamePaths, AdapterError> {
        paths::from_game_dir(game_dir)
    }

    fn scan_mods(&self, paths: &GamePaths) -> ScanReport {
        let version = self.game_version(paths);
        scanner::scan(paths, version.as_deref())
    }

    fn sort_rules(&self) -> SortRules {
        rules::sort_rules()
    }

    fn game_version(&self, paths: &GamePaths) -> Option<String> {
        game_version(&paths.game_dir)
    }

    fn read_active(&self, paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
        modsconfig::read(paths)
    }

    fn write_active(&self, paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
        modsconfig::write(paths, ids)
    }

    fn community_rules_url(&self) -> Option<&'static str> {
        Some(COMMUNITY_RULES_URL)
    }

    fn parse_community_rules(&self, text: &str) -> Result<RuleSet, AdapterError> {
        parse_community_rules(text).map_err(|message| AdapterError::Malformed {
            path: PathBuf::from("community rules"),
            message,
        })
    }

    fn executable(&self, paths: &GamePaths) -> Option<PathBuf> {
        paths::executable(&paths.game_dir)
    }

    fn mod_list_filter(&self) -> FileFilter {
        FileFilter {
            name: "RimWorld mod list",
            extensions: &["xml", "rml", "rws"],
        }
    }

    fn parse_mod_list(&self, text: &str) -> Result<Vec<String>, AdapterError> {
        modlist::parse(text).map_err(|message| AdapterError::Malformed {
            path: PathBuf::from("mod list"),
            message,
        })
    }

    fn export_mod_list(&self, ids: &[String], game_version: Option<&str>) -> String {
        modsconfig::export(ids, game_version)
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::fs;
    use std::path::{Path, PathBuf};

    /// A temporary folder removed on drop, unique per test name and process.
    pub struct TempDir(PathBuf);

    impl TempDir {
        pub fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("oxisort-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temp dir");
            Self(path)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }

        /// Writes `content` at `relative`, creating parent folders.
        pub fn write(&self, relative: &str, content: &str) {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().expect("file has a parent")).expect("create parents");
            fs::write(path, content).expect("write file");
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_id_is_rimworld() {
        assert_eq!(RimWorld.id().as_str(), "rimworld");
    }
}
