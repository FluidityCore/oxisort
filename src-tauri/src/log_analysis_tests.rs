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

// RimWorld 1.7 (Waylith, 1.7.5028) puts a level on each line and a stack
// trace under every message, `INFO` included.
const WAYLITH_LOG: &str = "2026-12-08 12:16:32.177  INFO [Verse] [LunarFramework v1.2.2] Processed 17 Harmony patches in 125 ms.
    at Verse.Log.Message(String text) [0x19]
    at LunarFramework.Logging.IngameLogContext.Log(LogLevel level, String message, Exception exception) [0xE1]
2026-12-08 12:17:06.395  WARN [Verse] Translation data for language Latin American Spanish has 73 errors. Generate translation report for more info.
2026-12-04 16:10:30.100 ERROR [Verse] Could not resolve cross-reference to Verse.ThingDef named TestThing
    at Verse.Log.Error(String text) [0x1C]
";

#[test]
fn rimworld_1_7_lines_take_the_level_the_game_gives_them() {
    let entries = entries(WAYLITH_LOG, 1, &Matcher::new(&rules(), &mods()));
    let levels: Vec<(u64, Level)> = entries
        .iter()
        .map(|entry| (entry.line, entry.level))
        .collect();
    assert_eq!(
        levels,
        [
            (1, Level::Info),
            (2, Level::Info),
            (3, Level::Info),
            (4, Level::Warning),
            (5, Level::Error)
        ]
    );
    assert_eq!(entries[4].trace.len(), 1);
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
