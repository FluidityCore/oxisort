use std::fs;
use std::path::PathBuf;

use oxisort_bannerlord::Bannerlord;
use oxisort_core::GameAdapter;
use oxisort_zomboid::Zomboid;

use super::*;

pub(super) fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxisort-probe-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A Zomboid copy and a user folder with one local mod, an empty list and options.
pub(super) fn zomboid_fixture(base: &Path) -> (GameSettings, GamePaths, Vec<Mod>) {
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

/// A Zomboid run in `dir`, which holds its `console.txt`.
fn ran(dir: &Path, outcome: ProbeOutcome, seconds: u32) -> Ran {
    Ran {
        outcome,
        seconds,
        log: Some(dir.join("console.txt")),
        folder: Some(dir.to_path_buf()),
        dialog: None,
        loaded: None,
    }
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
    let report = report(&game, &probe, &ids, ran(&dir, ProbeOutcome::Loaded, 45));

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
        adapter: &oxisort_factorio::Factorio,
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
    let pattern = Zomboid.list_probe().unwrap().loaded_pattern.unwrap();
    let log = "LOG  : General      f:0> Loading Mods\r\n\
               LOG  : Mod          f:0> loading TestLocal\r\n\
               LOG  : Mod          f:0> loading Mod With Spaces\r\n\
               LOG  : Mod          f:0> mod \"TestLocal\" overrides media/x.json\r\n";
    let ids: Vec<String> = ["TestLocal", "Mod With Spaces", "TestGone"]
        .map(String::from)
        .to_vec();
    assert_eq!(not_loaded(log, pattern, &ids, &[]), ["TestGone"]);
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
    let report = report(&game, &probe, &ids, ran(&dir, ProbeOutcome::Closed, 3));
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

/// Lines from a 42.23.0 `console.txt` with Viewpoint 0.1.7.2: two mods made
/// for 0.1.7 turn themselves off (Lua prints come twice, once behind the mod's
/// id), five Java add-ons lose a part. The last line is made up.
const LIMITED_LOG: &str = "\
LOG  : General      f:0> [TrueLighting][warn] Viewpoint does not expose what 'scene feed' needs (java.lang.NoSuchMethodException: viewpoint.FP.snapshot(viewpoint.core.Frame,zombie.iso.IsoCell,zombie.characters.IsoGameCharacter,int)). That feature stays off; everything else keeps working.\r\n\
LOG  : General      f:0> [ProjectViewpointQOL] Project Viewpoint 0.1.7.2 detected, but this mod supports 0.1.7. QOL features are disabled until the mod is updated.\r\n\
LOG  : General      f:0> [ViewpointController] Controller features are disabled. Update Project Viewpoint QOL Controller Support for the new version, or use Project Viewpoint 0.1.7.\r\n\
LOG  : General      f:0> [TrueWeathers][warn] vehicle glass: Viewpoint's vehicle_glass.frag is not the one this version knows; rain on vehicle glass off\r\n\
LOG  : General      f:0> [TrueWeathers][warn] vehicle glass: Viewpoint's vehicle_glass.frag is not the one this version knows; rain on vehicle glass off\r\n\
LOG  : General      f:0> [TrueWeathers][warn] shadows: Viewpoint's light.frag is not the one this version knows; contact shadows stay off (drawn as Viewpoint draws them)\r\n\
LOG  : General      f:0> [ViewpointLivingProps] Java: Viewpoint on/off switch not found (java.lang.NoSuchFieldException: switches)\r\n\
LOG  : General      f:0> [TrueLighting][warn] lamp choice: Viewpoint's lamp list is not readable (java.lang.ClassNotFoundException: viewpoint.light.SourceRegister$Entry); lamps are picked and faded as Viewpoint does (lamps down the road still drawn)\r\n\
LOG  : General      f:0> [ViewpointThrow][warn] 3D effects unavailable (java.lang.NoSuchFieldException: torchCount)\r\n\
LOG  : General      f:0> [ProjectViewpointQOLControllerSupport]     [ViewpointController] Controller features are disabled. Update Project Viewpoint QOL Controller Support for the new version, or use Project Viewpoint 0.1.7.\r\n\
LOG  : General      f:0> [ProjectViewpointQOL]     [ProjectViewpointQOL] QOL features are disabled. Update Project Viewpoint QOL for the new version, or use Project Viewpoint 0.1.7.\r\n\
LOG  : General      f:6> [FishingView][java] wider fish spots switched off: java.lang.NoSuchFieldException: fboRenderChunk\r\n\
LOG  : General      f:0> [ProjectViewpointQOL] radial menu hook missing (java.lang.NoSuchMethodException: open)\r\n";

#[test]
fn the_zomboid_patterns_tell_mods_turned_off_from_mods_with_a_part_off() {
    let probe = Zomboid.list_probe().unwrap();
    let mods = [
        "ProjectViewpointQOL",
        "ProjectViewpointQOLControllerSupport",
    ]
    .map(|id| LogMod {
        id: id.into(),
        name: id.into(),
    });
    let matcher = Matcher::new(&Zomboid.log_rules(), &mods);
    let (off, limited) = turned_off(LIMITED_LOG, &probe, &matcher);
    let off: Vec<_> = off
        .iter()
        .map(|m| (m.tag.as_str(), m.id.as_deref()))
        .collect();
    assert_eq!(
        off,
        [
            ("ProjectViewpointQOL", Some("ProjectViewpointQOL")),
            (
                "ProjectViewpointQOLControllerSupport",
                Some("ProjectViewpointQOLControllerSupport")
            ),
            ("ProjectViewpointQOL", Some("ProjectViewpointQOL")),
        ]
    );
    let limited: Vec<_> = limited.iter().map(|m| m.tag.as_str()).collect();
    assert_eq!(
        limited,
        [
            "TrueLighting",
            "ViewpointLivingProps",
            "TrueLighting",
            "ViewpointThrow",
            "FishingView",
            "TrueWeathers",
            "TrueWeathers",
        ]
    );
}

#[test]
fn two_installed_mods_with_the_same_message_are_both_named() {
    let log = "\
LOG  : General      f:0> [ModA] Disabled after API error: java.lang.ExceptionInInitializerError\r\n\
LOG  : General      f:0> [ModB] Disabled after API error: java.lang.ExceptionInInitializerError\r\n";
    let mods = ["ModA", "ModB"].map(|id| LogMod {
        id: id.into(),
        name: id.into(),
    });
    let matcher = Matcher::new(&Zomboid.log_rules(), &mods);
    let patterns = Zomboid.list_probe().unwrap().disabled_patterns;
    let found: Vec<_> = disabled(log, patterns, &matcher)
        .into_iter()
        .map(|m| m.id)
        .collect();
    assert_eq!(found, [Some("ModA".into()), Some("ModB".into())]);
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
    let loaded = report(&game, &probe, &[], ran(&dir, ProbeOutcome::Loaded, 30));
    assert_eq!(loaded.disabled.len(), 2);
    assert!(
        loaded.mods_with_errors.is_empty(),
        "LOG lines aren't errors"
    );
    let closed = report(&game, &probe, &[], ran(&dir, ProbeOutcome::Closed, 3));
    assert!(closed.disabled.is_empty());
    fs::remove_dir_all(base).unwrap();
}

/// A Bannerlord copy: `Native`, `Sandbox` in its `SandBox` folder and
/// `test.module` in `TestModule`.
fn bannerlord_fixture(base: &Path) -> (GamePaths, Vec<Mod>) {
    let game = base.join("bannerlord copy");
    for (folder, id) in [
        ("Native", "Native"),
        ("SandBox", "Sandbox"),
        ("TestModule", "test.module"),
    ] {
        fs::create_dir_all(game.join("Modules").join(folder)).unwrap();
        fs::write(
            game.join("Modules").join(folder).join("SubModule.xml"),
            format!(r#"<Module><Id value="{id}"/><Name value="{id}"/></Module>"#),
        )
        .unwrap();
    }
    let paths = oxisort_bannerlord::paths_for_game(game, None);
    let mods = Bannerlord.scan_mods(&paths).mods;
    (paths, mods)
}

/// Lines from a v1.4.8 `rgl_log_<pid>.txt` up to the main menu (CRLF and the
/// trailing spaces the game writes), with `TestModule` not found.
const RGL_LOG: &str = "\
[21:25:47.668] Command Args: /singleplayer _MODULES_*Native*Sandbox*test.module*_MODULES_ \r\n\
[21:25:55.035] Module Initialize begin... \r\n\
[21:25:55.226] LoadWithFullPath  subModulePath = ..\\..\\Modules\\Native/SubModule.xml \r\n\
[21:25:55.244] LoadWithFullPath  subModulePath = ..\\..\\Modules\\SandBox/SubModule.xml \r\n\
[21:25:55.250] Error: There is a duplicate key sequence 'test_piece' for the 'CraftingPiece_unique_attribute' key\r\n\
[21:26:11.877] Module Initialize end... \r\n\
[21:26:44.422] Initial Screen: Video is playing after refresh: True ..\\..\\Modules\\Native\\Videos\\initial_menu\\vlandia\\1440p_pc.ivf::..\\..\\Modules\\Native\\Videos\\initial_menu\\vlandia\\Main_Menu_Videos_Vlandia_Final.ogg \r\n";

/// A run that hung while loading: it never reached the main menu.
const RGL_LOG_HUNG: &str = "\
[21:25:47.668] Command Args: /singleplayer _MODULES_*Native*_MODULES_ \r\n\
[21:25:55.226] LoadWithFullPath  subModulePath = ..\\..\\Modules\\Native/SubModule.xml \r\n\
[21:26:01.000] TopScreen: GameLoadingScreen\r\n";

#[test]
fn bannerlord_tests_its_list_without_a_private_folder() {
    let probe = Bannerlord.list_probe().unwrap();
    assert!(!probe.needs_private_data());
    assert!(probe.probe_mod.is_none());
    assert!(crate::commands::settings::GameInfo::of(&Bannerlord).list_probe);
    assert!(Zomboid.list_probe().unwrap().needs_private_data());
}

#[test]
fn the_bannerlord_pattern_maps_loaded_folders_to_module_ids() {
    let base = sandbox("bannerlord-folders");
    let (_, mods) = bannerlord_fixture(&base);
    let pattern = Bannerlord.list_probe().unwrap().loaded_pattern.unwrap();
    let ids: Vec<String> = ["Native", "Sandbox", "test.module", "Gone"]
        .map(String::from)
        .to_vec();
    assert_eq!(
        not_loaded(RGL_LOG, pattern, &ids, &mods),
        ["test.module", "Gone"]
    );
    // An absolute path, and a folder name in another case.
    let other = "[01:00:00.000] LoadWithFullPath  subModulePath = D:\\Games\\Modules\\native/SubModule.xml\n";
    assert!(not_loaded(other, pattern, &ids[..1], &mods).is_empty());
    fs::remove_dir_all(base).unwrap();
}

#[cfg(windows)]
#[test]
fn the_game_is_asked_to_close_with_its_children_before_it_is_forced() {
    assert_eq!(taskkill_args(4242, false), ["/PID", "4242", "/T"]);
    assert_eq!(taskkill_args(4242, true), ["/PID", "4242", "/T", "/F"]);
}

/// A Bannerlord run whose log is in `logs`, as [`run`] watches it.
fn bannerlord_watch<'a>(
    game: &'a ProbeGame<'a>,
    probe: &'a ListProbe,
    logs: &'a Path,
) -> RunLog<'a> {
    RunLog {
        game,
        probe,
        round: None,
        dir: logs,
        log_dir: Some(logs.to_path_buf()),
        since_ms: 0,
        loaded: OnceCell::new(),
        played: OnceCell::new(),
        memory: PeakMemory::default(),
    }
}

#[test]
fn bannerlord_reached_the_menu_only_when_its_log_says_so() {
    let base = sandbox("bannerlord-ready");
    let (paths, mods) = bannerlord_fixture(&base);
    let settings = GameSettings::default();
    let game = ProbeGame {
        adapter: &Bannerlord,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = Bannerlord.list_probe().unwrap();
    let logs = base.join("logs");
    fs::create_dir_all(&logs).unwrap();
    let watch = bannerlord_watch(&game, &probe, &logs);
    assert_eq!(watch.seen(), Seen::Nothing, "no log yet");
    assert_eq!(outcome(&watch, Waited::Exited), ProbeOutcome::Closed);

    fs::write(logs.join("rgl_log_4242.txt"), RGL_LOG_HUNG).unwrap();
    assert_eq!(watch.seen(), Seen::Nothing);
    assert_eq!(outcome(&watch, Waited::TimedOut), ProbeOutcome::TimedOut);

    fs::write(logs.join("rgl_log_4242.txt"), RGL_LOG).unwrap();
    assert_eq!(watch.seen(), Seen::Ready);
    assert_eq!(outcome(&watch, Waited::Exited), ProbeOutcome::Loaded);
    fs::remove_dir_all(base).unwrap();
}

/// The end of a v1.5.7 `rgl_log_<pid>.txt` that crashed before the main menu,
/// while ButterLib's crash window waited for the user.
const RGL_LOG_CRASHED: &str = "\
[20:37:55.102] LoadWithFullPath  subModulePath = ..\\..\\Modules\\Native/SubModule.xml \r\n\
[20:37:58.344] AddGlobalLayer\r\n\
[20:39:31.357] \r\n\
\r\n\
Unhandled Exception Code 0xE0434352 at adress 0x7FFF42F2569A\r\n\
<#######################################################>\r\n\
@unknown_module@unknown_source 0x7FFF42F2569A\r\n\
#/_/artifacts/obj/MonoMod.Utils/release_net452/MonoMod.Utils.pdb@{5D3F1C2A-0000-0000-0000-000000000000}\r\n\
[20:39:32.781] Dump generation canceled by the user.\r\n";

#[test]
fn a_bannerlord_crash_ends_the_test_and_keeps_its_errors() {
    let base = sandbox("bannerlord-crash");
    let (paths, mods) = bannerlord_fixture(&base);
    let settings = GameSettings::default();
    let game = ProbeGame {
        adapter: &Bannerlord,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = Bannerlord.list_probe().unwrap();
    let logs = base.join("logs");
    fs::create_dir_all(&logs).unwrap();
    let log = logs.join("rgl_log_32032.txt");
    fs::write(&log, RGL_LOG_CRASHED).unwrap();
    let watch = bannerlord_watch(&game, &probe, &logs);
    assert_eq!(watch.seen(), Seen::Crashed);
    assert_eq!(outcome(&watch, Waited::Crashed), ProbeOutcome::Crashed);
    // Closed by hand after the crash window: still a crash.
    assert_eq!(outcome(&watch, Waited::Exited), ProbeOutcome::Crashed);

    let ids = ["Native".to_string(), "test.module".to_string()];
    let ran = Ran {
        outcome: ProbeOutcome::Crashed,
        seconds: 127,
        log: Some(log),
        folder: None,
        dialog: None,
        loaded: None,
    };
    let report = report(&game, &probe, &ids, ran);
    assert_eq!(report.outcome, ProbeOutcome::Crashed);
    assert!(
        report
            .errors
            .iter()
            .any(|error| error.text.contains("Unhandled Exception Code 0xE0434352")),
        "{:?}",
        report.errors
    );
    assert!(
        report.not_loaded.is_empty(),
        "only a run that reached the menu"
    );

    // Reaching the menu wins over a crash that comes after it.
    fs::write(
        logs.join("rgl_log_32032.txt"),
        format!("{RGL_LOG}{RGL_LOG_CRASHED}"),
    )
    .unwrap();
    assert_eq!(watch.seen(), Seen::Ready);
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn zomboid_has_no_crash_line_and_reads_no_log_while_it_waits() {
    let base = sandbox("zomboid-seen");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = Zomboid.list_probe().unwrap();
    assert_eq!(probe.crashed_pattern, None);
    assert!(probe.windows.is_empty(), "no window to look for");
    let dir = base.join("list-test");
    fs::create_dir_all(dir.join("Lua")).unwrap();
    fs::write(dir.join("console.txt"), RGL_LOG_CRASHED).unwrap();
    let watch = RunLog {
        game: &game,
        probe: &probe,
        round: None,
        dir: &dir,
        log_dir: None,
        since_ms: 0,
        loaded: OnceCell::new(),
        played: OnceCell::new(),
        memory: PeakMemory::default(),
    };
    assert_eq!(watch.seen(), Seen::Nothing);
    assert_eq!(outcome(&watch, Waited::Exited), ProbeOutcome::Closed);
    // Where 42.23 writes it; 42.22 wrote it in `Lua`.
    let ready = dir.join("mod_storage/oxiagentbridge/oxi_agent_bridge_ready.txt");
    fs::create_dir_all(ready.parent().unwrap()).unwrap();
    fs::write(&ready, "loaded").unwrap();
    assert_eq!(outcome(&watch, Waited::Exited), ProbeOutcome::Loaded);
    fs::remove_file(ready).unwrap();
    fs::write(dir.join("Lua/oxi_agent_bridge_ready.txt"), "loaded").unwrap();
    assert_eq!(outcome(&watch, Waited::Exited), ProbeOutcome::Loaded);
    fs::remove_dir_all(base).unwrap();
}

/// Who shows each window, as `tasklist /FI "WINDOWTITLE eq <title>*"` would say.
fn shown<'a>(windows: &'a [(&'a str, &'a str, u32)]) -> impl Fn(&str) -> Vec<WindowOwner> + 'a {
    move |title| {
        windows
            .iter()
            .filter(|(shown, _, _)| shown.to_lowercase().starts_with(&title.to_lowercase()))
            .map(|(_, image, pid)| WindowOwner {
                image: (*image).into(),
                pid: *pid,
            })
            .collect()
    }
}

#[test]
fn bannerlord_stops_at_the_crash_report_and_the_safe_mode_question() {
    let windows = Bannerlord.list_probe().unwrap().windows;
    let game = GameProcess {
        pid: 31892,
        image: Some("Bannerlord.BLSE.Standalone.exe".into()),
    };
    let crash = [(
        "Bannerlord Crash Report",
        "Bannerlord.BLSE.Standalone.exe",
        31892,
    )];
    assert_eq!(
        game.stopper(&windows, shown(&crash)),
        Some(Stopper {
            title: "Bannerlord Crash Report",
            pid: 31892,
            crash: true,
        })
    );
    // The engine's question, from the game under a wrapper (another pid, the same image).
    let prompt = [("Safe Mode", "bannerlord.blse.standalone.exe", 5150)];
    let asked = game.stopper(&windows, shown(&prompt)).unwrap();
    assert_eq!(
        (asked.title, asked.pid, asked.crash),
        ("Safe Mode", 5150, false)
    );
    // Another program's window with such a title isn't the game's.
    let other = [("Safe Mode - Notepad", "notepad.exe", 777)];
    assert_eq!(game.stopper(&windows, shown(&other)), None);
    assert_eq!(game.stopper(&windows, shown(&[])), None);
}

#[test]
fn a_window_ends_the_test_as_a_crash_or_as_blocked_and_names_it() {
    let base = sandbox("bannerlord-window");
    let (paths, mods) = bannerlord_fixture(&base);
    let settings = GameSettings::default();
    let game = ProbeGame {
        adapter: &Bannerlord,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = Bannerlord.list_probe().unwrap();
    let logs = base.join("logs");
    fs::create_dir_all(&logs).unwrap();
    let log = logs.join("rgl_log_31892.txt");
    fs::write(&log, RGL_LOG_HUNG).unwrap();
    let watch = bannerlord_watch(&game, &probe, &logs);
    let window = |title, crash| {
        Waited::Window(Stopper {
            title,
            pid: 31892,
            crash,
        })
    };
    let crashed = window("Bannerlord Crash Report", true);
    assert_eq!(outcome(&watch, crashed), ProbeOutcome::Crashed);
    let asked = window("Safe Mode", false);
    assert_eq!(outcome(&watch, asked), ProbeOutcome::Blocked);

    let ran = Ran {
        outcome: ProbeOutcome::Blocked,
        seconds: 9,
        log: Some(log),
        folder: None,
        dialog: Some("Safe Mode"),
        loaded: None,
    };
    let report = report(&game, &probe, &[], ran);
    assert_eq!(report.dialog.as_deref(), Some("Safe Mode"));
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn the_run_log_is_the_newest_rgl_log_written_since_the_launch() {
    let base = sandbox("bannerlord-newest");
    let pattern = r"(?i)^rgl_log_\d+\.txt$";
    let extensions: &'static [&'static str] = &["txt", "log"];
    let now = SystemTime::now();
    let old = now - Duration::from_secs(3600);
    let write = |name: &str, modified: SystemTime| {
        let file = fs::File::create(base.join(name)).unwrap();
        file.set_modified(modified).unwrap();
    };
    write("rgl_log_100.txt", old);
    let launched = old + Duration::from_secs(60);
    let since = launched.duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    assert_eq!(newest_log(&base, pattern, extensions, since), None);

    write("rgl_log_errors_200.txt", now);
    write("watchdog_log_200.txt", now);
    write("rgl_log_200.txt", launched + Duration::from_secs(5));
    assert_eq!(
        newest_log(&base, pattern, extensions, since),
        Some(base.join("rgl_log_200.txt"))
    );
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_bannerlord_report_names_the_modules_it_did_not_find_and_no_folder() {
    let base = sandbox("bannerlord-report");
    let (paths, mods) = bannerlord_fixture(&base);
    let settings = GameSettings::default();
    let game = ProbeGame {
        adapter: &Bannerlord,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let log = base.join("rgl_log_4242.txt");
    fs::write(&log, RGL_LOG).unwrap();
    let probe = Bannerlord.list_probe().unwrap();
    let ids: Vec<String> = ["Native", "Sandbox", "test.module"]
        .map(String::from)
        .to_vec();
    let ran = Ran {
        outcome: ProbeOutcome::Loaded,
        seconds: 57,
        log: Some(log.clone()),
        folder: None,
        dialog: None,
        loaded: None,
    };
    let report = report(&game, &probe, &ids, ran);
    assert_eq!(report.not_loaded, ["test.module"]);
    assert_eq!(report.errors.len(), 1);
    assert!(report.errors[0].text.contains("duplicate key sequence"));
    assert_eq!(report.folder, None);
    assert_eq!(report.log, Some(log.display().to_string()));
    fs::remove_dir_all(base).unwrap();
}

/// A RimWorld copy with Agent Bridge (unless `bridge` is false) and one mod, and
/// the user's config folder with a list and a `Logs` folder next to it.
fn rimworld_fixture(base: &Path, bridge: bool) -> (GamePaths, Vec<Mod>) {
    let game = base.join("RimWorld");
    let about = |id: &str, name: &str| {
        format!("<ModMetaData><packageId>{id}</packageId><name>{name}</name></ModMetaData>")
    };
    fs::create_dir_all(game.join("Data/Core/About")).unwrap();
    fs::write(
        game.join("Data/Core/About/About.xml"),
        about("ludeon.rimworld", "Core"),
    )
    .unwrap();
    fs::create_dir_all(game.join("Mods/TestMod/About")).unwrap();
    fs::write(
        game.join("Mods/TestMod/About/About.xml"),
        about("test.mod", "Test Mod"),
    )
    .unwrap();
    if bridge {
        fs::create_dir_all(game.join("Mods/AgentBridge/About")).unwrap();
        fs::write(
            game.join("Mods/AgentBridge/About/About.xml"),
            about("Akseleron.AgentBridge", "Agent Bridge"),
        )
        .unwrap();
    }
    let data = base.join("RimWorld by Ludeon Studios");
    fs::create_dir_all(data.join("Config")).unwrap();
    fs::create_dir_all(data.join("Logs")).unwrap();
    fs::write(
        data.join("Config/ModsConfig.xml"),
        "<ModsConfigData><version>1.6.4633 rev1261</version><activeMods><li>test.mod</li></activeMods></ModsConfigData>",
    )
    .unwrap();
    let paths = oxisort_rimworld::paths_for_game(game, Some(data.join("Config")));
    let mods = oxisort_rimworld::RimWorld.scan_mods(&paths).mods;
    (paths, mods)
}

const BRIDGE_READY: &str = "Initializing engine\r\n\
    [AgentBridge] 1.2.0: 54 commands registered, listening on 127.0.0.1:41999\r\n";

#[test]
fn rimworld_refuses_to_open_the_game_without_agent_bridge_installed() {
    let base = sandbox("rimworld-no-bridge");
    let (paths, mods) = rimworld_fixture(&base, false);
    let settings = GameSettings::default();
    let game = ProbeGame {
        adapter: &oxisort_rimworld::RimWorld,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let dir = base.join("list-test");
    let result = run(&game, &dir, &["test.mod".into()], Duration::from_secs(1));
    assert!(
        matches!(&result, Err(CommandError::ProbeModMissing(id)) if id == "akseleron.agentbridge"),
        "{result:?}"
    );
    assert!(!dir.exists(), "nothing is prepared and no game starts");
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_rimworld_test_folder_lists_agent_bridge_last_and_once() {
    let base = sandbox("rimworld-prepare");
    let (paths, mods) = rimworld_fixture(&base, true);
    let settings = GameSettings {
        game_dir: Some(paths.game_dir.clone()),
        config_dir: paths.config_dir.clone(),
        ..GameSettings::default()
    };
    let rimworld = oxisort_rimworld::RimWorld;
    let game = ProbeGame {
        adapter: &rimworld,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = rimworld.list_probe().unwrap();
    let dir = base.join("list-test");
    let layout = rimworld.instance_data(&dir).unwrap();
    assert_eq!(
        layout.launch_args,
        [format!("-savedatafolder={}", dir.display())]
    );
    let used = prepare(&game, &dir, &layout, &probe, &["test.mod".into()]).unwrap();
    assert_eq!(
        rimworld.read_active(&used).unwrap().unwrap(),
        ["test.mod", "akseleron.agentbridge"]
    );
    // Already in the list: it stays where it is.
    let ids = ["Akseleron.AgentBridge".to_string(), "test.mod".to_string()];
    let used = prepare(&game, &dir, &layout, &probe, &ids).unwrap();
    assert_eq!(
        rimworld.read_active(&used).unwrap().unwrap(),
        ["akseleron.agentbridge", "test.mod"]
    );
    let own = rimworld.read_active(&paths).unwrap().unwrap();
    assert_eq!(own, ["test.mod"], "the user's own list stays as it was");
    fs::remove_dir_all(base).unwrap();
}

/// Answers one connection per reply, in turn, as Agent Bridge's server would:
/// a request without the token `secret` is refused. Returns its port.
fn bridge_server(replies: Vec<&'static str>) -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for reply in replies {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let read = std::io::Read::read(&mut stream, &mut request).unwrap();
            let request = String::from_utf8_lossy(&request[..read]).to_lowercase();
            let status = if request.contains("x-token: secret") {
                "200 OK"
            } else {
                "401 Unauthorized"
            };
            let answer = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            );
            std::io::Write::write_all(&mut stream, answer.as_bytes()).unwrap();
        }
    });
    port
}

const BRIDGE_LOADING: &str = r#"{"ok":true,"result":{"programState":"Entry","loading":true}}"#;
const BRIDGE_MENU: &str = r#"{"ok":true,"result":{"programState":"Entry"}}"#;
/// Agent Bridge's `mods` with `fields: ["id"]`: the mods the game runs.
const BRIDGE_MODS: &str = r#"{"ok":true,"result":[{"id":"ludeon.rimworld"},{"id":"test.mod"},{"id":"akseleron.agentbridge"}]}"#;

#[test]
fn rimworld_is_ready_when_agent_bridge_says_the_game_reached_its_menu() {
    let base = sandbox("rimworld-ready");
    let (paths, mods) = rimworld_fixture(&base, true);
    let settings = GameSettings::default();
    let rimworld = oxisort_rimworld::RimWorld;
    let game = ProbeGame {
        adapter: &rimworld,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = rimworld.list_probe().unwrap();
    let dir = base.join("list-test");
    fs::create_dir_all(&dir).unwrap();
    let watch = RunLog::new(&game, &dir, &probe);
    let (variable, descriptor) = watch.descriptor().unwrap();
    assert_eq!(variable, "RWB_DESCRIPTOR");
    assert!(descriptor.starts_with(&dir), "in the test folder");
    assert_eq!(watch.seen(), Seen::Nothing, "the server isn't up yet");

    // Its log line isn't the end: the server listens while mods still load.
    let player = base.join("RimWorld by Ludeon Studios/Logs/Player.log");
    fs::write(&player, BRIDGE_READY).unwrap();
    let port = bridge_server(vec![BRIDGE_MENU, BRIDGE_LOADING, BRIDGE_MENU, BRIDGE_MODS]);
    let written = |token: &str| {
        let text = format!(r#"{{"protocol":1,"port":{port},"token":"{token}","pid":1}}"#);
        fs::write(&descriptor, text).unwrap();
    };
    written("not-the-token");
    assert_eq!(watch.seen(), Seen::Nothing, "a refused question is a no");
    written("secret");
    assert_eq!(watch.seen(), Seen::Nothing, "still loading");
    assert_eq!(watch.seen(), Seen::Ready);
    assert_eq!(watch.path(), Some(player));
    // Asked at once, before Oxisort closes the game.
    assert_eq!(watch.loaded.get().map(String::as_str), Some(BRIDGE_MODS));
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_rimworld_report_names_the_mods_agent_bridge_says_the_game_does_not_run() {
    let base = sandbox("rimworld-report");
    let (paths, mods) = rimworld_fixture(&base, true);
    let settings = GameSettings::default();
    let game = ProbeGame {
        adapter: &oxisort_rimworld::RimWorld,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = oxisort_rimworld::RimWorld.list_probe().unwrap();
    let log = base.join("Player.log");
    fs::write(&log, BRIDGE_READY).unwrap();
    let ran = |outcome, loaded: Option<&str>| Ran {
        outcome,
        seconds: 30,
        log: Some(log.clone()),
        folder: Some(base.join("list-test")),
        dialog: None,
        loaded: loaded.map(str::to_string),
    };
    let ids = [
        "ludeon.rimworld".to_string(),
        "test.mod".into(),
        "gone.mod".into(),
    ];
    let named = report(
        &game,
        &probe,
        &ids,
        ran(ProbeOutcome::Loaded, Some(BRIDGE_MODS)),
    );
    assert_eq!(named.not_loaded, ["gone.mod"]);
    // Without its answer, or before the menu, the log can't say: none is named.
    let unknown = report(&game, &probe, &ids, ran(ProbeOutcome::Loaded, None));
    assert!(unknown.not_loaded.is_empty());
    let refused = r#"{"ok":false,"error":"main thread did not answer"}"#;
    let refused = report(
        &game,
        &probe,
        &ids,
        ran(ProbeOutcome::Loaded, Some(refused)),
    );
    assert!(
        refused.not_loaded.is_empty(),
        "an error isn't a game without mods"
    );
    let timed_out = report(
        &game,
        &probe,
        &ids,
        ran(ProbeOutcome::TimedOut, Some(BRIDGE_MODS)),
    );
    assert!(timed_out.not_loaded.is_empty());
    fs::remove_dir_all(base).unwrap();
}

/// Agent Bridge's errors while RimWorld loads, as Waylith logs them (1.7.5028),
/// and one error of the list's own.
const BRIDGE_NOISE: &str = "2026-12-04 16:10:21.503 ERROR [Verse] No active language! Cannot translate from key AB_StatusClick.\r\n\
    \x20   at Verse.Log.Error(String text) [0x1C]\r\n\
    \x20   at Verse.Translator.TryTranslate(String key, TaggedString& result) [0x1D]\r\n\
    \x20   at AgentBridge.StatusOverlay.Refresh() [0x212]\r\n\
    2026-12-04 16:10:22.067 ERROR [UnityWorld] [AgentBridge.PumpBehaviour] OnGUI threw: System.NullReferenceException: Object reference not set to an instance of an object.\r\n\
    \x20  at Verse.Find.get_ActiveLanguageWorker() in Assembly-CSharp.dll:token 0x600374e+0x0\r\n\
    \x20  at AgentBridge.StatusOverlay.Refresh() in AgentBridge.dll:token 0x600056e+0x212\r\n\
    2026-12-04 16:10:30.100 ERROR [Verse] Could not resolve cross-reference to Verse.ThingDef named TestThing\r\n";

#[test]
fn a_report_leaves_out_the_errors_of_the_probe_mod_oxisort_added() {
    let base = sandbox("rimworld-probe-noise");
    let (paths, mods) = rimworld_fixture(&base, true);
    let settings = GameSettings::default();
    let game = ProbeGame {
        adapter: &oxisort_rimworld::RimWorld,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = oxisort_rimworld::RimWorld.list_probe().unwrap();
    let log = base.join("Player.log");
    fs::write(&log, BRIDGE_NOISE).unwrap();
    let ran = || Ran {
        outcome: ProbeOutcome::Loaded,
        seconds: 30,
        log: Some(log.clone()),
        folder: None,
        dialog: None,
        loaded: None,
    };
    let report_for = |ids: &[&str]| {
        let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
        report(&game, &probe, &ids, ran())
    };
    let added = report_for(&["test.mod"]);
    let texts: Vec<&str> = added
        .errors
        .iter()
        .map(|error| error.text.as_str())
        .collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    assert!(texts[0].contains("cross-reference"));
    assert!(
        added.mods_with_errors.is_empty(),
        "{:?}",
        added.mods_with_errors
    );

    // In the user's own list, its errors are the list's.
    let listed = report_for(&["test.mod", "Akseleron.AgentBridge"]);
    assert_eq!(listed.errors.len(), 3);
    fs::remove_dir_all(base).unwrap();
}

// ZombieBuddy 2.3.4 on 42.22.2, while it waits and once the user answered.
const ZB_ASKED: &str = "LOG  : General      f:0> [ZB] Java mod approvals read from C:/Users/u/.zombie_buddy/mod_approvals.json: 47 mod(s)
LOG  : General      f:0> Waiting for Java mods approval…
LOG  : General      f:0> Loading Mods
";
const ZB_ANSWERED: &str = "LOG  : General      f:0> [ZB] Java mod approvals written to C:/Users/u/.zombie_buddy/mod_approvals.json: 55 mod(s)
";

#[test]
fn a_zomboid_test_that_times_out_on_zombie_buddy_s_question_is_blocked_by_it() {
    let base = sandbox("zomboid-asked");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let probe = Zomboid.list_probe().unwrap();
    let dir = base.join("list-test");
    fs::create_dir_all(&dir).unwrap();
    let watch = RunLog {
        game: &game,
        probe: &probe,
        round: None,
        dir: &dir,
        log_dir: None,
        since_ms: 0,
        loaded: OnceCell::new(),
        played: OnceCell::new(),
        memory: PeakMemory::default(),
    };
    fs::write(dir.join("console.txt"), ZB_ASKED).unwrap();
    assert_eq!(
        ending(&watch, Waited::TimedOut),
        (
            ProbeOutcome::Blocked,
            Some("ZombieBuddy — Java mod approval")
        )
    );
    assert_eq!(ending(&watch, Waited::Exited), (ProbeOutcome::Closed, None));
    fs::write(dir.join("console.txt"), format!("{ZB_ASKED}{ZB_ANSWERED}")).unwrap();
    assert_eq!(
        ending(&watch, Waited::TimedOut),
        (ProbeOutcome::TimedOut, None)
    );
    fs::remove_dir_all(base).unwrap();
}

/// A report of one round in `dir`, with the log the game leaves there.
fn round_report(dir: &Path, outcome: ProbeOutcome) -> RoundReport {
    RoundReport {
        report: ProbeReport {
            outcome,
            seconds: 120,
            mods_with_errors: Vec::new(),
            errors: Vec::new(),
            not_loaded: Vec::new(),
            disabled: Vec::new(),
            limited: Vec::new(),
            not_approved: Vec::new(),
            skipped: Vec::new(),
            folder: Some(dir.display().to_string()),
            log: Some(dir.join("console.txt").display().to_string()),
            dialog: None,
        },
        played_seconds: Some(20),
        failed_step: None,
        peak_memory_mb: None,
    }
}

#[test]
fn the_second_round_runs_only_after_the_first_one_ended_well() {
    let world = Zomboid.world_probe().unwrap();
    let played = |outcomes: &[ProbeOutcome]| {
        let mut left = outcomes.iter();
        let mut names = Vec::new();
        let report = in_turn(&world, 1, |name, round| {
            names.push((name.to_string(), round.clone()));
            Ok(round_report(Path::new("list-test"), *left.next().unwrap()))
        });
        (report.unwrap(), names)
    };
    let (both, names) = played(&[ProbeOutcome::Loaded, ProbeOutcome::Closed]);
    assert_eq!(
        names,
        [
            ("new_game".to_string(), world.new_game.clone()),
            ("continue_game".to_string(), world.continue_game.clone()),
        ]
    );
    let continued = both.continue_game.unwrap();
    assert_eq!(continued.report.outcome, ProbeOutcome::Closed);

    for failed in [
        ProbeOutcome::Closed,
        ProbeOutcome::Crashed,
        ProbeOutcome::Blocked,
        ProbeOutcome::TimedOut,
    ] {
        let (report, names) = played(&[failed]);
        assert_eq!(names.len(), 1);
        assert_eq!(report.new_game.report.outcome, failed);
        assert!(report.continue_game.is_none());
    }
}

#[test]
fn more_continues_run_in_turn_until_one_does_not_end_well() {
    let world = Zomboid.world_probe().unwrap();
    let more = &world.long_play.as_ref().unwrap().more_continues;
    let played = |continues: usize, outcomes: &[ProbeOutcome]| {
        let mut left = outcomes.iter();
        let mut names = Vec::new();
        let report = in_turn(&world, continues, |name, round| {
            names.push((name.to_string(), round.clone()));
            Ok(round_report(Path::new("list-test"), *left.next().unwrap()))
        });
        (report.unwrap(), names)
    };
    let loaded = ProbeOutcome::Loaded;
    let (all, names) = played(3, &[loaded, loaded, loaded, loaded]);
    let expected = [
        ("new_game", &world.new_game),
        ("continue_game", &world.continue_game),
        ("continue_game_2", &more[0]),
        ("continue_game_3", &more[1]),
    ];
    let expected = expected.map(|(name, round)| (name.to_string(), round.clone()));
    assert_eq!(names, expected);
    assert!(all.continue_game.is_some());
    assert_eq!(all.more_continues.len(), 2);

    // The second continue fails: the third one has no save to continue.
    let (cut, names) = played(3, &[loaded, loaded, ProbeOutcome::Crashed]);
    assert_eq!(names.len(), 3);
    let outcomes: Vec<ProbeOutcome> = cut
        .more_continues
        .iter()
        .map(|round| round.report.outcome)
        .collect();
    assert_eq!(outcomes, [ProbeOutcome::Crashed]);
    let (cut, names) = played(3, &[loaded, ProbeOutcome::TimedOut]);
    assert_eq!(names.len(), 2);
    assert!(cut.more_continues.is_empty());
}

#[test]
fn a_test_without_more_continues_or_long_play_keeps_its_json() {
    let dir = Path::new("list-test");
    let world = WorldReport {
        new_game: round_report(dir, ProbeOutcome::Loaded),
        continue_game: Some(round_report(dir, ProbeOutcome::Loaded)),
        more_continues: Vec::new(),
    };
    let json = serde_json::to_value(&world).unwrap();
    let keys: Vec<&String> = json.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["continue_game", "new_game"]);
    assert!(json["new_game"].get("peak_memory_mb").is_none());

    let mut long = round_report(dir, ProbeOutcome::Loaded);
    long.peak_memory_mb = Some(5321.4);
    let world = WorldReport {
        more_continues: vec![long],
        ..world
    };
    let json = serde_json::to_value(&world).unwrap();
    assert_eq!(json["more_continues"][0]["peak_memory_mb"], 5321.4);
}

#[test]
fn a_round_s_json_is_the_list_test_s_report_plus_the_seconds_played() {
    let round = round_report(Path::new("list-test"), ProbeOutcome::Loaded);
    let mut expected = serde_json::to_value(&round.report).unwrap();
    expected["played_seconds"] = 20.into();
    assert_eq!(serde_json::to_value(&round).unwrap(), expected);
}

#[test]
fn each_round_keeps_its_log_before_the_next_one_writes_its_own() {
    let dir = sandbox("world-logs");
    fs::write(dir.join("console.txt"), "first run").unwrap();
    let report = round_report(&dir, ProbeOutcome::Loaded).report;
    let kept = keep_log(report, &dir, "new_game");
    let log = dir.join("new_game-console.txt");
    assert_eq!(kept.log, Some(log.display().to_string()));
    assert_eq!(fs::read_to_string(log).unwrap(), "first run");
    assert!(!dir.join("console.txt").exists());

    // A log outside the folder is the game's own: it stays, and the folder
    // keeps a copy, as the game moves it aside on its next start.
    let own = dir.join("Player.log");
    fs::write(&own, "the game's").unwrap();
    let folder = dir.join("list-test");
    fs::create_dir_all(&folder).unwrap();
    let mut report = round_report(&dir, ProbeOutcome::Loaded).report;
    report.log = Some(own.display().to_string());
    let kept = keep_log(report, &folder, "new_game");
    let copy = folder.join("new_game-Player.log");
    assert_eq!(kept.log, Some(copy.display().to_string()));
    assert_eq!(fs::read_to_string(copy).unwrap(), "the game's");
    assert_eq!(fs::read_to_string(own).unwrap(), "the game's");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_window_is_clicked_only_from_asking_for_the_game_until_the_player_is_in_it() {
    let base = sandbox("world-click");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let world = Zomboid.world_probe().unwrap();
    let dir = base.join("list-test");
    let notes = dir.join("mod_storage/oxiagentbridge");
    fs::create_dir_all(&notes).unwrap();
    let note = |name: &str| {
        fs::write(notes.join(format!("oxi_agent_bridge_{name}.txt")), "x").unwrap();
    };
    let watch = |round| RunLog {
        round: Some(round),
        ..RunLog::new(&game, &dir, &round.probe)
    };
    let first = watch(&world.new_game);
    assert!(!first.waits_for_a_click(), "still loading the mods");
    assert_eq!(first.played_seconds(), None);
    note("new_asked");
    assert!(first.waits_for_a_click());
    note("new_entered");
    assert!(!first.waits_for_a_click(), "the player is in the world");
    assert_eq!(outcome(&first, Waited::Exited), ProbeOutcome::Closed);
    note("new_ready");
    assert_eq!(outcome(&first, Waited::Exited), ProbeOutcome::Loaded);
    let entered = SystemTime::now();
    let written = |name: &str, at: SystemTime| {
        let file = notes.join(format!("oxi_agent_bridge_{name}.txt"));
        let file = fs::File::options().write(true).open(file).unwrap();
        file.set_modified(at).unwrap();
    };
    written("new_entered", entered);
    written("new_ready", entered + Duration::from_secs(20));
    assert_eq!(first.played_seconds(), Some(20));
    // It left the note and then hung instead of saving and closing.
    assert_eq!(outcome(&first, Waited::TimedOut), ProbeOutcome::TimedOut);

    // The first round's notes say nothing about the second one.
    let second = watch(&world.continue_game);
    assert!(!second.waits_for_a_click());
    assert_eq!(outcome(&second, Waited::Exited), ProbeOutcome::Closed);
    note("continue_asked");
    assert!(second.waits_for_a_click());

    // The menu's test never clicks.
    let probe = Zomboid.list_probe().unwrap();
    assert!(!RunLog::new(&game, &dir, &probe).waits_for_a_click());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_test_inside_a_game_sets_its_options_and_keeps_the_user_s_others() {
    let dir = sandbox("world-options");
    let file = dir.join("options.ini");
    let world = Zomboid.world_probe().unwrap();
    let options = &world.options[0];
    assert_eq!(options.file, Path::new("options.ini"));
    fs::write(
        &file,
        "version=8\r\nfocusloss=true\r\nfullScreen=true\r\nlanguage=ES\r\n",
    )
    .unwrap();
    set_options(&file, options.values).unwrap();
    let expected = "focusloss=false\nfullScreen=false\nborderless=false\nwidth=1280\nheight=720\n";
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        format!("version=8\nlanguage=ES\n{expected}")
    );
    // The user never ran the game.
    fs::remove_file(&file).unwrap();
    set_options(&file, options.values).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), expected);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_test_inside_a_game_gets_the_world_probe_and_only_games_that_have_one() {
    let base = sandbox("world-prepare");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let zomboid = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let world = Zomboid.world_probe().unwrap();
    let dir = base.join("list-test");
    let ids = ["TestLocal".to_string()];
    let place = place(&zomboid, &dir, &world.new_game.probe, &ids).unwrap();
    let lua = dir.join("mods/OxiAgentBridge/42/media/lua/client");
    assert!(lua.join("OxiAgentBridgeWorld.lua").is_file());
    assert!(!lua.join("OxiAgentBridge.lua").exists(), "it would quit");
    assert_eq!(
        Zomboid.read_active(&place.paths).unwrap().unwrap(),
        ["TestLocal", "OxiAgentBridge"]
    );

    let bannerlord = ProbeGame {
        adapter: &Bannerlord,
        ..zomboid
    };
    let other = base.join("other");
    let request = WorldRequest::default();
    let result = run_world(&bannerlord, &other, &[], &request, Duration::from_secs(1));
    assert!(matches!(result, Err(CommandError::Unavailable(_))));
    assert!(!other.exists());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn only_zomboid_plays_longer_or_continues_more_and_up_to_its_rounds() {
    let base = sandbox("world-long");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let zomboid = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let dir = base.join("list-test");
    let refused = |game: &ProbeGame, request: WorldRequest| match run_world(
        game,
        &dir,
        &[],
        &request,
        Duration::from_secs(1),
    ) {
        Err(CommandError::Unavailable(why)) => why,
        other => panic!("{other:?}"),
    };
    let minutes = || WorldRequest {
        minutes: Some(15),
        ..WorldRequest::default()
    };
    let continues = |times| WorldRequest {
        continues: Some(times),
        ..WorldRequest::default()
    };
    let debug = || WorldRequest {
        debug: true,
        ..WorldRequest::default()
    };
    let stress = || WorldRequest {
        minutes: Some(5),
        debug: true,
        stress: true,
        ..WorldRequest::default()
    };
    let rimworld = ProbeGame {
        adapter: &oxisort_rimworld::RimWorld,
        ..zomboid
    };
    let bannerlord = ProbeGame {
        adapter: &Bannerlord,
        ..zomboid
    };
    for game in [&rimworld, &bannerlord] {
        for request in [minutes(), continues(1), continues(2), debug(), stress()] {
            let why = refused(game, request);
            assert!(why.contains("only Project Zomboid"), "{why}");
            assert!(why.contains(game.adapter.display_name()), "{why}");
        }
    }
    let why = refused(&zomboid, continues(11));
    assert!(why.contains("at most 10 times"), "{why}");
    // Without god mode the player dies, and without minutes the phases don't fit.
    for request in [
        WorldRequest {
            debug: false,
            ..stress()
        },
        WorldRequest {
            minutes: None,
            ..stress()
        },
    ] {
        let why = refused(&zomboid, request);
        assert!(why.contains("only in debug mode"), "{why}");
    }
    assert!(
        !dir.exists(),
        "nothing is prepared for a test that can't run"
    );
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn only_a_test_that_asks_starts_zomboid_in_debug_mode() {
    let world = Zomboid.world_probe().unwrap();
    let debug = WorldRequest {
        debug: true,
        ..WorldRequest::default()
    };
    assert_eq!(asked_args(&world, &debug), ["-debug"]);
    assert!(asked_args(&world, &WorldRequest::default()).is_empty());
}

#[test]
fn the_minutes_go_where_the_probe_mod_reads_them_and_only_when_asked() {
    let dir = sandbox("world-minutes");
    let world = Zomboid.world_probe().unwrap();
    let files = &world.long_play.as_ref().unwrap().minutes_file;
    write_minutes(&dir, &world, None).unwrap();
    assert!(files.iter().all(|file| !dir.join(file).exists()));
    write_minutes(&dir, &world, Some(15)).unwrap();
    for file in files {
        assert_eq!(fs::read_to_string(dir.join(file)).unwrap(), "15");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_stress_file_goes_where_the_probe_mod_reads_it_and_only_when_asked() {
    let dir = sandbox("world-stress");
    let world = Zomboid.world_probe().unwrap();
    let files = &world.long_play.as_ref().unwrap().stress_file;
    write_stress(&dir, &world, false).unwrap();
    assert!(files.iter().all(|file| !dir.join(file).exists()));
    write_stress(&dir, &world, true).unwrap();
    assert!(files.iter().all(|file| dir.join(file).is_file()));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_report_names_the_mods_whose_code_was_not_approved() {
    let base = sandbox("not-approved");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let line = |why: &str, id: &str| {
        format!(
            "LOG  : General      f:0> [ZB] [?] Blocking Java mod by {why}: {id} (C:\\mods\\{id}.jar)\n"
        )
    };
    let log = line("policy=deny-new", "TestNew")
        + &line("policy=deny-new", "TestNew")
        + &line("stored denial", "Test Refused");
    fs::write(base.join("console.txt"), log).unwrap();
    let probe = Zomboid.list_probe().unwrap();
    let report = report(&game, &probe, &[], ran(&base, ProbeOutcome::Loaded, 40));
    assert_eq!(report.not_approved, ["TestNew", "Test Refused"]);
    assert!(report.skipped.is_empty());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn code_the_game_trusts_is_skipped_not_unapproved() {
    let base = sandbox("skipped-code");
    let (settings, paths, mods) = zomboid_fixture(&base);
    // Runs the code of every active mod without asking.
    let game = ProbeGame {
        adapter: &crate::test_support::ExampleGame,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let line = |id: &str| {
        format!(
            "LOG  : General      f:0> [ZB] [?] Blocking Java mod by policy=deny-new: {id} (C:\\mods\\{id}.jar)\n"
        )
    };
    fs::write(
        base.join("console.log"),
        line("TestNew") + &line("TestLocal"),
    )
    .unwrap();
    let probe = Zomboid.list_probe().unwrap();
    let ran = Ran {
        log: Some(base.join("console.log")),
        ..ran(&base, ProbeOutcome::Loaded, 40)
    };
    let report = report(&game, &probe, &["TestLocal".into()], ran);
    assert_eq!(report.not_approved, ["TestNew"]);
    assert_eq!(report.skipped, ["TestLocal"]);
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_test_s_variable_goes_before_the_user_s_own_value() {
    assert_eq!(before("-a".into(), None), "-a");
    assert_eq!(before("-a".into(), Some(String::new())), "-a");
    assert_eq!(before("-a".into(), Some("-Xmx4g".into())), "-a -Xmx4g");
}

/// Agent Bridge's replies to the steps of a new game, as it gave them on
/// RimWorld 1.7.5041 with Agent Bridge 1.1.12.
const BRIDGE_QUICKTEST: &str = r#"{"ok":true,"result":{"map":0}}"#;
const BRIDGE_TICKED: &str = r#"{"ok":true,"result":{"tick":2828,"ran":2500}}"#;
const BRIDGE_SAVED: &str = r#"{"ok":true,"result":{"saved":"OxisortTest"}}"#;
const BRIDGE_QUIT: &str = r#"{"ok":true,"result":"quitting"}"#;
const BRIDGE_TICK_CUT: &str =
    r#"{"ok":true,"result":{"tick":1528,"ran":1200,"stop":"blocked-by-window"}}"#;

/// The command `request` sends.
fn command(request: &str) -> String {
    let request: serde_json::Value = serde_json::from_str(request).unwrap();
    request["cmd"].as_str().unwrap().to_string()
}

#[test]
fn a_round_s_steps_go_in_turn_until_one_does_not_go_through() {
    let world = oxisort_rimworld::RimWorld.world_probe().unwrap();
    let play_with = |replies: &[(&str, Option<&str>)]| {
        let asked = std::cell::RefCell::new(Vec::new());
        let played = play(&world.new_game.steps, |step| {
            let name = command(step.request);
            asked.borrow_mut().push(name.clone());
            let reply = replies.iter().find(|(cmd, _)| *cmd == name)?.1;
            reply.map(str::to_string)
        });
        (played, asked.into_inner())
    };
    let done = [
        ("quicktest", Some(BRIDGE_QUICKTEST)),
        ("tick", Some(BRIDGE_TICKED)),
        ("save", Some(BRIDGE_SAVED)),
        ("quit", Some(BRIDGE_QUIT)),
    ];
    let (played, asked) = play_with(&done);
    assert_eq!(asked, ["quicktest", "tick", "save", "quit"]);
    assert_eq!(played.failed, None);
    assert!(played.time.is_some(), "the colony was entered");

    let cut = [done[0], ("tick", Some(BRIDGE_TICK_CUT))];
    let (played, asked) = play_with(&cut);
    assert_eq!(asked, ["quicktest", "tick"], "nothing is saved after it");
    let failed = played.failed.unwrap();
    assert_eq!(command(&failed.request), "tick");
    assert_eq!(failed.reply.as_deref(), Some(BRIDGE_TICK_CUT));
    assert!(played.time.is_some());

    // No colony: the game never got into the world.
    let stuck = r#"{"ok":true,"result":{"started":false,"stuck":"Page_SelectStoryteller"}}"#;
    let (played, _) = play_with(&[("quicktest", Some(stuck))]);
    assert_eq!(played.failed.unwrap().reply.as_deref(), Some(stuck));
    assert_eq!(played.time, None);
    let (played, _) = play_with(&[("quicktest", None)]);
    assert_eq!(played.failed.unwrap().reply, None, "no answer in time");
}

#[test]
fn each_step_takes_agent_bridge_s_replies_as_it_gives_them() {
    let world = oxisort_rimworld::RimWorld.world_probe().unwrap();
    let steps = [&world.new_game.steps[..], &world.continue_game.steps[..]].concat();
    let step = |name: &str| {
        let found = steps.iter().find(|step| command(step.request) == name);
        found.unwrap().clone()
    };
    let went_through = |name: &str, reply: &str| {
        let step = step(name);
        says(reply, step.done, step.failed)
    };
    let loaded = r#"{"ok":true,"result":{"loaded":"OxisortTest","tick":2828}}"#;
    for (name, reply) in [
        ("quicktest", BRIDGE_QUICKTEST),
        ("tick", BRIDGE_TICKED),
        ("save", BRIDGE_SAVED),
        ("load", loaded),
        ("quit", BRIDGE_QUIT),
    ] {
        assert!(went_through(name, reply), "{reply}");
    }
    for (name, reply) in [
        ("quicktest", r#"{"ok":false,"error":"dev mode is off"}"#),
        ("tick", BRIDGE_TICK_CUT),
        (
            "tick",
            r#"{"ok":true,"result":{"tick":2828,"ran":2500,"stop":"paused-externally"}}"#,
        ),
        ("tick", r#"{"ok":true,"result":{"tick":25001,"ran":25000}}"#),
        (
            "load",
            r#"{"ok":true,"result":{"done":false,"blocked":"mod-mismatch"}}"#,
        ),
    ] {
        assert!(!went_through(name, reply), "{reply}");
    }
}

#[test]
fn a_rimworld_round_asks_for_its_steps_once_the_menu_is_up() {
    let base = sandbox("rimworld-steps");
    let (paths, mods) = rimworld_fixture(&base, true);
    let settings = GameSettings::default();
    let rimworld = oxisort_rimworld::RimWorld;
    let game = ProbeGame {
        adapter: &rimworld,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let world = rimworld.world_probe().unwrap();
    let dir = base.join("list-test");
    fs::create_dir_all(&dir).unwrap();
    let watch = || RunLog {
        round: Some(&world.new_game),
        ..RunLog::new(&game, &dir, &world.new_game.probe)
    };
    let served = |replies: Vec<&'static str>| {
        let port = bridge_server(replies);
        let text = format!(r#"{{"port":{port},"token":"secret"}}"#);
        fs::write(dir.join("agent-bridge.json"), text).unwrap();
    };
    let played = watch();
    let replies = [BRIDGE_QUICKTEST, BRIDGE_TICKED, BRIDGE_SAVED, BRIDGE_QUIT];
    served([&[BRIDGE_MENU, BRIDGE_MODS][..], &replies].concat());
    assert_eq!(played.seen(), Seen::Ready);
    assert_eq!(played.failed_step(), None);
    assert_eq!(played.played_seconds(), Some(0));
    assert_eq!(ending(&played, Waited::Ready), (ProbeOutcome::Loaded, None));

    // Ticks cut by a window: the game is closed, and the round failed at them.
    let cut = watch();
    served(vec![
        BRIDGE_MENU,
        BRIDGE_MODS,
        BRIDGE_QUICKTEST,
        BRIDGE_TICK_CUT,
    ]);
    assert_eq!(cut.seen(), Seen::Ready);
    let failed = cut.failed_step().unwrap();
    assert_eq!(command(&failed.request), "tick");
    assert_eq!(failed.reply.as_deref(), Some(BRIDGE_TICK_CUT));
    assert_eq!(ending(&cut, Waited::Ready), (ProbeOutcome::Blocked, None));

    // The server went away before the colony was made.
    let gone = watch();
    served(vec![BRIDGE_MENU, BRIDGE_MODS]);
    assert_eq!(gone.seen(), Seen::Ready);
    assert_eq!(gone.failed_step().unwrap().reply, None);
    assert_eq!(gone.played_seconds(), None);
    assert_eq!(ending(&gone, Waited::Ready), (ProbeOutcome::TimedOut, None));
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_round_s_json_names_the_step_that_ended_it() {
    let mut round = round_report(Path::new("list-test"), ProbeOutcome::Blocked);
    round.failed_step = Some(FailedStep {
        request: r#"{"cmd":"tick"}"#.into(),
        reply: Some(BRIDGE_TICK_CUT.into()),
    });
    let json = serde_json::to_value(&round).unwrap();
    assert_eq!(json["failed_step"]["request"], r#"{"cmd":"tick"}"#);
    assert_eq!(json["failed_step"]["reply"], BRIDGE_TICK_CUT);
}

#[test]
fn a_test_inside_rimworld_turns_dev_mode_on_in_its_prefs_and_keeps_the_others() {
    let dir = sandbox("rimworld-prefs");
    let world = oxisort_rimworld::RimWorld.world_probe().unwrap();
    let file = dir.join("Config/Prefs.xml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    // As 1.7.5041 writes it: a BOM, two spaces, and an element written empty.
    let prefs = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<PrefsData>\n  \
        <volumeMaster>0.8</volumeMaster>\n  <pauseOnError />\n  <devMode>False</devMode>\n</PrefsData>";
    fs::write(&file, prefs).unwrap();
    set_all_options(&dir, &world.options).unwrap();
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<PrefsData>\n  \
        <volumeMaster>0.8</volumeMaster>\n  <pauseOnError>False</pauseOnError>\n  \
        <devMode>True</devMode>\n  <runInBackground>True</runInBackground>\n  <fullscreen>False</fullscreen>\n</PrefsData>"
    );
    // The user never ran the game.
    fs::remove_file(&file).unwrap();
    set_all_options(&dir, &world.options).unwrap();
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<PrefsData>\n  <devMode>True</devMode>\n  \
        <runInBackground>True</runInBackground>\n  <pauseOnError>False</pauseOnError>\n  <fullscreen>False</fullscreen>\n</PrefsData>\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn agent_bridge_s_settings_go_in_the_test_folder_named_after_its_folder() {
    let base = sandbox("rimworld-bridge-settings");
    let (paths, mods) = rimworld_fixture(&base, true);
    let settings = GameSettings {
        game_dir: Some(paths.game_dir.clone()),
        config_dir: paths.config_dir.clone(),
        ..GameSettings::default()
    };
    let game = ProbeGame {
        adapter: &oxisort_rimworld::RimWorld,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let world = oxisort_rimworld::RimWorld.world_probe().unwrap();
    let dir = base.join("list-test");
    let probe = &world.new_game.probe;
    place(&game, &dir, probe, &["test.mod".into()]).unwrap();
    let bridge = world.probe_mod_settings.as_ref();
    write_probe_mod_settings(&game, &dir, probe, bridge).unwrap();
    let written = dir.join("Config/Mod_AgentBridge_AgentBridgeMod.xml");
    assert!(
        fs::read_to_string(written)
            .unwrap()
            .contains("<telemetry>False</telemetry>")
    );
    let user = paths.config_dir.unwrap();
    assert!(!user.join("Mod_AgentBridge_AgentBridgeMod.xml").exists());
    fs::remove_dir_all(base).unwrap();
}
