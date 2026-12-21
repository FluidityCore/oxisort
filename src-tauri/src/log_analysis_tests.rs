use super::*;
use oxisort_core::{GameAdapter, LogRules};
use oxisort_rimworld::RimWorld;

const LOG: &str = "RimWorld 1.6.4633 rev1261
Loading mods
[Harmony] Patching
Could not resolve cross-reference: No Verse.ThingDef named Gun_Test found
Exception in Verse.ThingDef CombatExtended.Patch: System.NullReferenceException
  at CombatExtended.Patch.Apply () [0x00010] in <abc123def456>:0
  at Verse.LoadedModManager.LoadAllActiveMods ()
Warning: Mod Test Mod A uses the wrong folder
Could not resolve cross-reference: No Verse.ThingDef named Gun_Test found
[Oxisort patches (default)] Patch operation Verse.PatchOperationReplace(Defs/ThingDef) failed
";

fn rules() -> LogRules {
    RimWorld.log_rules()
}

fn mods() -> Vec<LogMod> {
    [
        ("ceteam.combatextended", "Combat Extended"),
        ("test.mod.a", "Test Mod A"),
        ("brrainz.harmony", "Harmony"),
    ]
    .map(|(id, name)| LogMod {
        id: id.into(),
        name: name.into(),
        path: PathBuf::new(),
    })
    .into()
}

fn parsed() -> Vec<Entry> {
    entries(LOG, 1, &Matcher::new(&rules(), &mods()))
}

#[test]
fn lines_are_classified_and_traces_join_their_error() {
    let entries = parsed();
    let exception = entries.iter().find(|entry| entry.exception).unwrap();
    assert_eq!(exception.line, 5);
    assert_eq!(exception.trace.len(), 2);
    assert_eq!(exception.level, Level::Error);
    let warning = entries
        .iter()
        .find(|entry| entry.level == Level::Warning)
        .unwrap();
    assert_eq!(warning.line, 8);
    assert!(
        entries
            .iter()
            .any(|entry| entry.known_issues == ["cross_reference"])
    );
    assert!(
        entries
            .iter()
            .any(|entry| entry.known_issues == ["patch_failed"])
    );
}

#[test]
fn entries_name_the_mods_they_mention_and_their_label() {
    let entries = parsed();
    assert_eq!(entries[2].mods, ["brrainz.harmony"]);
    assert_eq!(entries[4].mods, ["ceteam.combatextended"]);
    let warning = entries
        .iter()
        .find(|entry| entry.level == Level::Warning)
        .unwrap();
    assert_eq!(warning.mods, ["test.mod.a"]);
    assert_eq!(
        entries.last().unwrap().mods,
        ["label:oxisort patches (default)"]
    );
}

#[test]
fn entries_name_the_mod_whose_folder_they_mention() {
    let mods = [
        LogMod {
            id: "test.mod.workshop".into(),
            name: "Workshop Mod".into(),
            path: "D:/Steam/workshop/content/1/1000000001".into(),
        },
        LogMod {
            id: "test.mod.a".into(),
            name: "Test Mod A".into(),
            path: r"D:\Games\Mods\TestModA\".into(),
        },
    ];
    let log = r"Error: D:\STEAM\workshop\content\1\1000000001\Assets.zip could not be opened
Error: could not read d:/games/mods/testmoda
Error: D:/Steam/workshop/content/1/10000000012/Assets.zip is not this mod
";
    let entries = entries(log, 1, &Matcher::new(&rules(), &mods));
    let named: Vec<&[String]> = entries.iter().map(|entry| entry.mods.as_slice()).collect();
    assert_eq!(
        named,
        [
            &["test.mod.workshop".to_string()][..],
            &["test.mod.a".to_string()],
            &[]
        ]
    );
}

/// `rgl_log` lines (game v1.4.8) that name a module by its folder from the
/// executable's folder or the game's, with fake folders.
const BANNERLORD_FOLDERS_LOG: &str = r"[21:25:55.224] Couldn't find .dll: ..\..\Modules\TestFolder\bin\Win64_Shipping_Client\Test.dll
[21:25:55.264] opening ..\..\Modules\testfolder/ModuleData/test_data.xml
[20:51:57.414] Loading xml file: $BASE/Modules/TestFolder/SubModule.xml.
[21:25:55.265] opening ..\..\Modules\TestFolder2/ModuleData/test_data.xml
[21:25:55.266] Error: Modules\TestFolder\test.xml is missing
";

#[test]
fn bannerlord_relative_module_paths_name_the_module_in_that_folder() {
    let adapter = oxisort_bannerlord::Bannerlord;
    let mods = [
        LogMod {
            id: "test.module".into(),
            name: "Test Module".into(),
            path: r"D:\Steam\steamapps\common\Mount & Blade II Bannerlord\Modules\TestFolder"
                .into(),
        },
        LogMod {
            id: "test.workshop".into(),
            name: "Workshop Module".into(),
            path: "D:/Steam/steamapps/workshop/content/261550/1000000001".into(),
        },
    ];
    let plain = Matcher::new(&adapter.log_rules(), &mods);
    let unnamed = entries(BANNERLORD_FOLDERS_LOG, 1, &plain);
    assert!(unnamed.iter().all(|entry| entry.mods.is_empty()));
    let matcher = plain.with_mod_folders(adapter.log_mod_folders());
    let found = entries(BANNERLORD_FOLDERS_LOG, 1, &matcher);
    let named: Vec<&[String]> = found.iter().map(|entry| entry.mods.as_slice()).collect();
    let module = ["test.module".to_string()];
    assert_eq!(named, [&module[..], &module, &module, &[], &[]]);
}

#[test]
fn repeated_messages_are_grouped_and_known_problems_count_whatever_their_wording() {
    let problems = problems(&parsed());
    assert_eq!(problems[0].level, Level::Error);
    let repeated = problems.iter().find(|problem| problem.count == 2).unwrap();
    assert_eq!(repeated.lines, [4, 9]);
    assert_eq!(repeated.known_issues, ["cross_reference"]);
    assert!(
        problems
            .iter()
            .any(|problem| problem.known_issues == ["patch_failed"])
    );
}

#[test]
fn a_mod_named_inside_a_longer_mod_name_is_not_blamed_for_its_lines() {
    let mods = [
        ("TestViewpoint", "Test Viewpoint"),
        (
            "TestViewpointConstruction",
            "Test Viewpoint: Visible Construction",
        ),
    ]
    .map(|(id, name)| LogMod {
        id: id.into(),
        name: name.into(),
        path: PathBuf::new(),
    });
    let log = "ERROR: Lua((MOD:Test Viewpoint: Visible Construction)).install> Exception thrown
ERROR: Test Viewpoint failed after Test Viewpoint: Visible Construction
";
    let entries = entries(log, 1, &Matcher::new(&rules(), &mods));
    assert_eq!(entries[0].mods, ["TestViewpointConstruction"]);
    assert_eq!(
        entries[1].mods,
        ["TestViewpoint", "TestViewpointConstruction"]
    );
}

#[test]
fn kinds_are_counted_and_filtered() {
    let entries = parsed();
    let counts = counts(&entries);
    assert_eq!(counts["exception"], 1);
    assert_eq!(counts["warning"], 1);
    assert!(
        entries
            .iter()
            .filter(|entry| is_kind(entry, Kind::Exception))
            .count()
            == 1
    );
}

#[test]
fn clocks_and_addresses_do_not_split_a_repeated_message() {
    assert_eq!(
        normalize("[12:00:01] Error at 0x1f"),
        normalize("[13:45:59] Error at 0xa0")
    );
    assert_ne!(normalize("Error in mod A"), normalize("Error in mod B"));
}

/// Lines shaped like build 42.21's `console.txt`, with fake mod names.
const ZOMBOID_LOG: &str = r#"LOG  : General      f:0> 1793346069913 loading world
WARN : Lua          f:0 at Lua((MOD:Test Mod A)).test.lua> require("TestLib") failed
ERROR: General      f:0 at LuaManager.getFunctionObject > no such function "Test.OnCreate".
LOG  : General      f:0> ERROR: template "TestTrunk" not found B
ERROR: Lua          f:0 at Lua(Vanilla).test > ERROR: test zone missing properties
"#;

#[test]
fn zomboid_rules_flag_mod_lines_and_known_issues() {
    let rules = oxisort_zomboid::Zomboid.log_rules();
    let mods = [LogMod {
        id: "TestModA".into(),
        name: "Test Mod A".into(),
        path: PathBuf::new(),
    }];
    let entries = entries(ZOMBOID_LOG, 1, &Matcher::new(&rules, &mods));
    let known: Vec<(u64, &str)> = entries
        .iter()
        .flat_map(|entry| {
            entry
                .known_issues
                .iter()
                .map(|id| (entry.line, id.as_str()))
        })
        .collect();
    assert_eq!(
        known,
        [
            (2, "lua_require_failed"),
            (3, "missing_script"),
            (4, "missing_script")
        ]
    );
    let flagged: Vec<u64> = entries
        .iter()
        .filter(|entry| entry.mod_problem)
        .map(|entry| entry.line)
        .collect();
    assert_eq!(flagged, [2, 5]);
    assert_eq!(entries[1].mods, ["TestModA"]);
    let levels: Vec<Level> = entries.iter().map(|entry| entry.level).collect();
    assert_eq!(
        levels,
        [
            Level::Info,
            Level::Warning,
            Level::Error,
            Level::Info,
            Level::Error
        ]
    );
}

#[test]
fn bannerlord_rules_flag_data_conflicts_and_missing_references() {
    let rules = oxisort_bannerlord::Bannerlord.log_rules();
    let log = "[12:00:00.000] Error: There is a duplicate key sequence 'test_piece' for the 'CraftingPiece_unique_attribute' key
[12:00:01.000] Unable to find item to add dependency(depender test_dress)
[12:00:02.000] Unable to find particle system with name test_fire
";
    let entries = entries(log, 1, &Matcher::new(&rules, &[]));
    let known: Vec<(u64, &str)> = entries
        .iter()
        .flat_map(|entry| {
            entry
                .known_issues
                .iter()
                .map(|id| (entry.line, id.as_str()))
        })
        .collect();
    assert_eq!(known, [(1, "duplicate_def"), (2, "cross_reference")]);
    assert!(!entries[2].mod_problem);
}
