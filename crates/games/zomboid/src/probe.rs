//! Oxi Agent Bridge, by BMarin2003 and contributed to Oxisort: the mod Oxisort
//! loads last to test a list. At the main menu every mod's client and shared
//! Lua has loaded, so it writes `oxi_agent_bridge_ready.txt` with
//! `getFileWriter` and closes the game. The game also logs to `console.txt`
//! in the data folder.
//!
//! To test the list inside a game, a second Lua file takes the first one's
//! place (see [`world_probe`]), and a third one next to it measures how fast
//! the game runs (see [`bench_probe`]).

use std::path::{Path, PathBuf};

use oxisort_core::bench::BenchProbe;
use oxisort_core::{
    ListProbe, LogPrompt, LongPlay, OptionsFormat, ProbeLog, ProbeMod, ProbeOptions, ProbeReady,
    ProbeWindows, WorldProbe, WorldRound,
};

const MOD_ID: &str = "OxiAgentBridge";
const MOD_INFO: &str = include_str!("../probe/mod.info");
const LUA: &str = include_str!("../probe/OxiAgentBridge.lua");
const WORLD_LUA: &str = include_str!("../probe/OxiAgentBridgeWorld.lua");
const BENCH_LUA: &str = include_str!("../probe/OxiAgentBridgeBench.lua");
const READY_FILE: &str = "oxi_agent_bridge_ready.txt";
/// Where Oxisort tells the world probe how many minutes each start plays.
const MINUTES_FILE: &str = "oxi_agent_bridge_minutes.txt";
/// Where Oxisort asks the world probe to stress the game.
const STRESS_FILE: &str = "oxi_agent_bridge_stress.txt";
/// The most times a test continues the game, each start with notes of its
/// own. Every start may take 10 minutes to load besides the minutes played,
/// so ten already hold the PC for hours.
const CONTINUES: usize = 10;

/// ZombieBuddy (the Java mod loader) asks to approve each new or updated mod
/// JAR before the mods load, in a window of its own or inside the game's
/// (2.3.4 on 42.22.2). The log says when it asks and when the answer is saved.
const ZOMBIE_BUDDY_APPROVAL: LogPrompt = LogPrompt {
    asked: r"^LOG\s*:\s*\w+\s+f:\d+>\s*Waiting for Java mods approval",
    answered: r"\[ZB\] Java mod approvals written to ",
    dialog: "ZombieBuddy — Java mod approval",
};

/// A mod whose JAR ZombieBuddy left out: not approved yet, with the policy of
/// [`crate::zombie_buddy::unattended`], or refused by the user (2.3.4), e.g.
/// `LOG  : General      f:0> [ZB] [?] Blocking Java mod by policy=deny-new: Viewpoint (C:\\…\\Viewpoint.jar)`.
const ZOMBIE_BUDDY_BLOCKED: &str =
    r"\[ZB\].*\bBlocking Java mod by (?:policy=deny-new|stored denial): (.+?) \(";

/// The probe mod with `scripts` (names and contents) as its only Lua files.
fn probe_mod(scripts: &[(&str, &'static str)]) -> ProbeMod {
    let root = Path::new("mods").join(MOD_ID);
    // ponytail: Build 41 reads the root copy, Build 42 the `42` one; only 42 is checked.
    let copy = |folder: PathBuf| {
        let lua = folder.join("media/lua/client");
        let scripts = scripts
            .iter()
            .map(move |(name, text)| (lua.join(name), *text));
        std::iter::once((folder.join("mod.info"), MOD_INFO)).chain(scripts)
    };
    ProbeMod {
        id: MOD_ID.into(),
        files: copy(root.clone()).chain(copy(root.join("42"))).collect(),
    }
}

/// Where a file the mod writes with `getFileWriter` ends up: in
/// `mod_storage/<lowercase mod id>` since 42.23.0, and in `Lua` before
/// (checked on 42.23.0 and 42.22.2).
fn note(name: &str) -> Vec<PathBuf> {
    vec![
        Path::new("mod_storage")
            .join(MOD_ID.to_lowercase())
            .join(name),
        Path::new("Lua").join(name),
    ]
}

/// The game's settings, in the data folder.
const OPTIONS_FILE: &str = "options.ini";

/// `focusloss` pauses a game whose window isn't in front, and a full-screen one
/// minimizes itself: either way its world stops (seen on 42.23.0).
const PLAY_UNATTENDED: &[(&str, &str)] = &[
    ("focusloss", "false"),
    ("fullScreen", "false"),
    ("borderless", "false"),
    ("width", "1280"),
    ("height", "720"),
];

/// Project Viewpoint (0.1.7.2) opens its setup in the first game of a data
/// folder and pauses that game again every frame until someone finishes it. The
/// edition is the newest setup finished: this one is past any it ships.
const VIEWPOINT_SET_UP: &[(&str, &str)] = &[
    ("onboarding.finished", "true"),
    ("onboarding.edition", "1000"),
];

/// What the game needs to keep playing with nobody at its window.
fn unattended_options() -> Vec<ProbeOptions> {
    vec![
        ProbeOptions {
            file: PathBuf::from(OPTIONS_FILE),
            format: OptionsFormat::Lines,
            values: PLAY_UNATTENDED,
        },
        ProbeOptions {
            file: PathBuf::from(crate::paths::VIEWPOINT_SETTINGS),
            format: OptionsFormat::Lines,
            values: VIEWPOINT_SET_UP,
        },
    ]
}

/// A start of the game whose notes are named after `name`.
fn round(name: &str, scripts: &[(&str, &'static str)]) -> WorldRound {
    WorldRound {
        probe: ListProbe {
            probe_mod: Some(probe_mod(scripts)),
            ready: ProbeReady::File(note(&format!("oxi_agent_bridge_{name}_ready.txt"))),
            ..list_probe()
        },
        asked: note(&format!("oxi_agent_bridge_{name}_asked.txt")),
        entered: note(&format!("oxi_agent_bridge_{name}_entered.txt")),
        // Its Lua plays by itself.
        steps: Vec::new(),
    }
}

/// Enters a new game and, on the next start, continues it (checked on 42.23.0).
/// Asked for minutes, it plays each start that long and the game may be
/// continued up to [`CONTINUES`] times, as `continue`, `continue2`…
/// In debug mode its Lua keeps the debugger from stopping the game at a Lua
/// error and gives the player god mode. Asked to stress the game, it goes
/// through hordes, storms, night, vehicles and travel instead of sleeping.
pub(crate) fn world_probe() -> WorldProbe {
    let scripts = [("OxiAgentBridgeWorld.lua", WORLD_LUA)];
    let more = (2..=CONTINUES).map(|number| round(&format!("continue{number}"), &scripts));
    WorldProbe {
        options: unattended_options(),
        probe_mod_settings: None,
        new_game: round("new", &scripts),
        continue_game: round("continue", &scripts),
        long_play: Some(LongPlay {
            minutes_file: note(MINUTES_FILE),
            stress_file: note(STRESS_FILE),
            more_continues: more.collect(),
        }),
        debug_args: vec!["-debug".into()],
    }
}

/// Enters a new game and measures it instead of only playing it (checked on
/// 42.23.0). The frame cap and VSync are lifted from Lua, as the game rewrites
/// `uncappedFPS=true` when it starts.
pub(crate) fn bench_probe() -> BenchProbe {
    let scripts = [
        ("OxiAgentBridgeWorld.lua", WORLD_LUA),
        ("OxiAgentBridgeBench.lua", BENCH_LUA),
    ];
    BenchProbe {
        options: unattended_options(),
        round: round("new", &scripts),
        settings_file: PathBuf::from(OPTIONS_FILE),
        fixed_options: &["frameRate", "uncappedFPS", "vsync"],
    }
}

pub(crate) fn list_probe() -> ListProbe {
    ListProbe {
        probe_mod: Some(probe_mod(&[("OxiAgentBridge.lua", LUA)])),
        ready: ProbeReady::File(note(READY_FILE)),
        log: ProbeLog::DataFile(PathBuf::from("console.txt")),
        crashed_pattern: None,
        windows: ProbeWindows::default(),
        log_prompt: Some(ZOMBIE_BUDDY_APPROVAL),
        // e.g. `LOG  : Mod          f:0> loading ProjectALifeNPCs` (checked on 42.22.2).
        loaded_pattern: Some(r"^LOG\s*:\s*Mod\s+f:\d+>\s*loading (.+?)\s*$"),
        // Java mods log it themselves, at any level (checked on 42.22.2), e.g.
        // `LOG  : General      f:0> [ViewpointHeadlightPlacement] Disabled after API error: …`
        // or `[TrueBallistics] ERROR True Ballistics disabled: a required game method is missing`.
        // "disabled" needs a ":", "after" or "are" so `debug probes disabled.`
        // doesn't count. 42.23.0 logs a Lua mod's print twice, once with its id
        // first: `[ProjectViewpointQOL]     [ProjectViewpointQOL] QOL features
        // are disabled. Update…`; the second label is skipped.
        disabled_patterns: &[concat!(
            r"^[a-z]+\s*:\s*\w+\s+f:\d+>\s*\[([^\]]+)\](?:\s*\[[^\]]*\])*\s*",
            r"(.*\b(?:disabled\b(?::|\s+after\b)|are\s+disabled\b).*?)\s*$"
        )],
        // Java mods that miss what they read from another mod, e.g. (42.23.0,
        // Viewpoint 0.1.7.2) `[ViewpointThrow][warn] 3D effects unavailable
        // (java.lang.NoSuchFieldException: torchCount)`, or that warn a part
        // is off: `[TrueWeathers][warn] vehicle glass: … rain on vehicle glass off`.
        limited_patterns: &[
            concat!(
                r"^[a-z]+\s*:\s*\w+\s+f:\d+>\s*\[([^\]]+)\](?:\s*\[[^\]]*\])*\s*",
                r"(.*\b(?:NoSuchFieldException|NoSuchMethodException|ClassNotFoundException)\b.*?)\s*$"
            ),
            r"^[a-z]+\s*:\s*\w+\s+f:\d+>\s*\[([^\]]+)\]\[warn\]\s*(.*\b(?:off|unavailable)\b.*?)\s*$",
        ],
        unapproved_pattern: Some(ZOMBIE_BUDDY_BLOCKED),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_mod_info;

    #[test]
    fn the_probe_mod_declares_its_id_and_writes_the_ready_file() {
        let probe = list_probe();
        let info = parse_mod_info(MOD_INFO).unwrap();
        assert_eq!(info.id, probe.probe_mod.unwrap().id);
        assert_eq!(info.author.as_deref(), Some("BMarin2003"));
        let ProbeReady::File(ready) = probe.ready else {
            panic!("the probe mod writes a file");
        };
        assert_eq!(
            ready,
            [
                PathBuf::from("mod_storage/oxiagentbridge/oxi_agent_bridge_ready.txt"),
                PathBuf::from("Lua/oxi_agent_bridge_ready.txt"),
            ]
        );
        assert!(LUA.contains(READY_FILE));
        assert!(LUA.contains("getCore():quitToDesktop()"));
    }

    #[test]
    fn the_world_probe_swaps_the_lua_and_keeps_each_round_s_notes_apart() {
        let world = world_probe();
        let long = world.long_play.as_ref().unwrap();
        let mut rounds = vec![
            ("new".to_string(), &world.new_game),
            ("continue".to_string(), &world.continue_game),
        ];
        let more = long.more_continues.iter().enumerate();
        rounds.extend(more.map(|(index, round)| (format!("continue{}", index + 2), round)));
        assert_eq!(rounds.len(), 1 + CONTINUES);
        // The Lua takes the name after the last round whose notes say it finished.
        assert!(WORLD_LUA.contains(r#"round = "continue" .. number"#));
        for (name, round) in rounds {
            let ProbeReady::File(ready) = &round.probe.ready else {
                panic!("the probe mod writes a file");
            };
            let notes = [
                ("asked", &round.asked),
                ("entered", &round.entered),
                ("ready", ready),
            ];
            for (moment, files) in notes {
                let file = format!("oxi_agent_bridge_{name}_{moment}.txt");
                let expected = [
                    Path::new("mod_storage/oxiagentbridge").join(&file),
                    Path::new("Lua").join(&file),
                ];
                assert_eq!(files[..], expected);
                assert!(WORLD_LUA.contains(&format!("note(\"{moment}\"")));
            }
            assert_eq!(round.probe.log_prompt, Some(ZOMBIE_BUDDY_APPROVAL));
            let files = &round.probe.probe_mod.as_ref().unwrap().files;
            assert!(files.iter().all(|(_, text)| *text != LUA));
        }
        assert!(WORLD_LUA.contains("BMarin2003"));
        // It reads the minutes where its notes go.
        assert_eq!(
            long.minutes_file,
            [
                PathBuf::from("mod_storage/oxiagentbridge/oxi_agent_bridge_minutes.txt"),
                PathBuf::from("Lua/oxi_agent_bridge_minutes.txt"),
            ]
        );
        assert!(WORLD_LUA.contains(MINUTES_FILE));
        assert_eq!(
            long.stress_file,
            [
                PathBuf::from("mod_storage/oxiagentbridge/oxi_agent_bridge_stress.txt"),
                PathBuf::from("Lua/oxi_agent_bridge_stress.txt"),
            ]
        );
        assert!(WORLD_LUA.contains(STRESS_FILE));
        // Nobody closes Viewpoint's first-run setup, which pauses the game.
        let viewpoint = &world.options[1];
        assert_eq!(viewpoint.file, Path::new("viewpoint-live.properties"));
        assert!(viewpoint.values.contains(&("onboarding.finished", "true")));
    }

    #[test]
    fn the_bench_probe_measures_the_new_game_of_the_world_probe() {
        let bench = bench_probe();
        let world = world_probe();
        assert_eq!(bench.options, world.options);
        assert_eq!(bench.round.probe.ready, world.new_game.probe.ready);
        let files = &bench.round.probe.probe_mod.as_ref().unwrap().files;
        for folder in ["mods/OxiAgentBridge", "mods/OxiAgentBridge/42"] {
            let lua = Path::new(folder).join("media/lua/client");
            let texts = ["OxiAgentBridgeWorld.lua", "OxiAgentBridgeBench.lua"]
                .map(|name| files.iter().find(|(path, _)| *path == lua.join(name)));
            assert_eq!(texts.map(|found| found.unwrap().1), [WORLD_LUA, BENCH_LUA]);
        }
        for hook in [
            "OxiAgentBridgeBench.prepare()",
            "OxiAgentBridgeBench.measure(",
        ] {
            assert!(WORLD_LUA.contains(hook) && BENCH_LUA.contains(hook));
        }
        // Alone, the world probe only plays.
        let files = &world.new_game.probe.probe_mod.as_ref().unwrap().files;
        assert!(files.iter().all(|(_, text)| *text != BENCH_LUA));
    }
}
