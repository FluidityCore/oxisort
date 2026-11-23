//! Testing a mod list. RimWorld 1.7 (Waylith engine) logs nothing when it
//! reaches the main menu, so a mod inside the game has to say it: Agent Bridge
//! (Akseleron, MIT, Workshop 3828798135), which the player installs. Its
//! `[StaticConstructorOnStartup]` runs once loading ends and logs
//! `[AgentBridge] 1.1.7: 110 commands (0 from other mods), Harmony on, listening on 127.0.0.1:8765`
//! (`server disabled` instead when its server is off). Its telemetry sends
//! nothing until the player answers its consent question, which a test folder
//! never does. Checked on 1.7.5014.
//!
//! `-savedatafolder` moves the data, but Waylith keeps writing `Player.log` to
//! the usual `Logs` folder, so the test reads the newest one there.

use oxisort_core::{ListProbe, ProbeLog, ProbeMod, ProbeReady, ProbeWindows};

/// Agent Bridge's package id.
pub const AGENT_BRIDGE: &str = "akseleron.agentbridge";

pub fn list_probe() -> ListProbe {
    ListProbe {
        // Loaded last, so its startup line comes after the other mods'.
        probe_mod: Some(ProbeMod {
            id: AGENT_BRIDGE.into(),
            files: Vec::new(),
        }),
        ready: ProbeReady::LogLine(r"\[AgentBridge\] \S+: \d+ commands"),
        log: ProbeLog::NewestInLogDir(r"(?i)^Player\.log$"),
        crashed_pattern: None,
        windows: ProbeWindows::default(),
        // The log doesn't name the mods the game loads.
        loaded_pattern: None,
        disabled_patterns: &[],
    }
}
