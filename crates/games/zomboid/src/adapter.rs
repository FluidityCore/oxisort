//! [`GameAdapter`] for Project Zomboid.

use std::path::{Path, PathBuf};

use oxisort_core::{
    AdapterError, CrashFiles, FileFilter, GameAdapter, GameId, GamePaths, InstanceData, Issue,
    ListProbe, LogRules, Mod, Pull, RemoteVersion, RuleSet, SaveFolders, ScanReport, SortRules,
    Tier,
};

use crate::{
    STEAM_APP_ID, default_txt, game_id, game_mod_lists, logs, other_lists, paths, probe, scanner,
    versions, workshop, zombie_buddy,
};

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

    fn instance_data(&self, data_dir: &Path) -> Option<InstanceData> {
        Some(paths::instance_data(data_dir))
    }

    fn list_probe(&self) -> Option<ListProbe> {
        Some(probe::list_probe())
    }

    /// `~/Zomboid` holds `console.txt`, the log of the last session; older
    /// sessions sit in `~/Zomboid/Logs`.
    fn log_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        paths.config_dir.clone()
    }

    fn log_extensions(&self) -> &'static [&'static str] {
        &["txt", "log"]
    }

    /// The JVM's `hs_err_pid<n>.log`, written to the game folder when it crashes.
    fn crash_files(&self, paths: &GamePaths) -> Option<CrashFiles> {
        Some(CrashFiles {
            dir: paths.game_dir.clone(),
            prefix: "hs_err_pid",
        })
    }

    fn log_rules(&self) -> LogRules {
        logs::log_rules()
    }

    /// `versionMin` / `versionMax` of each active mod; the builds it ships
    /// for are checked by core through `supported_versions`.
    fn additional_version_issues(&self, active: &[Mod], version: &str) -> Vec<Issue> {
        versions::out_of_range(active, version)
    }

    /// ZombieBuddy, which loads Java mods: whether it is set up in the game,
    /// and whether the user approved each active Java mod's JAR. Also the
    /// version checks an update the game hasn't run since may change.
    fn install_issues(&self, paths: &GamePaths, active: &[Mod]) -> Vec<Issue> {
        let approvals = zombie_buddy::approvals_file();
        let mut issues =
            zombie_buddy::issues(paths, active, zombie_buddy::this_os(), approvals.as_deref());
        issues.extend(versions::after_update(paths, active));
        issues
    }

    fn saves_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths.config_dir.as_deref()?.join("Saves"))
    }

    /// `Saves/<mode>/<save>/`, each with its `mods.txt`.
    fn save_folders(&self) -> Option<SaveFolders> {
        Some(SaveFolders {
            depth: 2,
            mod_list: "mods.txt",
        })
    }

    fn install_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths.config_dir.as_deref()?.join("mods"))
    }

    /// `media/` of the folder the game reads (the version folder, or the mod
    /// itself on Build 41) and of `common/`.
    fn content_dirs(&self, found: &Mod) -> Vec<PathBuf> {
        let main = match found.extra["version_dir"].as_str() {
            Some(version) => found.path.join(version),
            None => found.path.clone(),
        };
        vec![main.join("media"), found.path.join("common").join("media")]
    }

    fn has_file_conflicts(&self) -> bool {
        true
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

    /// `default.txt` (the main menu's list) and the "Oxisort" list a new game can start with.
    fn write_active(&self, paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
        default_txt::write(paths, ids)?;
        game_mod_lists::write(paths, ids)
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

    /// The Workshop search for a missing mod's id; ids rarely match item titles,
    /// but they usually appear in the item's description.
    fn mod_search_url(&self, mod_id: &str) -> Option<String> {
        Some(oxisort_steam::workshop_search_url(STEAM_APP_ID, mod_id))
    }

    fn mod_list_filter(&self) -> FileFilter {
        FileFilter {
            name: "Project Zomboid mod list",
            extensions: &["txt"],
            default_file_name: "default.txt",
        }
    }

    /// Saved games' `mods.txt` and servers' `.ini`.
    fn other_list_filter(&self) -> Option<FileFilter> {
        Some(FileFilter {
            name: "Project Zomboid save or server mod list",
            extensions: &["txt", "ini"],
            default_file_name: "mods.txt",
        })
    }

    fn write_other_list(
        &self,
        path: &Path,
        ids: &[String],
        mods: &[Mod],
    ) -> Result<(), AdapterError> {
        other_lists::write_into(path, ids, mods)
    }

    /// Reads `default.txt` and saves' `mods.txt`, and also servers' `.ini`,
    /// so importing from a save works for both.
    fn parse_mod_list(&self, text: &str) -> Result<Vec<String>, AdapterError> {
        other_lists::parse(text).map_err(|message| AdapterError::Malformed {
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
    fn missing_mods_are_searched_on_the_zomboid_workshop() {
        assert_eq!(
            Zomboid.mod_search_url("Authentic Z - Current"),
            Some(
                "https://steamcommunity.com/workshop/browse/?appid=108600&searchtext=Authentic%20Z%20-%20Current&browsesort=textsearch"
                    .to_string()
            )
        );
    }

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

    #[test]
    fn version_problems_reach_the_validator() {
        let tmp = TempDir::new("version-checks");
        tmp.write("Zomboid/version.txt", "42.21.0 test");
        tmp.write("Zomboid/mods/TestB41/mod.info", "id=TestB41");
        tmp.write(
            "Zomboid/mods/TestNew/42/mod.info",
            "id=TestNew\nversionMin=42.30.0",
        );
        tmp.write(
            "Zomboid/mods/TestOk/42/mod.info",
            "id=TestOk\nversionMin=42.0.0",
        );
        let paths =
            crate::paths_for_game(tmp.path().join("game"), Some(tmp.path().join("Zomboid")));
        let mods = Zomboid.scan_mods(&paths).mods;
        let version = Zomboid.game_version(&paths).expect("fixture version");

        let mut flagged: Vec<String> = oxisort_core::validate(&mods, &mods, Some(&version), false)
            .into_iter()
            .chain(Zomboid.additional_version_issues(&mods, &version))
            .filter(|issue| issue.kind == oxisort_core::IssueKind::UnsupportedVersion)
            .map(|issue| issue.mod_id.id)
            .collect();
        flagged.sort();
        assert_eq!(flagged, ["TestB41", "TestNew"]);
    }

    #[test]
    fn an_update_the_game_hasnt_run_since_reaches_the_validator() {
        let tmp = TempDir::new("updated-game");
        tmp.write("Zomboid/version.txt", "42.22.2 test");
        tmp.write(
            "Zomboid/mods/TestEdge/42/mod.info",
            "id=TestEdge\nversionMax=42.22",
        );
        let paths =
            crate::paths_for_game(tmp.path().join("game"), Some(tmp.path().join("Zomboid")));
        let mods = Zomboid.scan_mods(&paths).mods;
        let updated = |issues: Vec<Issue>| {
            let code = oxisort_core::IssueKind::GameSpecific {
                code: "game_updated".into(),
            };
            issues.iter().filter(|issue| issue.kind == code).count()
        };
        assert_eq!(updated(Zomboid.install_issues(&paths, &mods)), 0);
        let day_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(86_400);
        let version = std::fs::File::options()
            .write(true)
            .open(tmp.path().join("Zomboid/version.txt"));
        version
            .expect("fixture file")
            .set_modified(day_ago)
            .expect("settable time");
        tmp.write("game/projectzomboid.jar", "test");
        assert_eq!(updated(Zomboid.install_issues(&paths, &mods)), 1);
    }
}
