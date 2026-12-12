//! [`GameAdapter`] for Mount & Blade II: Bannerlord.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use oxisort_core::ArchivedLogs;
use oxisort_core::{
    AdapterError, ConfigReset, FileFilter, GameAdapter, GameId, GamePaths, KnownIssue, ListProbe,
    LogRules, ProbeLog, ProbeReady, ProbeWindows, RemoteVersion, RuleSet, ScanReport, SortRules,
};

use crate::{
    STEAM_APP_ID, config_resets, game_id, launcher_data, paths, rules, scanner, version, workshop,
};

/// In `bin/Win64_Shipping_Client`, the first one present wins.
const EXECUTABLES: [&str; 2] = ["Bannerlord.BLSE.Standalone.exe", "Bannerlord.exe"];

pub struct Bannerlord;

impl GameAdapter for Bannerlord {
    fn id(&self) -> GameId {
        game_id()
    }

    fn display_name(&self) -> &'static str {
        "Mount & Blade II: Bannerlord"
    }

    fn steam_app_id(&self) -> Option<u32> {
        Some(STEAM_APP_ID)
    }

    /// `<game>/Modules`, where official and local modules live together.
    fn install_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths.game_dir.join("Modules"))
    }

    fn installed_remote_versions(
        &self,
        paths: &GamePaths,
    ) -> Result<Vec<RemoteVersion>, AdapterError> {
        workshop::remote_versions(paths, &self.scan_mods(paths).mods)
    }

    fn workshop_item_links(&self, item_dir: &Path, item_id: &str) -> Vec<(PathBuf, String)> {
        workshop::item_links(item_dir, item_id)
    }

    /// `<Documents>/Mount and Blade II Bannerlord/Game Saves`, next to `Configs`.
    fn saves_dir(&self, paths: &GamePaths) -> Option<PathBuf> {
        Some(paths.config_dir.as_deref()?.parent()?.join("Game Saves"))
    }

    /// Saves are `.sav` files; a list can be read from them, not written into them.
    fn save_filter(&self) -> FileFilter {
        FileFilter {
            name: "Bannerlord saved game",
            extensions: &["sav"],
            default_file_name: "save.sav",
        }
    }

    fn parse_save_list(&self, bytes: &[u8]) -> Result<Vec<String>, AdapterError> {
        crate::save_file::modules(bytes).map_err(|error| AdapterError::Malformed {
            path: PathBuf::from("saved game"),
            message: error.to_string(),
        })
    }

    fn log_dir(&self, _paths: &GamePaths) -> Option<PathBuf> {
        paths::logs_dir()
    }

    fn log_extensions(&self) -> &'static [&'static str] {
        &["txt", "log"]
    }

    /// Mods' logs in `Configs/ModLogs`; seen on v1.4.8: `butterlib<date>.txt`,
    /// `default<date>.log`, `trace<date>.txt` and `Diplomacy<date>.log`.
    fn archived_logs(&self, paths: &GamePaths) -> Option<ArchivedLogs> {
        Some(ArchivedLogs {
            dir: paths.config_dir.as_deref()?.join("ModLogs"),
            depth: 1,
            // Every `.txt` and `.log` file there.
            names: ".",
        })
    }

    /// No probe module: the list goes on the command line and the run's
    /// `rgl_log_<pid>.txt` says what loaded and when the main menu showed up
    /// (lines seen in real logs, game v1.4.8).
    fn list_probe(&self) -> Option<ListProbe> {
        Some(ListProbe {
            probe_mod: None,
            // `[21:26:44.422] Initial Screen: Video is playing after refresh: True ..\..\Modules\Native\Videos\…`
            ready: ProbeReady::LogLine(r"^\[[\d:.]+\]\s*Initial Screen:"),
            // Not `rgl_log_errors_<pid>.txt`. The newest rather than the pid's:
            // a wrapper in the launch options starts the game under another pid.
            log: ProbeLog::NewestInLogDir(r"(?i)^rgl_log_\d+\.txt$"),
            // A line of its own, after a blank one (v1.5.7): `Unhandled Exception Code
            // 0xE0434352 at adress 0x7FFF42F2569A`. ButterLib's crash window then waits.
            crashed_pattern: Some(r"^Unhandled Exception Code"),
            windows: ProbeWindows {
                // ButterLib's crash report (BUTR.CrashReport: `{GameName} Crash Report`). The
                // log's Unhandled line only comes once the user closes it.
                crash: &["Bannerlord Crash Report"],
                // The engine asks it at start after a session that didn't close cleanly
                // (`safely_exited = 0` in `Configs/engine_config.txt`): "Game shut down
                // unexpectedly on previous session. Would you like to enable safe mode?"
                prompt: &["Safe Mode"],
            },
            // `[21:25:55.244] LoadWithFullPath  subModulePath = ..\..\Modules\SandBox/SubModule.xml `
            // names the folder, not the id. The game logs it for every module it
            // finds, listed or not, so a listed module missing here wasn't found.
            loaded_pattern: Some(
                r"^\[[\d:.]+\]\s*LoadWithFullPath\s+subModulePath\s*=.*?(?P<folder>[^\\/]+)[\\/]SubModule\.xml\s*$",
            ),
            disabled_patterns: &[],
        })
    }

    /// Patterns seen in real `rgl_log_*.txt` files (game v1.4.8).
    fn log_rules(&self) -> LogRules {
        LogRules {
            known_issues: &[
                KnownIssue {
                    id: "duplicate_def",
                    pattern: r"duplicate key sequence",
                },
                KnownIssue {
                    id: "cross_reference",
                    pattern: r"Unable to find item to add dependency",
                },
            ],
            // `rgl_log` lines carry no level: the generic words mark them. The
            // logs in `Configs/ModLogs` tag each line after its time and source,
            // `[2026-11-17T20:37:57.8768972-05:00] [Some.Source] [ERR]: …`.
            error_level: Some(r"\]\s*\[(?:ERR|FTL)\]:|exception|error"),
            warning_level: Some(r"\]\s*\[WRN\]:|warning"),
            mod_problems: &[
                r"duplicate key sequence",
                r"Unable to find item to add dependency",
            ],
            ..LogRules::default()
        }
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

    fn config_resets(&self, paths: &GamePaths) -> Vec<ConfigReset> {
        paths
            .config_dir
            .as_deref()
            .map(config_resets::config_resets)
            .unwrap_or_default()
    }

    fn community_rules_url(&self) -> Option<&'static str> {
        None
    }

    /// The Workshop search; with no text it is also the app's Workshop browser.
    fn mod_search_url(&self, mod_id: &str) -> Option<String> {
        Some(oxisort_steam::workshop_search_url(STEAM_APP_ID, mod_id))
    }

    fn parse_community_rules(&self, _text: &str) -> Result<RuleSet, AdapterError> {
        Ok(RuleSet::default())
    }

    /// BLSE's standalone executable when it is installed (many mods need it; it
    /// takes the same arguments), else the game's own.
    fn executable(&self, paths: &GamePaths) -> Option<PathBuf> {
        let bin = paths::client_bin(&paths.game_dir);
        EXECUTABLES
            .iter()
            .map(|name| bin.join(name))
            .find(|path| path.is_file())
    }

    /// `/singleplayer _MODULES_*Id1*Id2*…*_MODULES_`, in load order: the game
    /// takes its modules on the command line, not from LauncherData.xml.
    fn launch_args(&self, _paths: &GamePaths, active_ids: &[String]) -> Vec<String> {
        let mut args = vec!["/singleplayer".to_string()];
        if !active_ids.is_empty() {
            args.push(format!("_MODULES_*{}*_MODULES_", active_ids.join("*")));
        }
        args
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
    fn launches_with_the_active_modules_in_order() {
        let paths = crate::paths_for_game("game".into(), None);
        let ids = vec!["Bannerlord.Harmony".to_string(), "Native".to_string()];
        assert_eq!(
            Bannerlord.launch_args(&paths, &ids),
            [
                "/singleplayer",
                "_MODULES_*Bannerlord.Harmony*Native*_MODULES_"
            ]
        );
        assert_eq!(Bannerlord.launch_args(&paths, &[]), ["/singleplayer"]);
    }

    #[test]
    fn prefers_blse_when_it_is_installed() {
        let tmp = crate::test_support::TempDir::new("blse");
        let paths = crate::paths_for_game(tmp.path().into(), None);
        assert_eq!(Bannerlord.executable(&paths), None);
        let bin = "bin/Win64_Shipping_Client";
        tmp.write(&format!("{bin}/Bannerlord.exe"), "");
        assert!(
            Bannerlord
                .executable(&paths)
                .is_some_and(|p| p.ends_with("Bannerlord.exe"))
        );
        tmp.write(&format!("{bin}/Bannerlord.BLSE.Standalone.exe"), "");
        assert!(
            Bannerlord
                .executable(&paths)
                .is_some_and(|p| p.ends_with("Bannerlord.BLSE.Standalone.exe"))
        );
    }

    #[test]
    fn saves_sit_next_to_the_configs_folder() {
        let docs = PathBuf::from("Documents").join("Mount and Blade II Bannerlord");
        let paths = crate::paths_for_game("game".into(), Some(docs.join("Configs")));
        assert_eq!(Bannerlord.saves_dir(&paths), Some(docs.join("Game Saves")));
    }

    #[test]
    fn mod_logs_are_listed_from_the_configs_folder() {
        let configs = PathBuf::from("Documents").join("Configs");
        let paths = crate::paths_for_game("game".into(), Some(configs.clone()));
        let logs = Bannerlord.archived_logs(&paths).expect("a Configs folder");
        assert_eq!((logs.dir, logs.depth), (configs.join("ModLogs"), 1));
        let no_configs = crate::paths_for_game("game".into(), None);
        assert_eq!(Bannerlord.archived_logs(&no_configs), None);
    }

    #[test]
    fn libraries_sort_before_official_modules() {
        let rules = Bannerlord.sort_rules();
        let names: Vec<&str> = rules.tiers.iter().map(|tier| tier.name.as_str()).collect();
        assert_eq!(names, ["libraries", "official", "default"]);
        assert_eq!(rules.default_tier, 2);
    }

    #[test]
    fn missing_modules_are_searched_on_the_workshop() {
        for (id, encoded) in [
            ("Bannerlord.Harmony", "Bannerlord.Harmony"),
            ("Heal on Kill", "Heal%20on%20Kill"),
        ] {
            assert_eq!(
                Bannerlord.mod_search_url(id),
                Some(format!(
                    "https://steamcommunity.com/workshop/browse/?appid=261550&searchtext={encoded}&browsesort=textsearch"
                ))
            );
        }
    }
}
