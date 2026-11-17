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
    let report = report(&game, &dir, &probe, ProbeOutcome::Loaded, 45);

    assert_eq!(report.outcome, ProbeOutcome::Loaded);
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
