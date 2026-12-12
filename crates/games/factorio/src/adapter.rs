//! [`GameAdapter`] for Factorio.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use oxisort_core::{
    AdapterError, FileFilter, GameAdapter, GameId, GamePaths, GameTerms, Issue, Mod, Pull, RuleSet,
    ScanReport, SortRules, Tier,
};

use crate::{
    STEAM_APP_ID, checks, game_id, load_order, mod_list, paths, scanner, thumbnails, version,
};

pub struct Factorio;

impl GameAdapter for Factorio {
    fn id(&self) -> GameId {
        game_id()
    }

    fn display_name(&self) -> &'static str {
        "Factorio"
    }

    fn terms(&self) -> GameTerms {
        GameTerms {
            manifest: "info.json",
            id_field: "name",
            launch_example: None,
        }
    }

    fn steam_app_id(&self) -> Option<u32> {
        Some(STEAM_APP_ID)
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

    fn cache_previews(&self, mods: &mut [Mod], cache_dir: &Path) {
        thumbnails::cache(mods, cache_dir);
    }

    /// `~` dependencies and version constraints other than `>=`, which core
    /// doesn't check for Factorio.
    fn install_issues(&self, paths: &GamePaths, active: &[Mod]) -> Vec<Issue> {
        let installed: HashSet<String> = self
            .scan_mods(paths)
            .mods
            .into_iter()
            .map(|found| found.id.id)
            .collect();
        let mut issues = checks::missing_unordered(active, &installed);
        issues.extend(checks::broken_constraints(active));
        issues
    }

    /// mods.factorio.com, see [`crate::portal`].
    fn has_mod_portal(&self) -> bool {
        true
    }

    fn install_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths.config_dir.as_deref()?.join("mods"))
    }

    /// The game orders mods itself (see `game_decides_order`), so no tier
    /// is needed.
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

    /// Dependencies first, then mods with no relation by name.
    fn game_decides_order(&self, ids: &[String]) -> Option<Vec<String>> {
        Some(load_order::by_name(ids.to_vec()))
    }

    fn compare_versions(&self, installed: &str, required: &str) -> Option<Ordering> {
        version::compare(installed, required)
    }

    fn game_version(&self, paths: &GamePaths) -> Option<String> {
        paths::game_version(&paths.game_dir)
    }

    fn read_active(&self, paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
        mod_list::read(paths)
    }

    fn write_active(&self, paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
        mod_list::write(paths, ids)
    }

    fn community_rules_url(&self) -> Option<&'static str> {
        None
    }

    fn parse_community_rules(&self, _text: &str) -> Result<RuleSet, AdapterError> {
        Ok(RuleSet::default())
    }

    // ponytail: Windows only (verified on 2.1.25); add the Linux and macOS executables once checked.
    fn executable(&self, paths: &GamePaths) -> Option<PathBuf> {
        let path = paths.game_dir.join("bin").join("x64").join("factorio.exe");
        path.is_file().then_some(path)
    }

    fn mod_list_filter(&self) -> FileFilter {
        FileFilter {
            name: "Factorio mod list",
            extensions: &["json"],
            default_file_name: "mod-list.json",
        }
    }

    fn parse_mod_list(&self, text: &str) -> Result<Vec<String>, AdapterError> {
        mod_list::parse(text).map_err(|message| AdapterError::Malformed {
            path: PathBuf::from("mod list"),
            message,
        })
    }

    fn export_mod_list(&self, ids: &[String], _game_version: Option<&str>) -> String {
        mod_list::render(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn names_its_manifest_and_its_id_without_a_launch_example() {
        let terms = Factorio.terms();
        assert_eq!(terms.manifest, "info.json");
        assert_eq!(terms.id_field, "name");
        assert_eq!(terms.launch_example, None);
    }

    #[test]
    fn finds_the_windows_executable() {
        let tmp = TempDir::new("factorio-executable");
        let paths = crate::paths_for_game(tmp.path().into(), None);
        assert_eq!(Factorio.executable(&paths), None);
        tmp.write("bin/x64/factorio.exe", "");
        assert_eq!(
            Factorio.executable(&paths),
            Some(tmp.path().join("bin").join("x64").join("factorio.exe"))
        );
    }

    #[test]
    fn exported_lists_import_back() {
        let ids = vec!["base".to_string(), "test-mod-a".to_string()];
        let text = Factorio.export_mod_list(&ids, Some("2.1.25"));
        assert_eq!(Factorio.parse_mod_list(&text).expect("valid list"), ids);
        assert!(Factorio.parse_mod_list("not a list").is_err());
    }
}
