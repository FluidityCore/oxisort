//! A shared list carries the instance's patches; the importing instance
//! installs them in its own patch mod and is told about the targets it lacks.
use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::GameAdapter;
use oxisort_lib::instance_import;
use oxisort_lib::instances::{self, Seed};
use oxisort_lib::list_notes::ListNotes;
use oxisort_lib::mod_patches::{self, Context, PatchDraft};
use oxisort_lib::patch_sharing::{self, SharedPatch, SharedTarget};
use oxisort_lib::shared_lists;
use oxisort_lib::state::{AppState, LoadedGame};
use oxisort_rimworld::{RimWorld, paths_for_game};

const GUNS: &str = "guns.mod";
const OPERATION: &str = "<li Class=\"PatchOperationReplace\">\n  <xpath>Defs/ThingDef[defName=\"Gun_Revolver\"]/statBases/MarketValue</xpath>\n  <value><MarketValue>300</MarketValue></value>\n</li>";

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A game folder with one local mod, and a state with the instances `keys` scanned.
fn fixture(name: &str, keys: &[&str]) -> (AppState, PathBuf) {
    let base = std::env::temp_dir().join(format!("oxisort-sharing-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let game = base.join("RimWorld");
    write(
        &game.join("Data/Core/About/About.xml"),
        "<ModMetaData><packageId>ludeon.rimworld</packageId><name>Core</name></ModMetaData>",
    );
    write(
        &game.join("Mods/Guns/About/About.xml"),
        &format!("<ModMetaData><packageId>{GUNS}</packageId><name>Guns</name></ModMetaData>"),
    );
    write(
        &game.join("Mods/Guns/1.6/Defs/Guns.xml"),
        "<Defs><ThingDef><defName>Gun_Revolver</defName><statBases><MarketValue>270</MarketValue></statBases></ThingDef></Defs>",
    );
    let state = AppState::new(base.join("config"));
    for key in keys {
        let paths = paths_for_game(game.clone(), Some(game.join("Config")));
        let mods = RimWorld.scan_mods(&paths).mods;
        let loaded = LoadedGame {
            paths,
            mods,
            version: Some("1.6.4633 rev1261".into()),
            rules: None,
        };
        state.store(key, loaded).unwrap();
    }
    (state, game)
}

fn target(id: &str, name: &str) -> SharedTarget {
    SharedTarget {
        id: id.into(),
        name: name.into(),
    }
}

fn shared(title: &str, targets: Vec<SharedTarget>, operations: &str) -> SharedPatch {
    SharedPatch {
        title: title.into(),
        targets,
        operations: operations.into(),
    }
}

#[test]
fn patches_travel_in_the_shared_list_and_install_in_another_instance() {
    let (state, game) = fixture("travel", &["rimworld", "rimworld@other"]);
    instances::create(&state.config_dir, "rimworld", "Other", &Seed::Empty).unwrap();
    let draft = PatchDraft {
        id: None,
        title: "Revolver price".into(),
        targets: vec![GUNS.into()],
        operations: OPERATION.into(),
    };
    mod_patches::save(&state, "rimworld", draft).unwrap();

    let exported = patch_sharing::export(&state, "rimworld").unwrap();
    assert_eq!(
        exported.patch_mod_id.as_deref(),
        Some("oxisort.patches.default")
    );
    assert_eq!(exported.patches.len(), 1);
    let mods = state
        .with_game("rimworld", |game| game.mods.clone())
        .unwrap();
    let text = shared_lists::export_with_patches(
        &RimWorld,
        &[GUNS.into()],
        &mods,
        &ListNotes::default(),
        false,
        exported.patches,
    )
    .unwrap();

    let imported = shared_lists::import(&text, &RimWorld, &ListNotes::default(), |_| true).unwrap();
    let report =
        patch_sharing::install_loaded(&state, "rimworld@other", &imported.patches).unwrap();
    assert_eq!(report.installed.len(), 1);
    assert!(report.installed[0].missing.is_empty() && report.skipped.is_empty());
    assert_eq!(
        report.patch_mod_id.as_deref(),
        Some("oxisort.patches.other")
    );
    let patch = game.join("Mods/OxisortPatches_other/Patches/revolver-price.xml");
    assert!(
        fs::read_to_string(patch)
            .unwrap()
            .contains("PatchOperationReplace")
    );
    let overview = mod_patches::overview(&state, "rimworld@other").unwrap();
    assert_eq!(overview.patches[0].title, "Revolver price");

    let again = patch_sharing::install_loaded(&state, "rimworld@other", &imported.patches).unwrap();
    assert!(again.installed.is_empty());
    assert_eq!(again.unchanged, 1);
    assert_eq!(
        mod_patches::overview(&state, "rimworld@other")
            .unwrap()
            .patches
            .len(),
        1
    );
}

#[test]
fn a_patch_is_installed_for_the_targets_present_and_the_missing_ones_are_reported() {
    let (state, _) = fixture("missing", &["rimworld"]);
    let patches = [
        shared(
            "Partly there",
            vec![target(GUNS, "Guns"), target("gone.mod", "Gone Mod")],
            OPERATION,
        ),
        shared(
            "Nothing there",
            vec![target("gone.mod", "Gone Mod")],
            OPERATION,
        ),
        shared("Invalid", vec![target(GUNS, "Guns")], "<not-an-operation/>"),
    ];
    let report = patch_sharing::install_loaded(&state, "rimworld", &patches).unwrap();
    assert_eq!(report.installed.len(), 1);
    assert_eq!(report.installed[0].title, "Partly there");
    assert_eq!(report.installed[0].missing, ["Gone Mod"]);
    let skipped: Vec<(&str, usize)> = report
        .skipped
        .iter()
        .map(|patch| (patch.title.as_str(), patch.missing.len()))
        .collect();
    assert_eq!(skipped, [("Nothing there", 1), ("Invalid", 0)]);
    let overview = mod_patches::overview(&state, "rimworld").unwrap();
    assert_eq!(overview.patches.len(), 1);
}

#[test]
fn a_list_without_patches_installs_nothing_and_reports_no_patch_mod() {
    let (state, game) = fixture("none", &["rimworld"]);
    let report = patch_sharing::install_loaded(&state, "rimworld", &[]).unwrap();
    assert!(report.installed.is_empty() && report.skipped.is_empty());
    assert_eq!(report.patch_mod_id, None);
    assert!(!game.join("Mods/OxisortPatches_default").exists());
}

#[test]
fn an_instance_made_from_a_list_gets_the_patches_and_its_patch_mod_in_the_list() {
    let (state, game) = fixture("instance", &["rimworld"]);
    let source = state
        .with_game("rimworld", |game| Context {
            paths: game.paths.clone(),
            mods: game.mods.clone(),
            version: game.version.clone(),
        })
        .unwrap();
    let text = format!(
        r#"{{"version":1,"game_id":"rimworld","mods":[{{"id":"{GUNS}"}}],
        "patches":[{{"title":"Revolver price","targets":[{{"id":"{GUNS}","name":"Guns"}},
        {{"id":"gone.mod","name":"Gone Mod"}}],"operations":{}}}]}}"#,
        serde_json::to_string(OPERATION).unwrap()
    );
    let imported = shared_lists::import(&text, &RimWorld, &ListNotes::default(), |_| true).unwrap();
    let base = &state.config_dir;
    let made =
        instance_import::create(base, &RimWorld, "Shared", "rimworld", &imported, &source).unwrap();
    assert_eq!(made.key, "rimworld@shared");
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(base.join(&made.key).join("active-list.json")).unwrap())
            .unwrap();
    assert_eq!(
        saved["ids"],
        serde_json::json!([GUNS, "oxisort.patches.shared"])
    );
    assert!(
        game.join("Mods/OxisortPatches_shared/Patches/revolver-price.xml")
            .is_file()
    );
    let pending = instance_import::take_pending(base, &made.key)
        .unwrap()
        .unwrap();
    assert_eq!(pending.patch_import.installed.len(), 1);
    assert_eq!(pending.patch_import.installed[0].missing, ["Gone Mod"]);
}
