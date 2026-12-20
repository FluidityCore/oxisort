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
//! It drops the mods of its list it can't find without a word, so Oxisort asks
//! Agent Bridge's `mods` (the running mods, `[{"order":0,"id":"ludeon.rimworld",…}]`).
//!
//! Inside a game ([`world_probe`]), Oxisort asks Agent Bridge to start a colony,
//! play it, save it and quit, and on the next start to load and play it again.

use std::path::PathBuf;
use std::time::Duration;

use oxisort_core::{
    ListProbe, LocalServer, OptionsFormat, ProbeLog, ProbeMod, ProbeModSettings, ProbeOptions,
    ProbeReady, ProbeStep, ProbeWindows, WorldProbe, WorldRound,
};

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
            loaded_request: Some(r#"{"cmd":"mods","fields":["id"]}"#),
        }),
        log: ProbeLog::NewestInLogDir(r"(?i)^Player\.log$"),
        crashed_pattern: None,
        windows: ProbeWindows::default(),
        log_prompt: None,
        loaded_pattern: Some(r#""id"\s*:\s*"([^"]+)""#),
        disabled_patterns: &[],
        limited_patterns: &[],
        unapproved_pattern: None,
    }
}

/// `quicktest` is a dev command: it needs dev mode, which only the test
/// folder's copy of the prefs turns on. Without it `newgame` stops at the
/// storyteller page. A game in the background keeps running, and one that
/// pauses on an error (a dev option) would stop its ticks for any mod's error,
/// which the log already reports. In a window, the game leaves the user's
/// screen to them while it plays (checked on 1.7.5041).
const PREFS: &[(&str, &str)] = &[
    ("devMode", "True"),
    ("runInBackground", "True"),
    ("pauseOnError", "False"),
    ("fullscreen", "False"),
];

/// Agent Bridge asks about its telemetry in a new data folder, and refuses to
/// start a game while it asks. Its settings, answered here as declined, keep it
/// from asking and sending anything; the user's own are never touched. RimWorld
/// names a mod's settings file after the mod's folder and its settings class
/// (checked on 1.7.5041 with Agent Bridge 1.1.12).
const BRIDGE_SETTINGS: ProbeModSettings = ProbeModSettings {
    file: "Config/Mod_{folder}_AgentBridgeMod.xml",
    text: r#"<?xml version="1.0" encoding="utf-8"?>
<SettingsBlock>
	<ModSettings Class="AgentBridge.Settings">
		<consentAsked>True</consentAsked>
		<telemetry>False</telemetry>
		<crashReports>False</crashReports>
	</ModSettings>
</SettingsBlock>
"#,
};

/// A reply that stopped short: an error, ticks cut by a window or a pause, a
/// save that didn't load (`"done":false,"blocked":"mod-mismatch"`) or a game
/// that didn't start (`"started":false,"stuck":…`), checked on Agent Bridge 1.1.12.
const STOPPED: &str = r#""ok"\s*:\s*false|"stop"\s*:|"blocked"\s*:|"stuck"\s*:|"done"\s*:\s*false"#;

/// A colony on a small map, made in about 8 s with five expansions.
const QUICKTEST: ProbeStep = ProbeStep {
    request: r#"{"cmd":"quicktest"}"#,
    done: r#""map"\s*:\s*\d"#,
    failed: STOPPED,
    timeout: Duration::from_secs(10 * 60),
};

/// An in-game hour (2,500 of a day's 60,000 ticks) at the fastest speed:
/// 2.9 s with five expansions.
/// Agent Bridge gives up after its own `timeout`, before Oxisort does.
const TICK: ProbeStep = ProbeStep {
    request: r#"{"cmd":"tick","n":2500,"speed":4,"timeout":300}"#,
    done: r#""ran"\s*:\s*2500\b"#,
    failed: STOPPED,
    timeout: Duration::from_secs(330),
};

/// The save both rounds share. `save` never writes over one, and the test
/// folder starts empty.
const SAVE_GAME: ProbeStep = ProbeStep {
    request: r#"{"cmd":"save","name":"OxisortTest","timeout":300}"#,
    done: r#""saved"\s*:\s*"OxisortTest""#,
    failed: STOPPED,
    timeout: Duration::from_secs(330),
};

const LOAD_GAME: ProbeStep = ProbeStep {
    request: r#"{"cmd":"load","name":"OxisortTest","timeout":600}"#,
    done: r#""loaded"\s*:\s*"OxisortTest""#,
    failed: STOPPED,
    timeout: Duration::from_secs(630),
};

/// The game quits as its menu would, answering first. Closing its window in a
/// game wasn't checked; quitting was.
const QUIT: ProbeStep = ProbeStep {
    request: r#"{"cmd":"quit","confirm":true}"#,
    done: r#""result"\s*:\s*"quitting""#,
    failed: STOPPED,
    timeout: Duration::from_secs(30),
};

/// A start of the game in which Oxisort asks Agent Bridge for `steps`.
fn round(steps: &[ProbeStep]) -> WorldRound {
    WorldRound {
        probe: list_probe(),
        asked: Vec::new(),
        entered: Vec::new(),
        steps: steps.to_vec(),
    }
}

/// Starts a colony, plays it and saves it; on the next start loads and plays
/// it (checked by hand on 1.7.5041 with Agent Bridge 1.1.12).
pub(crate) fn world_probe() -> WorldProbe {
    WorldProbe {
        options: vec![ProbeOptions {
            file: PathBuf::from("Config/Prefs.xml"),
            format: OptionsFormat::XmlElements("PrefsData"),
            values: PREFS,
        }],
        probe_mod_settings: Some(BRIDGE_SETTINGS),
        new_game: round(&[QUICKTEST, TICK, SAVE_GAME, QUIT]),
        continue_game: round(&[LOAD_GAME, TICK, QUIT]),
        long_play: None,
        debug_args: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_bridge_is_the_external_probe_mod_and_names_the_loaded_mods() {
        let probe = list_probe();
        let probe_mod = probe.probe_mod.as_ref().unwrap();
        assert_eq!(probe_mod.id, "akseleron.agentbridge");
        assert!(probe_mod.is_external());
        let ProbeReady::LocalServer(server) = &probe.ready else {
            panic!("Agent Bridge's server says when the game is ready");
        };
        assert!(server.loaded_request.is_some() && probe.loaded_pattern.is_some());
        assert!(probe.needs_private_data());
    }

    #[test]
    fn a_new_colony_is_played_saved_and_quit_then_loaded_and_played_again() {
        let world = world_probe();
        let commands = |round: &WorldRound| {
            let names = round.steps.iter().map(|step| {
                let request: serde_json::Value = serde_json::from_str(step.request).unwrap();
                request["cmd"].as_str().unwrap().to_string()
            });
            names.collect::<Vec<_>>()
        };
        assert_eq!(
            commands(&world.new_game),
            ["quicktest", "tick", "save", "quit"]
        );
        assert_eq!(commands(&world.continue_game), ["load", "tick", "quit"]);
        for round in [&world.new_game, &world.continue_game] {
            assert_eq!(round.probe, list_probe());
            assert!(round.asked.is_empty() && round.entered.is_empty());
        }
        for step in [&SAVE_GAME, &LOAD_GAME] {
            let save = "OxisortTest";
            assert!(step.request.contains(save) && step.done.contains(save));
        }
        // Agent Bridge gives up on its own before Oxisort stops waiting.
        for step in [&TICK, &SAVE_GAME, &LOAD_GAME] {
            let request: serde_json::Value = serde_json::from_str(step.request).unwrap();
            let theirs = request["timeout"].as_u64().unwrap();
            assert!(Duration::from_secs(theirs) < step.timeout);
        }
    }

    #[test]
    fn the_test_folder_turns_dev_mode_on_and_agent_bridge_s_telemetry_off() {
        let world = world_probe();
        let [prefs] = &world.options[..] else {
            panic!("only the prefs change");
        };
        assert_eq!(prefs.format, OptionsFormat::XmlElements("PrefsData"));
        assert!(prefs.values.contains(&("devMode", "True")));
        assert!(prefs.values.contains(&("runInBackground", "True")));
        let settings = world.probe_mod_settings.unwrap();
        assert!(settings.file.contains("{folder}"));
        for answered in ["consentAsked>True", "telemetry>False", "crashReports>False"] {
            assert!(settings.text.contains(answered), "{answered}");
        }
    }
}
