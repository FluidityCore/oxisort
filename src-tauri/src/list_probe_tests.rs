use std::fs;
use std::path::PathBuf;

use oxisort_core::GameAdapter;
use oxisort_zomboid::Zomboid;

use super::*;

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxisort-probe-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A Zomboid copy and a user folder with one local mod, an empty list and options.
fn zomboid_fixture(base: &Path) -> (GameSettings, GamePaths, Vec<Mod>) {
    let game = base.join("pz copy");
    fs::create_dir_all(game.join("media/lua")).unwrap();
    fs::write(game.join("ProjectZomboid64.exe"), "fake executable fixture").unwrap();
    let user = base.join("Zomboid");
    fs::create_dir_all(user.join("mods/TestLocal")).unwrap();
    fs::write(
        user.join("mods/TestLocal/mod.info"),
        "name=Test Local\nid=TestLocal\n",
    )
    .unwrap();
    fs::write(user.join("mods/default.txt"), "VERSION = 1,\nmods\n{\n}\n").unwrap();
    fs::write(user.join("mods/reset-mods-42_00.txt"), "marker").unwrap();
    fs::write(user.join("options.ini"), "termsOfServiceVersion=1\n").unwrap();
    let settings = GameSettings {
        game_dir: Some(game.clone()),
        config_dir: Some(user.clone()),
        ..GameSettings::default()
    };
    // Built by hand: resolving them would read the real ~/Zomboid.
    let paths = oxisort_zomboid::paths_for_game(game, Some(user));
    let mods = Zomboid.scan_mods(&paths).mods;
    (settings, paths, mods)
}

#[test]
fn a_test_folder_gets_the_local_mods_the_config_and_the_probe_last() {
    let base = sandbox("prepare");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let dir = base.join("list-test");
    fs::create_dir_all(dir.join("Saves/old")).unwrap();
    let layout = Zomboid.instance_data(&dir).unwrap();
    let probe = Zomboid.list_probe().unwrap();
    let used = prepare(&game, &dir, &layout, &probe, &["TestLocal".into()]).unwrap();

    assert!(!dir.join("Saves/old").exists(), "the folder starts empty");
    assert!(dir.join("mods/TestLocal/mod.info").is_file());
    assert!(dir.join("mods/reset-mods-42_00.txt").is_file());
    assert!(dir.join("options.ini").is_file());
    assert!(dir.join("mods/OxiAgentBridge/42/mod.info").is_file());
    let listed = Zomboid.read_active(&used).unwrap().unwrap();
    assert_eq!(listed, ["TestLocal", "OxiAgentBridge"]);
    let user_list = Zomboid.read_active(&paths).unwrap().unwrap();
    assert!(user_list.is_empty(), "the user's own list stays as it was");
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_report_names_the_mods_whose_lua_failed() {
    let base = sandbox("report");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let dir = base.join("list-test");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("console.txt"),
        "LOG  : Mod          f:0> loading TestLocal\n\
         ERROR: General      f:0> Lua((MOD:Test Local)).TestLocal.lua> Exception thrown\n",
    )
    .unwrap();
    let probe = Zomboid.list_probe().unwrap();
    let ids = ["TestLocal".to_string(), "TestGone".to_string()];
    let report = report(&game, &dir, &probe, &ids, ProbeOutcome::Loaded, 45);

    assert_eq!(report.outcome, ProbeOutcome::Loaded);
    assert_eq!(report.not_loaded, ["TestGone"]);
    assert_eq!(report.mods_with_errors.len(), 1);
    assert_eq!(report.mods_with_errors[0].id, "TestLocal");
    assert_eq!(report.mods_with_errors[0].errors, 1);
    assert_eq!(report.errors.len(), 1);
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_game_without_a_probe_cannot_test_its_list() {
    let base = sandbox("unsupported");
    let settings = GameSettings::default();
    let paths = GamePaths {
        game_dir: base.clone(),
        config_dir: None,
        mod_roots: Vec::new(),
    };
    let game = ProbeGame {
        adapter: &oxisort_rimworld::RimWorld,
        settings: &settings,
        paths: &paths,
        mods: &[],
    };
    let result = run(&game, &base.join("list-test"), &[], Duration::from_secs(1));
    assert!(matches!(result, Err(CommandError::Unavailable(_))));
    assert!(!base.join("list-test").exists());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn the_zomboid_pattern_finds_each_loaded_mod_even_with_spaces_and_crlf() {
    let pattern = Zomboid.list_probe().unwrap().loaded_pattern;
    let log = "LOG  : General      f:0> Loading Mods\r\n\
               LOG  : Mod          f:0> loading TestLocal\r\n\
               LOG  : Mod          f:0> loading Mod With Spaces\r\n\
               LOG  : Mod          f:0> mod \"TestLocal\" overrides media/x.json\r\n";
    let ids: Vec<String> = ["TestLocal", "Mod With Spaces", "TestGone"]
        .map(String::from)
        .to_vec();
    assert_eq!(not_loaded(log, pattern, &ids), ["TestGone"]);
}

#[test]
fn a_test_that_did_not_reach_the_menu_names_no_missing_mods() {
    let base = sandbox("closed");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let dir = base.join("list-test");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("console.txt"),
        "LOG  : General      f:0> Loading Mods\n",
    )
    .unwrap();
    let probe = Zomboid.list_probe().unwrap();
    let ids = ["TestLocal".to_string()];
    let report = report(&game, &dir, &probe, &ids, ProbeOutcome::Closed, 3);
    assert!(report.not_loaded.is_empty());
    fs::remove_dir_all(base).unwrap();
}

/// Lines from a 42.22.2 `console.txt`: two Java mods turning themselves off,
/// and three that only mention something disabled or unavailable.
const DISABLED_LOG: &str = "\
LOG  : General      f:0> [TrueBallistics] ERROR True Ballistics disabled: a required game method is missing (game update?). Vanilla firearm combat is used.\r\n\
LOG  : General      f:0> [ViewpointHeadlightPlacement] Disabled after API error: java.lang.ExceptionInInitializerError\r\n\
LOG  : General      f:0> [ViewpointBarricades] 1.0.11 ready: fitted barricade artwork and blank stack layers supported; debug probes disabled.\r\n\
LOG  : General      f:0> [ViewpointHeadlightPlacement] 1.4.18 loaded; owner-aware headlight shadows including captured vehicle keys; terrain-aligned lamps and floor detail normals; diagnostics disabled; Nyx Ifrit front and side lights.\r\n\
LOG  : General      f:0> [TrueLighting] ready: flashlight rig, eye adaptation, shader uniforms v3, camera state | unavailable: scene feed, fire flicker\r\n\
LOG  : General      f:0> [ViewpointHeadlightPlacement] Disabled after API error: java.lang.ExceptionInInitializerError\r\n";

#[test]
fn the_zomboid_patterns_find_mods_that_turned_themselves_off() {
    let patterns = Zomboid.list_probe().unwrap().disabled_patterns;
    let mods = [LogMod {
        id: "TrueBallisticsMod".into(),
        name: "True Ballistics".into(),
    }];
    let matcher = Matcher::new(&Zomboid.log_rules(), &mods);
    let found = disabled(DISABLED_LOG, patterns, &matcher);
    assert_eq!(
        found,
        [
            DisabledMod {
                tag: "TrueBallistics".into(),
                id: Some("TrueBallisticsMod".into()),
                text: "ERROR True Ballistics disabled: a required game method is missing \
                       (game update?). Vanilla firearm combat is used."
                    .into(),
            },
            DisabledMod {
                tag: "ViewpointHeadlightPlacement".into(),
                id: None,
                text: "Disabled after API error: java.lang.ExceptionInInitializerError".into(),
            },
        ]
    );
}

#[test]
fn only_a_test_that_reached_the_menu_names_disabled_mods() {
    let base = sandbox("disabled");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let dir = base.join("list-test");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("console.txt"), DISABLED_LOG).unwrap();
    let probe = Zomboid.list_probe().unwrap();
    let loaded = report(&game, &dir, &probe, &[], ProbeOutcome::Loaded, 30);
    assert_eq!(loaded.disabled.len(), 2);
    assert!(
        loaded.mods_with_errors.is_empty(),
        "LOG lines aren't errors"
    );
    let closed = report(&game, &dir, &probe, &[], ProbeOutcome::Closed, 3);
    assert!(closed.disabled.is_empty());
    fs::remove_dir_all(base).unwrap();
}
