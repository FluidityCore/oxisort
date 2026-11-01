//! Selecting a copy changes all consumers and remains isolated to an instance.
use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, GamePaths, Mod};
use oxisort_lib::mod_copies;
use oxisort_lib::state::{AppState, LoadedGame};
use oxisort_rimworld::{RimWorld, paths_for_game};

const ID: &str = "test.mod.a";

fn fixture(name: &str) -> (AppState, GamePaths) {
    let base = std::env::temp_dir().join(format!("oxisort-copies-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let game = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld");
    let paths = paths_for_game(game, Some(base.join("Config")));
    let state = AppState::new(base);
    state
        .store(
            "rimworld",
            LoadedGame {
                paths: paths.clone(),
                mods: RimWorld.scan_mods(&paths).mods,
                version: None,
                rules: None,
            },
        )
        .unwrap();
    (state, paths)
}

fn copy(state: &AppState, source: &str) -> Mod {
    state
        .with_game("rimworld", |game| {
            game.mods
                .iter()
                .find(|found| found.id.id == ID && found.source == source)
                .unwrap()
                .clone()
        })
        .unwrap()
}

fn first_path(mods: &[Mod]) -> &Path {
    &mods.iter().find(|found| found.id.id == ID).unwrap().path
}

#[test]
fn selection_controls_details_dependencies_serialization_and_the_next_scan() {
    let (state, paths) = fixture("selection");
    let ids = vec![ID.into()];
    let local = copy(&state, "local");
    let workshop = copy(&state, "workshop");
    assert!(!local.requires.is_empty());
    mod_copies::choose(&state, "rimworld", ID, &workshop.path).unwrap();
    state
        .with_game("rimworld", |game| {
            assert_eq!(game.mod_folder(ID), Some(workshop.path.clone()));
            assert!(game.select_with_rules(&ids)[0].requires.is_empty());
            assert_eq!(
                RimWorld.mod_list_ids(&ids, &game.mods),
                ["test.mod.a_steam"]
            );
        })
        .unwrap();
    let mut rescanned = RimWorld.scan_mods(&paths).mods;
    mod_copies::apply_saved(&state.config_dir, "rimworld", &mut rescanned);
    assert_eq!(first_path(&rescanned), workshop.path);
    let mut other = RimWorld.scan_mods(&paths).mods;
    mod_copies::apply_saved(&state.config_dir, "rimworld@other", &mut other);
    assert_eq!(first_path(&other), local.path);
    fs::remove_dir_all(state.config_dir).unwrap();
}

#[test]
fn imports_select_both_sources_and_unknown_paths_cannot_change_preferences() {
    let (state, _) = fixture("imports");
    mod_copies::import(&state, "rimworld", &["Test.Mod.A_STEAM".into()]).unwrap();
    let selected = state
        .with_game("rimworld", |game| {
            game.select(&[ID.into()])[0].source.clone()
        })
        .unwrap();
    assert_eq!(selected, "workshop");
    mod_copies::import(&state, "rimworld", &[ID.into()]).unwrap();
    let before = fs::read(state.config_dir.join("rimworld/mod-copies.json")).unwrap();
    assert!(mod_copies::choose(&state, "rimworld", ID, &PathBuf::from("unscanned")).is_err());
    assert_eq!(
        fs::read(state.config_dir.join("rimworld/mod-copies.json")).unwrap(),
        before
    );
    assert_eq!(
        state
            .with_game("rimworld", |game| game.select(&[ID.into()])[0]
                .source
                .clone())
            .unwrap(),
        "local"
    );
    fs::remove_dir_all(state.config_dir).unwrap();
}

#[test]
fn annotated_sharing_preserves_the_selected_copy_and_canonical_notes() {
    let (state, _) = fixture("shared");
    mod_copies::choose(&state, "rimworld", ID, &copy(&state, "workshop").path).unwrap();
    let notes = oxisort_lib::list_notes::ListNotes::default();
    let text = state
        .with_game("rimworld", |game| {
            oxisort_lib::shared_lists::export(&RimWorld, &[ID.into()], &game.mods, &notes, false)
                .unwrap()
        })
        .unwrap();
    let imported =
        oxisort_lib::shared_lists::import(&text, &RimWorld, &notes, |id| id == ID).unwrap();
    assert_eq!(imported.list.active, [ID]);
    assert!(imported.list.missing.is_empty());
    assert_eq!(imported.list.copy_ids, ["test.mod.a_steam"]);
    fs::remove_dir_all(state.config_dir).unwrap();
}
