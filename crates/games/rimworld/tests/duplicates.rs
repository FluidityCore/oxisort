//! The fixture install contains test.mod.a in both Mods and Workshop.
use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, GamePaths};
use oxisort_rimworld::{RimWorld, paths_for_game};

const ID: &str = "test.mod.a";
const LOCAL: &str = include_str!("fixtures/duplicates/local.xml");
const WORKSHOP: &str = include_str!("fixtures/duplicates/workshop.xml");

fn fixture(name: &str, xml: &str) -> (PathBuf, GamePaths) {
    let config =
        std::env::temp_dir().join(format!("oxisort-duplicates-{name}-{}", std::process::id()));
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("ModsConfig.xml"), xml).unwrap();
    let game = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/steam-library/steamapps/common/RimWorld");
    let paths = paths_for_game(game, Some(config.clone()));
    (config, paths)
}

#[test]
fn reads_selects_and_writes_each_copy_using_the_games_ids() {
    for (source, xml, external) in [
        ("local", LOCAL, ID),
        ("workshop", WORKSHOP, "test.mod.a_steam"),
    ] {
        let (config, paths) = fixture(source, xml);
        let report = RimWorld.scan_mods(&paths);
        let active = RimWorld.read_active(&paths).unwrap().unwrap();
        assert_eq!(active, [ID]);
        let selected = report.mods.iter().find(|found| found.id.id == ID).unwrap();
        assert_eq!(selected.source, source);
        assert_eq!(RimWorld.mod_list_ids(&active, &report.mods), [external]);
        RimWorld
            .write_active(&paths, &RimWorld.mod_list_ids(&active, &report.mods))
            .unwrap();
        let saved = fs::read_to_string(config.join("ModsConfig.xml")).unwrap();
        assert!(saved.contains(&format!("<li>{external}</li>")));
        assert_eq!(RimWorld.read_active(&paths).unwrap().unwrap(), [ID]);
        fs::remove_dir_all(config).unwrap();
    }
}

#[test]
fn copy_selectors_fall_back_when_only_one_source_is_installed() {
    let (config, mut paths) = fixture("single", WORKSHOP);
    paths.mod_roots.retain(|root| root.label != "local");
    let report = RimWorld.scan_mods(&paths);
    let ids = vec![ID.into()];
    assert_eq!(RimWorld.mod_list_ids(&ids, &report.mods), ids);
    assert!(RimWorld.preferred_mod_copy(ID, &report.mods).is_some());
    paths.mod_roots.retain(|root| root.label != "workshop");
    assert!(
        RimWorld
            .preferred_mod_copy("test.mod.a_steam", &RimWorld.scan_mods(&paths).mods)
            .is_none()
    );
    fs::remove_dir_all(config).unwrap();
}

#[test]
fn only_a_terminal_copy_suffix_is_removed() {
    assert_eq!(
        RimWorld.canonical_mod_id("Test.Steam_Helper_STEAM"),
        "test.steam_helper"
    );
    assert_eq!(
        RimWorld.canonical_mod_id("test.mod_steam.helper"),
        "test.mod_steam.helper"
    );
}
