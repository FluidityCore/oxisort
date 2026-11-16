//! [`GameAdapter`] for Mount & Blade II: Bannerlord.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use oxisort_core::{
    AdapterError, FileFilter, GameAdapter, GameId, GamePaths, RuleSet, ScanReport, SortRules,
};

use crate::{game_id, launcher_data, paths, rules, scanner, version};

pub struct Bannerlord;

impl GameAdapter for Bannerlord {
    fn id(&self) -> GameId {
        game_id()
    }

    fn display_name(&self) -> &'static str {
        "Mount & Blade II: Bannerlord"
    }

    fn detect_paths(&self) -> Result<GamePaths, AdapterError> {
        paths::detect()
    }

    fn paths_from_game_dir(&self, game_dir: &Path) -> Result<GamePaths, AdapterError> {
        paths::from_game_dir(game_dir)
    }

    fn scan_mods(&self, paths: &GamePaths) -> ScanReport {
        scanner::scan(paths)
    }

    fn sort_rules(&self) -> SortRules {
        rules::sort_rules()
    }

    fn compare_versions(&self, installed: &str, required: &str) -> Option<Ordering> {
        version::compare_versions(installed, required)
    }

    fn game_version(&self, paths: &GamePaths) -> Option<String> {
        paths::game_version(&paths.game_dir)
    }

    fn read_active(&self, paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
        launcher_data::read(paths)
    }

    /// Versions for new entries come from the installed modules.
    fn write_active(&self, paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
        launcher_data::write(paths, ids, &scanner::scan(paths).mods)
    }

    fn community_rules_url(&self) -> Option<&'static str> {
        None
    }

    fn parse_community_rules(&self, _text: &str) -> Result<RuleSet, AdapterError> {
        Ok(RuleSet::default())
    }

    /// The game's own executable; BLSE and the launch arguments are #56.
    fn executable(&self, paths: &GamePaths) -> Option<PathBuf> {
        let exe = paths::client_bin(&paths.game_dir).join("Bannerlord.exe");
        exe.is_file().then_some(exe)
    }

    fn mod_list_filter(&self) -> FileFilter {
        FileFilter {
            name: "Bannerlord mod list",
            extensions: &["xml"],
            default_file_name: "LauncherData.xml",
        }
    }

    /// Reads a `LauncherData.xml` (or a list exported in its format).
    fn parse_mod_list(&self, text: &str) -> Result<Vec<String>, AdapterError> {
        launcher_data::parse_active(text).map_err(|message| AdapterError::Malformed {
            path: PathBuf::from("mod list"),
            message,
        })
    }

    fn export_mod_list(&self, ids: &[String], _game_version: Option<&str>) -> String {
        launcher_data::render(&launcher_data::merged_entries(ids, &[], &[]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_lists_import_back() {
        let ids = vec!["Bannerlord.Harmony".to_string(), "Native".to_string()];
        let text = Bannerlord.export_mod_list(&ids, None);
        assert_eq!(Bannerlord.parse_mod_list(&text).expect("valid list"), ids);
    }

    #[test]
    fn libraries_sort_before_official_modules() {
        let rules = Bannerlord.sort_rules();
        let names: Vec<&str> = rules.tiers.iter().map(|tier| tier.name.as_str()).collect();
        assert_eq!(names, ["libraries", "official", "default"]);
        assert_eq!(rules.default_tier, 2);
    }
}
