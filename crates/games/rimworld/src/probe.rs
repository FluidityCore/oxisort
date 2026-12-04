//! Testing a list with Agent Bridge (Akseleron, MIT, `akseleron.agentbridge`),
//! a mod the user installs. It runs a local HTTP server and writes its port and
//! token to the file `RWB_DESCRIPTOR` names; Oxisort points it at the test
//! folder and asks the server `state` until the game reaches its menu
//! (`programState` `Entry`, not `loading`). RimWorld 1.7 (the Waylith engine)
//! writes nothing to its log on reaching the menu, which is why a mod is
//! needed. Since 1.1.11 the server starts (and logs `listening on`) while mods
//! still load, so that line doesn't say it either. Its telemetry sends nothing
//! until the player answers a consent question that a test folder never answers.
//!
//! The game keeps `Player.log` in its shared log folder even with
//! `-savedatafolder`, and doesn't log which mods it loaded (checked on 1.7.5028).

use oxisort_core::{ListProbe, LocalServer, ProbeLog, ProbeMod, ProbeReady, ProbeWindows};

/// Agent Bridge's package id.
pub(crate) const MOD_ID: &str = "akseleron.agentbridge";

pub(crate) fn list_probe() -> ListProbe {
    ListProbe {
        probe_mod: Some(ProbeMod {
            id: MOD_ID.into(),
            files: Vec::new(),
        }),
        ready: ProbeReady::LocalServer(LocalServer {
            descriptor_env: "RWB_DESCRIPTOR",
            descriptor: "agent-bridge.json",
            token_header: "X-Token",
            request: r#"{"cmd":"state","fields":["programState","loading"]}"#,
            ready: r#""programState"\s*:\s*"Entry""#,
            busy: r#""loading"\s*:\s*true"#,
        }),
        log: ProbeLog::NewestInLogDir(r"(?i)^Player\.log$"),
        crashed_pattern: None,
        windows: ProbeWindows::default(),
        loaded_pattern: None,
        disabled_patterns: &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_bridge_is_the_external_probe_mod_and_loaded_mods_are_not_logged() {
        let probe = list_probe();
        let probe_mod = probe.probe_mod.as_ref().unwrap();
        assert_eq!(probe_mod.id, "akseleron.agentbridge");
        assert!(probe_mod.is_external());
        assert_eq!(probe.loaded_pattern, None);
        assert!(probe.needs_private_data());
    }
}
