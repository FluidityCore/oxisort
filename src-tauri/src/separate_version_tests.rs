use std::fs;
use std::path::PathBuf;

use oxisort_core::{GameAdapter, ModRoot};
use oxisort_rimworld::RimWorld;

use super::*;
use crate::launch_options::parse_launch;

const ACTIVE_XML: &str =
    "<ModsConfigData><activeMods><li>test.mod.a</li></activeMods></ModsConfigData>";

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxisort-separate-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn game_fixture(base: &Path) -> PathBuf {
    let game = base.join("game copy");
    let about = game.join("Data/Core/About");
    fs::create_dir_all(&about).unwrap();
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld/Data/Core/About/About.xml");
    fs::copy(fixture, about.join("About.xml")).unwrap();
    fs::write(game.join("Version.txt"), "1.6.fixture").unwrap();
    let name = if cfg!(windows) {
        "RimWorldWin64.exe"
    } else if cfg!(target_os = "macos") {
        "RimWorldMac.app"
    } else {
        "RimWorldLinux"
    };
    fs::write(game.join(name), "fake executable fixture").unwrap();
    game
}

fn seed(base: &Path, copy_config: bool) -> Seed {
    let config = base.join("source config");
    fs::create_dir_all(&config).unwrap();
    for name in [
        "ModsConfig.xml",
        "Prefs.xml",
        "KeyPrefs.xml",
        "unrelated.txt",
    ] {
        let content = if name == "ModsConfig.xml" {
            ACTIVE_XML
        } else {
            "fixture"
        };
        fs::write(config.join(name), content).unwrap();
    }
    let saved = GameSettings {
        game_dir: Some(game_fixture(base)),
        config_dir: Some(config),
        launch_args: "TEST=fixture wrapper %command% -custom".into(),
        launch_via_steam: true,
        ..GameSettings::default()
    };
    settings::save(base, "rimworld", &saved).unwrap();
    Seed::Separate {
        from: "rimworld".into(),
        game_dir: game_fixture(base),
        copy_config,
    }
}

#[test]
fn separate_creation_links_private_config_and_launch_without_touching_source() {
    let base = sandbox("linked");
    let seed = seed(&base, true);
    let made = create(&base, &RimWorld, "Medieval", &seed).unwrap();
    let saved = settings::load(&base, &made.key);
    let paths = settings::resolve_paths(&RimWorld, &saved).unwrap();
    let data = base.join(&made.key).join("game-data");
    assert_eq!(paths.config_dir, Some(data.join("Config")));
    assert_eq!(RimWorld.saves_dir(&paths), Some(data.join("Saves")));
    assert_launch(&saved, &data);
    assert_eq!(
        RimWorld.read_active(&paths).unwrap(),
        Some(vec!["test.mod.a".into()])
    );
    assert_eq!(
        fs::read_to_string(data.join("Config/Prefs.xml")).unwrap(),
        "fixture"
    );
    assert!(!data.join("Config/unrelated.txt").exists());
    RimWorld
        .write_active(&paths, &["test.mod.b".into()])
        .unwrap();
    assert_eq!(
        fs::read_to_string(base.join("source config/ModsConfig.xml")).unwrap(),
        ACTIVE_XML
    );
    fs::remove_dir_all(base).unwrap();
}

fn assert_launch(saved: &GameSettings, data: &Path) {
    let parsed = parse_launch(&saved.launch_args);
    assert_eq!(parsed.env, [("TEST".into(), "fixture".into())]);
    assert_eq!(parsed.wrapper, ["wrapper"]);
    assert_eq!(
        parsed.args,
        [
            "-custom".into(),
            format!("-savedatafolder={}", data.display())
        ]
    );
    assert!(!saved.launch_via_steam);
    assert_eq!(saved.private_data_dir.as_deref(), Some(data));
}

#[test]
fn skipping_copy_creates_empty_private_config_and_instances_never_share_data() {
    let base = sandbox("empty");
    let seed = seed(&base, false);
    let first = create(&base, &RimWorld, "First", &seed).unwrap();
    let second = create(&base, &RimWorld, "Second", &seed).unwrap();
    let a = settings::load(&base, &first.key);
    let b = settings::load(&base, &second.key);
    assert_ne!(a.config_dir, b.config_dir);
    assert_ne!(a.private_data_dir, b.private_data_dir);
    assert!(!a.config_dir.unwrap().join("ModsConfig.xml").exists());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn clone_and_restored_data_are_rebound_without_overwriting_their_config() {
    let base = sandbox("rebind");
    let made = create(&base, &RimWorld, "First", &seed(&base, true)).unwrap();
    let copy = create(
        &base,
        &RimWorld,
        "Copy",
        &Seed::Clone {
            from: made.key.clone(),
        },
    )
    .unwrap();
    let source = settings::load(&base, &made.key);
    let copied = settings::load(&base, &copy.key);
    assert_ne!(copied.private_data_dir, source.private_data_dir);
    assert!(copied.config_dir.unwrap().join("ModsConfig.xml").is_file());
    let archive = base.join("backup.zip");
    instances::backup(&base, &made.key, &archive).unwrap();
    let restored = instances::restore(&base, &archive, |_| true).unwrap();
    rebind(&base, &RimWorld, &restored.key).unwrap();
    let saved = settings::load(&base, &restored.key);
    assert_ne!(saved.private_data_dir, source.private_data_dir);
    assert_eq!(
        parse_launch(&saved.launch_args)
            .args
            .iter()
            .filter(|arg| arg.starts_with("-savedatafolder="))
            .count(),
        1
    );
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn invalid_installation_leaves_no_instance_and_no_data() {
    let base = sandbox("invalid");
    let seed = Seed::Separate {
        from: "rimworld".into(),
        game_dir: base.join("missing"),
        copy_config: false,
    };
    assert!(create(&base, &RimWorld, "Invalid", &seed).is_err());
    assert!(!base.join("rimworld@invalid").exists());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn external_mod_roots_survive_a_separate_installation() {
    let base = sandbox("roots");
    let seed = seed(&base, false);
    let mut source = settings::load(&base, "rimworld");
    let external = ModRoot {
        label: "shared".into(),
        path: base.join("shared-mods"),
    };
    source.extra_mod_roots.push(external.clone());
    settings::save(&base, "rimworld", &source).unwrap();
    let made = create(&base, &RimWorld, "Copy", &seed).unwrap();
    let paths = settings::resolve_paths(&RimWorld, &settings::load(&base, &made.key)).unwrap();
    assert!(paths.mod_roots.contains(&external));
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn edits_cannot_redirect_the_managed_data_argument() {
    let base = sandbox("options");
    let made = create(&base, &RimWorld, "Copy", &seed(&base, false)).unwrap();
    let saved = settings::load(&base, &made.key);
    let edited = launch_options(
        &RimWorld,
        &saved,
        "A=1 wrapper %command% -savedatafolder=elsewhere -extra",
    );
    let parsed = parse_launch(&edited);
    assert_eq!(parsed.env, [("A".into(), "1".into())]);
    assert_eq!(parsed.wrapper, ["wrapper"]);
    assert_eq!(parsed.args.len(), 2);
    assert!(parsed.args[1].contains(&made.key));
    fs::remove_dir_all(base).unwrap();
}

/// A Project Zomboid instance keeps the game's whole user folder, local mods
/// included, in its own data: the game reads all of it from `-cachedir`.
#[test]
fn a_zomboid_instance_owns_its_local_mods_list_and_cachedir() {
    use oxisort_zomboid::Zomboid;
    let base = sandbox("zomboid");
    let game = base.join("pz copy");
    fs::create_dir_all(game.join("media/lua")).unwrap();
    fs::write(game.join("ProjectZomboid64.exe"), "fake executable fixture").unwrap();
    let source = base.join("source Zomboid");
    fs::create_dir_all(source.join("mods/TestLocal")).unwrap();
    fs::write(
        source.join("mods/default.txt"),
        "VERSION = 1,\nmods\n{\n}\n",
    )
    .unwrap();
    fs::write(source.join("mods/reset-mods-42_00.txt"), "marker").unwrap();
    let saved = GameSettings {
        game_dir: Some(game.clone()),
        config_dir: Some(source.clone()),
        ..GameSettings::default()
    };
    settings::save(&base, "zomboid", &saved).unwrap();
    let seed = Seed::Separate {
        from: "zomboid".into(),
        game_dir: game,
        copy_config: true,
    };
    let made = create(&base, &Zomboid, "Own", &seed).unwrap();
    let own = settings::load(&base, &made.key);
    let paths = settings::resolve_paths(&Zomboid, &own).unwrap();
    let data = base.join(&made.key).join("game-data");
    assert_eq!(paths.config_dir.as_deref(), Some(data.as_path()));
    let local: Vec<_> = paths
        .mod_roots
        .iter()
        .filter(|r| r.label == "local")
        .collect();
    assert_eq!(local.len(), 1);
    assert_eq!(local[0].path, data.join("mods"));
    assert!(data.join("mods/default.txt").is_file());
    // Without the marker the game empties the copied list on its first run.
    assert!(data.join("mods/reset-mods-42_00.txt").is_file());
    assert!(!data.join("mods/TestLocal").exists());
    let args = parse_launch(&own.launch_args).args;
    assert_eq!(args, [format!("-cachedir={}", data.display())]);
    fs::remove_dir_all(base).unwrap();
}
