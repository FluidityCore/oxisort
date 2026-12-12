use std::path::{Path, PathBuf};

use crate::{
    AdapterError, FileFilter, GameAdapter, GameId, GamePaths, GameTerms, RuleSet, ScanReport,
    SortRules,
};

pub const EXAMPLE_ID: &str = "example";
pub const EXAMPLE_NAME: &str = "Example Game";

/// A game that is never installed: it detects nothing and scans no mods.
pub struct ExampleGame;

fn not_found() -> AdapterError {
    AdapterError::GameNotFound(EXAMPLE_NAME.into())
}

impl GameAdapter for ExampleGame {
    fn id(&self) -> GameId {
        GameId::new(EXAMPLE_ID)
    }

    fn display_name(&self) -> &'static str {
        EXAMPLE_NAME
    }

    fn terms(&self) -> GameTerms {
        GameTerms {
            manifest: "mod.txt",
            id_field: "id",
            launch_example: None,
        }
    }

    fn detect_paths(&self) -> Result<GamePaths, AdapterError> {
        Err(not_found())
    }

    fn paths_from_game_dir(&self, _game_dir: &Path) -> Result<GamePaths, AdapterError> {
        Err(not_found())
    }

    fn scan_mods(&self, _paths: &GamePaths) -> ScanReport {
        ScanReport {
            mods: vec![],
            issues: vec![],
            official: vec![],
        }
    }

    fn sort_rules(&self) -> SortRules {
        SortRules {
            tiers: vec![],
            default_tier: 0,
        }
    }

    fn game_version(&self, _paths: &GamePaths) -> Option<String> {
        None
    }

    fn read_active(&self, _paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
        Ok(None)
    }

    fn write_active(&self, _paths: &GamePaths, _ids: &[String]) -> Result<(), AdapterError> {
        Ok(())
    }

    fn community_rules_url(&self) -> Option<&'static str> {
        None
    }

    fn parse_community_rules(&self, _text: &str) -> Result<RuleSet, AdapterError> {
        Ok(RuleSet::default())
    }

    fn executable(&self, _paths: &GamePaths) -> Option<PathBuf> {
        None
    }

    fn mod_list_filter(&self) -> FileFilter {
        FileFilter {
            name: "Example mod list",
            extensions: &["txt"],
            default_file_name: "modlist.txt",
        }
    }

    fn parse_mod_list(&self, text: &str) -> Result<Vec<String>, AdapterError> {
        Ok(text.lines().map(str::to_string).collect())
    }

    fn export_mod_list(&self, ids: &[String], _game_version: Option<&str>) -> String {
        ids.join("\n")
    }
}

#[test]
fn default_adapter_does_not_claim_private_data_support() {
    assert_eq!(ExampleGame.instance_data(Path::new("private-data")), None);
}

#[test]
fn default_adapter_does_not_warn_about_undeclared_versions() {
    let active = vec![crate::test_support::test_mod("a")];
    assert!(
        ExampleGame
            .additional_version_issues(&active, "2.0")
            .is_empty()
    );
}

#[test]
fn default_adapter_keeps_external_ids_without_copy_preferences() {
    let mods = vec![crate::test_support::test_mod("a")];
    let ids = vec!["a".into(), "missing".into()];
    assert_eq!(ExampleGame.canonical_mod_id("External.ID"), "External.ID");
    assert_eq!(ExampleGame.preferred_mod_copy("a", &mods), None);
    assert_eq!(ExampleGame.mod_list_ids(&ids, &mods), ids);
}

#[test]
fn default_adapter_lets_the_user_order_mods() {
    assert_eq!(ExampleGame.game_decides_order(&["a".into()]), None);
}

#[test]
fn default_adapter_has_no_patch_format() {
    assert!(ExampleGame.patches().is_none());
}

#[test]
fn default_saves_are_text_mod_lists() {
    assert_eq!(ExampleGame.save_filter(), ExampleGame.mod_list_filter());
    assert_eq!(
        ExampleGame.parse_save_list(b"a\nb").expect("text list"),
        ["a", "b"]
    );
    assert!(ExampleGame.parse_save_list(&[0xff, 0xfe]).is_err());
}
