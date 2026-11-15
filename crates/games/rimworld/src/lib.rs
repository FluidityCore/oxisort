//! RimWorld adapter for Oxisort.

mod about;
mod assemblies;
mod catalog;
mod community;
mod config_resets;
mod instance_data;
mod mod_ids;
mod modlist;
mod modsconfig;
mod no_version_warning;
mod official;
mod patches;
mod paths;
mod replacements;
mod rules;
mod scanner;
mod startup_impact;
mod workshop;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use oxisort_core::{
    AdapterError, CatalogMod, ConfigReset, FileFilter, GameAdapter, GameId, GamePaths,
    InstanceData, Issue, KnownIssue, LogRules, Mod, RemoteVersion, Replacement, RuleSet,
    ScanReport, SearchLayout, SortRules,
};

pub use about::{About, AboutError, parse_about};
pub use catalog::{STEAM_DB_URL, parse_catalog};
pub use community::{COMMUNITY_RULES_URL, parse_community_rules};
pub use no_version_warning::{NO_VERSION_WARNING_URL, parse_no_version_warning};
pub use paths::{STEAM_APP_ID, game_version, paths_for_game};
pub use replacements::{REPLACEMENTS_URL, parse_replacements};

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

    fn display_name(&self) -> &'static str {
        "RimWorld"
    }

    fn steam_app_id(&self) -> Option<u32> {
        Some(STEAM_APP_ID)
    }

    fn detect_paths(&self) -> Result<GamePaths, AdapterError> {
        paths::detect()
    }

    fn instance_data(&self, data_dir: &Path) -> Option<InstanceData> {
        Some(instance_data::layout(data_dir))
    }

    fn additional_version_issues(&self, active: &[Mod], version: &str) -> Vec<Issue> {
        instance_data::undeclared_versions(active, version)
    }

    // Adapted from RimSort app/views/main_content_panel.py (GPL-3.0).
    /// RimWorld 1.6 writes `Player.log` to a `Logs` folder next to `Config`; older versions,
    /// next to `Config` itself.
    fn log_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        let data = paths.config_dir.as_deref()?.parent()?;
        let logs = data.join("Logs");
        Some(if logs.is_dir() {
            logs
        } else {
            data.to_path_buf()
        })
    }

    // Adapted from RimSort app/views/player_log_tab.py (GPL-3.0).
    fn log_rules(&self) -> LogRules {
        LogRules {
            known_issues: &[
                KnownIssue {
                    id: "cross_reference",
                    pattern: r"could not resolve cross-reference",
                },
                KnownIssue {
                    id: "config_error",
                    pattern: r"config error in",
                },
                KnownIssue {
                    id: "wrong_folder",
                    pattern: r"is in the wrong folder",
                },
                KnownIssue {
                    id: "harmony_patch",
                    pattern: r"(harmony.*patch.*(error|exception)|(error|exception).*harmony.*patch)",
                },
                KnownIssue {
                    id: "missing_texture",
                    pattern: r"(has no texture|could not load UnityEngine\.Texture2D)",
                },
                KnownIssue {
                    id: "null_reference_tick",
                    pattern: r"(Exception ticking.*NullReferenceException|NullReferenceException.*Exception ticking)",
                },
                KnownIssue {
                    id: "duplicate_def",
                    pattern: r"duplicate def",
                },
                KnownIssue {
                    id: "patch_failed",
                    pattern: r"patch operation .* failed",
                },
            ],
            key_conflicts: &["key binding conflict"],
            mod_problems: &[
                r"\[[^\]]+\].*(error|warning|exception)",
                r"mod.*(conflict|issue)",
                r"could not resolve cross-reference",
                r"config error in",
            ],
            ..LogRules::default()
        }
    }

    fn saves_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths.config_dir.as_deref()?.parent()?.join("Saves"))
    }

    fn install_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths::local_mods_dir(&paths.game_dir))
    }

    fn texture_folder(&self) -> Option<&'static str> {
        Some("Textures")
    }

    // Adapted from RimSort app/views/file_search_dialog.py (GPL-3.0).
    fn search_layout(&self) -> SearchLayout {
        SearchLayout {
            data_extension: Some("xml"),
            translations_folder: Some("Languages"),
            source_folder: Some("Source"),
            textures_folder: self.texture_folder(),
        }
    }

    // Adapted from RimSort app/views/troubleshooting_dialog.py (GPL-3.0).
    fn config_resets(&self, paths: &GamePaths) -> Vec<ConfigReset> {
        paths
            .config_dir
            .as_deref()
            .map(config_resets::config_resets)
            .unwrap_or_default()
    }

    fn paths_from_game_dir(&self, game_dir: &Path) -> Result<GamePaths, AdapterError> {
        paths::from_game_dir(game_dir)
    }

    fn scan_mods(&self, paths: &GamePaths) -> ScanReport {
        let version = self.game_version(paths);
        scanner::scan(paths, version.as_deref())
    }

    // Adapted from RimSort app/utils/acf_utils.py (GPL-3.0).
    fn installed_remote_versions(
        &self,
        paths: &GamePaths,
    ) -> Result<Vec<RemoteVersion>, AdapterError> {
        workshop::remote_versions(paths, &self.scan_mods(paths).mods)
    }

    // Adapted from RimSort app/utils/startup_impact.py (GPL-3.0).
    fn mod_load_times(&self, paths: &GamePaths) -> HashMap<String, u64> {
        startup_impact::load_times(paths.config_dir.as_deref())
    }

    fn sort_rules(&self) -> SortRules {
        rules::sort_rules()
    }

    fn game_version(&self, paths: &GamePaths) -> Option<String> {
        game_version(&paths.game_dir)
    }

    fn canonical_mod_id(&self, id: &str) -> String {
        mod_ids::canonical(id)
    }

    fn preferred_mod_copy(&self, id: &str, mods: &[Mod]) -> Option<PathBuf> {
        mod_ids::preferred(id, mods)
    }

    fn mod_list_ids(&self, ids: &[String], mods: &[Mod]) -> Vec<String> {
        mod_ids::encode(ids, mods)
    }
    fn patches(&self) -> Option<&dyn oxisort_core::PatchFormat> {
        Some(&patches::RimWorldPatches)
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

    fn catalog_url(&self) -> Option<&'static str> {
        Some(STEAM_DB_URL)
    }

    fn parse_catalog(&self, bytes: &[u8]) -> Result<Vec<CatalogMod>, AdapterError> {
        parse_catalog(bytes).map_err(|message| AdapterError::Malformed {
            path: PathBuf::from("Steam Workshop Database"),
            message,
        })
    }

    fn replacements_url(&self) -> Option<&'static str> {
        Some(REPLACEMENTS_URL)
    }

    fn parse_replacements(&self, bytes: &[u8]) -> Result<Vec<Replacement>, AdapterError> {
        parse_replacements(bytes).map_err(|message| AdapterError::Malformed {
            path: PathBuf::from("replacements"),
            message,
        })
    }

    fn no_version_warning_url(&self) -> Option<&'static str> {
        Some(NO_VERSION_WARNING_URL)
    }

    fn parse_no_version_warning(&self, bytes: &[u8]) -> Result<Vec<String>, AdapterError> {
        parse_no_version_warning(bytes).map_err(|message| AdapterError::Malformed {
            path: PathBuf::from("no version warning"),
            message,
        })
    }

    fn executable(&self, paths: &GamePaths) -> Option<PathBuf> {
        paths::executable(&paths.game_dir)
    }

    // Adapted from RimSort app/windows/missing_mods_panel.py (GPL-3.0).
    fn mod_search_url(&self, mod_id: &str) -> Option<String> {
        let search = encode_search_text(mod_id);
        Some(format!(
            "https://steamcommunity.com/workshop/browse/?appid={STEAM_APP_ID}&searchtext={search}&browsesort=textsearch"
        ))
    }

    fn mod_list_filter(&self) -> FileFilter {
        FileFilter {
            name: "RimWorld mod list",
            extensions: &["xml", "rml", "rws"],
            default_file_name: "modlist.xml",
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

fn encode_search_text(text: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
    encoded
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

    #[test]
    fn names_the_game_and_its_list_file() {
        assert_eq!(RimWorld.display_name(), "RimWorld");
        assert_eq!(RimWorld.mod_list_filter().default_file_name, "modlist.xml");
    }

    #[test]
    fn rimworld_is_sold_on_steam() {
        assert_eq!(RimWorld.steam_app_id(), Some(294100));
    }

    #[test]
    fn textures_live_in_the_textures_folder() {
        assert_eq!(RimWorld.texture_folder(), Some("Textures"));
    }

    #[test]
    fn searches_skip_translations_source_and_textures() {
        let layout = RimWorld.search_layout();
        assert_eq!(layout.data_extension, Some("xml"));
        assert_eq!(layout.translations_folder, Some("Languages"));
        assert_eq!(layout.source_folder, Some("Source"));
        assert_eq!(layout.textures_folder, Some("Textures"));
    }

    #[test]
    fn logs_are_in_the_logs_folder_when_the_game_has_one() {
        let dir = test_support::TempDir::new("log-dir");
        dir.write("Logs/Player.log", "log");
        let paths = paths_for_game("game".into(), Some(dir.path().join("Config")));
        assert_eq!(RimWorld.log_dir(&paths), Some(dir.path().join("Logs")));
    }

    #[test]
    fn logs_are_next_to_the_config_folder_when_known() {
        let mut paths = paths_for_game("game".into(), Some("user/Config".into()));
        assert_eq!(RimWorld.log_dir(&paths), Some("user".into()));
        paths.config_dir = None;
        assert_eq!(RimWorld.log_dir(&paths), None);
    }

    #[test]
    fn the_game_has_its_own_log_rules() {
        let rules = RimWorld.log_rules();
        assert!(!rules.key_conflicts.is_empty());
        assert!(!rules.mod_problems.is_empty());
        assert_eq!(rules.known_issues.len(), 8);
    }

    #[test]
    fn known_issue_ids_and_patterns_are_complete() {
        let expected_ids = [
            "cross_reference",
            "config_error",
            "wrong_folder",
            "harmony_patch",
            "missing_texture",
            "null_reference_tick",
            "duplicate_def",
            "patch_failed",
        ];
        let rules = RimWorld.log_rules();

        assert_eq!(rules.known_issues.len(), expected_ids.len());
        for (known_issue, expected_id) in rules.known_issues.iter().zip(expected_ids) {
            assert_eq!(known_issue.id, expected_id);
            assert!(!known_issue.pattern.is_empty());
        }
    }

    #[test]
    fn saves_are_next_to_the_config_folder_when_known() {
        let mut paths = paths_for_game("game".into(), Some("user/Config".into()));
        assert_eq!(RimWorld.saves_dir(&paths), Some("user/Saves".into()));
        paths.config_dir = None;
        assert_eq!(RimWorld.saves_dir(&paths), None);
    }

    #[test]
    fn installs_mods_in_the_local_mod_root() {
        let paths = paths_for_game("game".into(), None);
        assert_eq!(
            RimWorld.install_dir(&paths),
            Some(paths.mod_roots[1].path.clone())
        );
    }

    #[test]
    fn mod_search_url_encodes_package_id() {
        for (id, encoded) in [
            ("a b&c", "a%20b%26c"),
            ("author.mod-id_1~", "author.mod-id_1~"),
            ("é+#%", "%C3%A9%2B%23%25"),
        ] {
            assert_eq!(
                RimWorld.mod_search_url(id),
                Some(format!(
                    "https://steamcommunity.com/workshop/browse/?appid=294100&searchtext={encoded}&browsesort=textsearch"
                ))
            );
        }
    }
}
