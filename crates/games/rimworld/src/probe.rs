//! Testing a list with Agent Bridge (Akseleron, MIT, `akseleron.agentbridge`),
//! a mod the user installs. It starts its server in a
//! `[StaticConstructorOnStartup]`, once the game has loaded everything, and
//! logs `[AgentBridge] <version>: N commands …, listening on 127.0.0.1:<port>`.
//! RimWorld 1.7 (the Waylith engine) writes nothing to its log on reaching the
//! menu, which is why a mod is needed. Its telemetry sends nothing until the
//! player answers a consent question that a test folder never answers.
//!
//! The game keeps `Player.log` in its shared log folder even with
//! `-savedatafolder`, and doesn't log which mods it loaded (checked on 1.7.5014).

use oxisort_core::{ListProbe, ProbeLog, ProbeMod, ProbeReady, ProbeWindows};

/// Agent Bridge's package id.
pub(crate) const MOD_ID: &str = "akseleron.agentbridge";

pub(crate) fn list_probe() -> ListProbe {
    ListProbe {
        probe_mod: Some(ProbeMod {
            id: MOD_ID.into(),
            files: Vec::new(),
        }),
        ready: ProbeReady::LogLine(r"^\[AgentBridge\].*\blistening on\b"),
        log: ProbeLog::NewestInLogDir(r"(?i)^Player\.log$"),
        crashed_pattern: None,
        windows: ProbeWindows::default(),
        log_prompt: None,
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
