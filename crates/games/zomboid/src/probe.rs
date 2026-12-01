//! Oxi Agent Bridge, by BMarin2003 and contributed to Oxisort: the mod Oxisort
//! loads last to test a list. At the main menu every mod's client and shared
//! Lua has loaded, so it writes
//! `Lua/oxi_agent_bridge_ready.txt` (the game's `getFileWriter` folder) and
//! closes the game (checked on 42.22.2). The game also logs to `console.txt`
//! in the data folder.

use std::path::{Path, PathBuf};

use oxisort_core::{ListProbe, ProbeLog, ProbeMod, ProbeReady, ProbeWindows};

const MOD_ID: &str = "OxiAgentBridge";
const MOD_INFO: &str = include_str!("../probe/mod.info");
const LUA: &str = include_str!("../probe/OxiAgentBridge.lua");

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
        ready: ProbeReady::File(PathBuf::from("Lua/oxi_agent_bridge_ready.txt")),
        log: ProbeLog::DataFile(PathBuf::from("console.txt")),
        crashed_pattern: None,
        windows: ProbeWindows::default(),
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
        let name = ready.file_name().unwrap().to_str().unwrap();
        assert!(LUA.contains(name));
        assert!(LUA.contains("getCore():quitToDesktop()"));
    }
}
