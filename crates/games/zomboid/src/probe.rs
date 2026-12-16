//! Oxi Agent Bridge, by BMarin2003 and contributed to Oxisort: the mod Oxisort
//! loads last to test a list. At the main menu every mod's client and shared
//! Lua has loaded, so it writes `oxi_agent_bridge_ready.txt` with
//! `getFileWriter` and closes the game. The game also logs to `console.txt`
//! in the data folder.

use std::path::{Path, PathBuf};

use oxisort_core::{ListProbe, LogPrompt, ProbeLog, ProbeMod, ProbeReady, ProbeWindows};

const MOD_ID: &str = "OxiAgentBridge";
const MOD_INFO: &str = include_str!("../probe/mod.info");
const LUA: &str = include_str!("../probe/OxiAgentBridge.lua");
const READY_FILE: &str = "oxi_agent_bridge_ready.txt";

/// ZombieBuddy (the Java mod loader) asks to approve each new or updated mod
/// JAR before the mods load, in a window of its own or inside the game's
/// (2.3.4 on 42.22.2). The log says when it asks and when the answer is saved.
const ZOMBIE_BUDDY_APPROVAL: LogPrompt = LogPrompt {
    asked: r"^LOG\s*:\s*\w+\s+f:\d+>\s*Waiting for Java mods approval",
    answered: r"\[ZB\] Java mod approvals written to ",
    dialog: "ZombieBuddy — Java mod approval",
};

pub(crate) fn list_probe() -> ListProbe {
    let root = Path::new("mods").join(MOD_ID);
    let lua = Path::new("media/lua/client/OxiAgentBridge.lua");
    // ponytail: Build 41 reads the root copy, Build 42 the `42` one; only 42 is checked.
    ListProbe {
        probe_mod: Some(ProbeMod {
            id: MOD_ID.into(),
            files: vec![
                (root.join("mod.info"), MOD_INFO),
                (root.join(lua), LUA),
                (root.join("42/mod.info"), MOD_INFO),
                (root.join("42").join(lua), LUA),
            ],
        }),
        // `getFileWriter` writes to `mod_storage/<lowercase mod id>` since 42.23.0,
        // and to `Lua` before (checked on 42.23.0 and 42.22.2).
        ready: ProbeReady::File(vec![
            Path::new("mod_storage")
                .join(MOD_ID.to_lowercase())
                .join(READY_FILE),
            Path::new("Lua").join(READY_FILE),
        ]),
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
}
