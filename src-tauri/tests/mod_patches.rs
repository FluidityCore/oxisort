//! Patches live in the instance's own patch mod, load after their targets and
//! ask for review when a targeted mod changes.
use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, PathCheck};
use oxisort_lib::mod_patches::{self, PatchDraft, PatchState};
use oxisort_lib::state::{AppState, LoadedGame};
use oxisort_rimworld::{RimWorld, paths_for_game};

const GUNS: &str = "guns.mod";
const XPATH: &str = r#"Defs/ThingDef[defName="Gun_Revolver"]/statBases/MarketValue"#;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn defs(price: u32) -> String {
    format!(
        r#"<Defs><ThingDef><defName>Gun_Revolver</defName><statBases><MarketValue>{price}</MarketValue></statBases></ThingDef></Defs>"#
    )
}

/// A game folder with one local mod, its definitions, and the state after scanning it.
fn fixture(name: &str) -> (AppState, PathBuf) {
    let base = std::env::temp_dir().join(format!("oxisort-patches-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let game = base.join("RimWorld");
    write(
        &game.join("Data/Core/About/About.xml"),
        "<ModMetaData><packageId>ludeon.rimworld</packageId><name>Core</name></ModMetaData>",
    );
    let guns = game.join("Mods/Guns");
    write(
        &guns.join("About/About.xml"),
        &format!(
            "<ModMetaData><packageId>{GUNS}</packageId><name>Guns</name><modVersion>1.0</modVersion></ModMetaData>"
        ),
    );
    write(&guns.join("1.6/Defs/Guns.xml"), &defs(270));
    let state = AppState::new(base.join("config"));
    rescan(&state, &game);
    (state, game)
}

fn rescan(state: &AppState, game: &Path) {
    let paths = paths_for_game(game.to_path_buf(), Some(game.join("Config")));
    let mods = RimWorld.scan_mods(&paths).mods;
    let loaded = LoadedGame {
        paths,
        mods,
        version: Some("1.6.4633 rev1261".into()),
        rules: None,
    };
    state.store("rimworld", loaded).unwrap();
}

fn draft(xpath: &str) -> PatchDraft {
    PatchDraft {
        id: None,
        title: "Revolver price".into(),
        targets: vec![GUNS.into()],
        operations: format!(
            "<li Class=\"PatchOperationReplace\">\n  <xpath>{xpath}</xpath>\n  <value><MarketValue>300</MarketValue></value>\n</li>"
        ),
    }
}

#[test]
fn a_saved_patch_creates_the_patch_mod_that_loads_after_its_target() {
    let (state, game) = fixture("save");
    let saved = mod_patches::save(&state, "rimworld", draft(XPATH)).unwrap();
    assert!(saved.created);
    assert_eq!(saved.patch_mod_id, "oxisort.patches.default");
    assert_eq!(saved.patch.id, "revolver-price");
    assert_eq!(saved.patch.state, PatchState::Ok);
    let folder = game.join("Mods/OxisortPatches_default");
    let about = fs::read_to_string(folder.join("About/About.xml")).unwrap();
    assert!(about.contains("<li>guns.mod</li>") && about.contains("<li>1.6</li>"));
    let patch = fs::read_to_string(folder.join("Patches/revolver-price.xml")).unwrap();
    assert!(patch.contains("PatchOperationFindMod") && patch.contains("<li>Guns</li>"));
    let reread = mod_patches::read(&state, "rimworld", "revolver-price").unwrap();
    assert_eq!(reread.operations, draft(XPATH).operations);
    assert!(
        !mod_patches::save(&state, "rimworld", draft(XPATH))
            .unwrap()
            .created
    );
}

#[test]
fn an_updated_target_asks_for_review_until_it_is_marked_reviewed() {
    let (state, game) = fixture("review");
    mod_patches::save(&state, "rimworld", draft(XPATH)).unwrap();
    // Workshop updates rewrite the files: size and time both change.
    write(
        &game.join("Mods/Guns/1.6/Defs/Guns.xml"),
        &format!("{}<!-- update -->", defs(999)),
    );
    rescan(&state, &game);
    let patch = &mod_patches::overview(&state, "rimworld").unwrap().patches[0];
    assert_eq!(patch.state, PatchState::Review);
    assert!(patch.targets[0].changed);
    mod_patches::mark_reviewed(&state, "rimworld", "revolver-price").unwrap();
    let patch = &mod_patches::overview(&state, "rimworld").unwrap().patches[0];
    assert_eq!(patch.state, PatchState::Ok);
}

#[test]
fn a_path_that_finds_nothing_breaks_the_patch_and_a_missing_target_is_reported() {
    let (state, game) = fixture("broken");
    mod_patches::save(&state, "rimworld", draft("Defs/ThingDef[defName=\"Gone\"]")).unwrap();
    let patch = &mod_patches::overview(&state, "rimworld").unwrap().patches[0];
    assert_eq!(patch.state, PatchState::Broken);
    assert_eq!(patch.problems[0].check, PathCheck::NoMatch);
    fs::remove_dir_all(game.join("Mods/Guns")).unwrap();
    rescan(&state, &game);
    let patch = &mod_patches::overview(&state, "rimworld").unwrap().patches[0];
    assert_eq!(patch.state, PatchState::MissingTargets);
}

#[test]
fn definitions_are_listed_read_and_checked_and_patches_can_be_deleted() {
    let (state, game) = fixture("defs");
    let defs = mod_patches::defs(&state, "rimworld", GUNS).unwrap();
    assert_eq!(defs[0].name, "Gun_Revolver");
    let xml = mod_patches::def(&state, "rimworld", GUNS, "ThingDef", "Gun_Revolver").unwrap();
    assert!(xml.contains("<MarketValue>270</MarketValue>"));
    let check = mod_patches::check(&state, "rimworld", XPATH, &[GUNS.into()]).unwrap();
    assert_eq!(check, PathCheck::Matches(1));
    mod_patches::save(&state, "rimworld", draft(XPATH)).unwrap();
    mod_patches::delete(&state, "rimworld", "revolver-price").unwrap();
    assert!(
        mod_patches::overview(&state, "rimworld")
            .unwrap()
            .patches
            .is_empty()
    );
    assert!(
        !game
            .join("Mods/OxisortPatches_default/Patches/revolver-price.xml")
            .exists()
    );
}

#[test]
fn a_patch_needs_a_target_and_valid_operations() {
    let (state, _) = fixture("invalid");
    let mut no_target = draft(XPATH);
    no_target.targets.clear();
    assert!(mod_patches::save(&state, "rimworld", no_target).is_err());
    let mut bad = draft(XPATH);
    bad.operations = "<Operation>".into();
    assert!(mod_patches::save(&state, "rimworld", bad).is_err());
}
