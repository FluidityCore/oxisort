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

/// Lines shaped like build 42.22's `Logs/<date>_DebugLog.txt`: `console.txt`'s, each after its time.
const ZOMBOID_DEBUG_LOG: &str = r#"[18-11-26 09:20:01.000] LOG  : General      f:0> loading world
[18-11-26 09:20:02.000] WARN : Lua          f:0 at Lua((MOD:Test Mod A)).test.lua> require("TestLib") failed
[18-11-26 09:20:03.000] ERROR: Lua          f:0 at Lua(Vanilla).test > ERROR: test zone missing properties
"#;

#[test]
fn zomboid_rules_read_the_level_after_an_archived_log_s_time() {
    let rules = oxisort_zomboid::Zomboid.log_rules();
    let entries = entries(ZOMBOID_DEBUG_LOG, 1, &Matcher::new(&rules, &[]));
    let levels: Vec<Level> = entries.iter().map(|entry| entry.level).collect();
    assert_eq!(levels, [Level::Info, Level::Warning, Level::Error]);
    let flagged: Vec<u64> = entries
        .iter()
        .filter(|entry| entry.mod_problem)
        .map(|entry| entry.line)
        .collect();
    assert_eq!(flagged, [2, 3]);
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

/// Lines shaped like Bannerlord's `Configs/ModLogs/*.txt`, with fake sources and messages:
/// an `[ERR]` line can be empty, its exception following at `[INF]`.
const BANNERLORD_MOD_LOG: &str = r#"[2026-11-17T20:37:41.7774270-05:00] [Test.Library.SubModule] [INF]: Loading implementations...
[2026-11-17T20:37:57.8768972-05:00] [Test.Library.SubModule] [ERR]: test implementation failed
[2026-11-17T20:37:59.9402052-05:00] [Test.Library.Trace] [ERR]:
[2026-11-17T20:37:59.9402052-05:00] [Test.Library.Trace] [INF]: System.NotSupportedException: test member
   at Test.Library.Loader.Load()
[2026-11-17T20:37:58.2056178-05:00] [Test.Library.SubModule] [WRN]: test prefab replaced
[2026-11-17T20:37:58.2299825-05:00] [Test.Library.SubModule] [DBG]: test patch applied
"#;

#[test]
fn bannerlord_rules_read_the_level_mod_logs_tag_each_line_with() {
    let rules = oxisort_bannerlord::Bannerlord.log_rules();
    let matcher = Matcher::new(&rules, &[]);
    let mod_log = entries(BANNERLORD_MOD_LOG, 1, &matcher);
    let levels: Vec<(u64, Level)> = mod_log
        .iter()
        .map(|entry| (entry.line, entry.level))
        .collect();
    assert_eq!(
        levels,
        [
            (1, Level::Info),
            (2, Level::Error),
            (3, Level::Error),
            (4, Level::Error),
            (6, Level::Warning),
            (7, Level::Info)
        ]
    );
    assert_eq!(mod_log[3].trace, ["   at Test.Library.Loader.Load()"]);
    // The date and time each line starts with isn't a mod's `[Label]`.
    assert!(mod_log.iter().all(|entry| entry.mods.is_empty()));
    // `rgl_log` lines keep the generic words.
    let rgl = entries(
        "[12:00:00.000] Error: test\n[12:00:01.000] Warning: test\n",
        1,
        &matcher,
    );
    let rgl_levels: Vec<Level> = rgl.iter().map(|entry| entry.level).collect();
    assert_eq!(rgl_levels, [Level::Error, Level::Warning]);
}
