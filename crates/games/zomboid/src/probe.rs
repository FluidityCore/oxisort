//! Oxi Agent Bridge, by BMarin2003 and contributed to Oxisort: the mod Oxisort
//! loads last to test a list. At the main menu every mod's client and shared
//! Lua has loaded, so it writes `oxi_agent_bridge_ready.txt` with
//! `getFileWriter` and closes the game. The game also logs to `console.txt`
//! in the data folder.
//!
//! To test the list inside a game, a second Lua file takes the first one's
//! place (see [`world_probe`]).

use std::path::{Path, PathBuf};

use oxisort_core::{
    ListProbe, LogPrompt, ProbeLog, ProbeMod, ProbeOptions, ProbeReady, ProbeWindows, WorldProbe,
    WorldRound,
};

const MOD_ID: &str = "OxiAgentBridge";
const MOD_INFO: &str = include_str!("../probe/mod.info");
const LUA: &str = include_str!("../probe/OxiAgentBridge.lua");
const WORLD_LUA: &str = include_str!("../probe/OxiAgentBridgeWorld.lua");
const READY_FILE: &str = "oxi_agent_bridge_ready.txt";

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

/// The probe mod with `lua` as its only Lua file, named `name`.
fn probe_mod(name: &str, lua: &'static str) -> ProbeMod {
    let root = Path::new("mods").join(MOD_ID);
    let script = Path::new("media/lua/client").join(name);
    // ponytail: Build 41 reads the root copy, Build 42 the `42` one; only 42 is checked.
    ProbeMod {
        id: MOD_ID.into(),
        files: vec![
            (root.join("mod.info"), MOD_INFO),
            (root.join(&script), lua),
            (root.join("42/mod.info"), MOD_INFO),
            (root.join("42").join(&script), lua),
        ],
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

/// Enters a new game and, on the next start, continues it (checked on 42.23.0).
pub(crate) fn world_probe() -> WorldProbe {
    let round = |name: &str| WorldRound {
        probe: ListProbe {
            probe_mod: Some(probe_mod("OxiAgentBridgeWorld.lua", WORLD_LUA)),
            ready: ProbeReady::File(note(&format!("oxi_agent_bridge_{name}_ready.txt"))),
            ..list_probe()
        },
        asked: note(&format!("oxi_agent_bridge_{name}_asked.txt")),
        entered: note(&format!("oxi_agent_bridge_{name}_entered.txt")),
    };
    WorldProbe {
        options: vec![
            ProbeOptions {
                file: PathBuf::from("options.ini"),
                values: PLAY_UNATTENDED,
            },
            ProbeOptions {
                file: PathBuf::from("viewpoint-live.properties"),
                values: VIEWPOINT_SET_UP,
            },
        ],
        new_game: round("new"),
        continue_game: round("continue"),
    }
}

pub(crate) fn list_probe() -> ListProbe {
    ListProbe {
        probe_mod: Some(probe_mod("OxiAgentBridge.lua", LUA)),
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
        // "disabled" needs a ":" or "after" so `debug probes disabled.` doesn't count.
        disabled_patterns: &[
            r"^[a-z]+\s*:\s*\w+\s+f:\d+>\s*\[([^\]]+)\]\s*(.*\bdisabled\b(?::|\s+after\b).*?)\s*$",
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
        let rounds = [("new", &world.new_game), ("continue", &world.continue_game)];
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
        // Nobody closes Viewpoint's first-run setup, which pauses the game.
        let viewpoint = &world.options[1];
        assert_eq!(viewpoint.file, Path::new("viewpoint-live.properties"));
        assert!(viewpoint.values.contains(&("onboarding.finished", "true")));
    }
}
