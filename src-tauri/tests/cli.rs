//! `oxisort-cli` as an agent runs it: separate processes, JSON out, the draft kept between them.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

const MOD: &str = "test.mod.a";

/// A config folder that points at the fixture game and a game config folder of its own.
fn fixture(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("oxisort-cli-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let game = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld");
    let game_config = root.join("game-config");
    fs::create_dir_all(&game_config).unwrap();
    fs::write(
        game_config.join("ModsConfig.xml"),
        "<ModsConfigData><version>1.6</version><activeMods><li>ludeon.rimworld</li></activeMods></ModsConfigData>",
    )
    .unwrap();
    let config = root.join("oxisort");
    fs::create_dir_all(config.join("rimworld")).unwrap();
    let settings = json!({ "game_dir": game, "config_dir": game_config });
    fs::write(config.join("rimworld/settings.json"), settings.to_string()).unwrap();
    config
}

fn run(config: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_oxisort-cli"))
        .args(args)
        .env("OXISORT_CONFIG_DIR", config)
        .output()
        .expect("run oxisort-cli")
}

fn json_of(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).expect("stdout is JSON")
}

#[test]
fn help_describes_the_commands() {
    let output = run(Path::new("."), &["--help"]);
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    for command in ["mods", "list", "search", "patches", "workshop"] {
        assert!(help.contains(command), "{command} in {help}");
    }
}

#[test]
fn mods_are_listed_as_json() {
    let config = fixture("list");
    let output = run(&config, &["mods", "list", "--text", "Test Mod A"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let listing = json_of(&output);
    assert_eq!(listing["mods"][0]["id"], MOD);
}

#[test]
fn a_draft_spans_commands_and_only_save_writes_the_game() {
    let config = fixture("draft");
    let game_list = config.parent().unwrap().join("game-config/ModsConfig.xml");
    let before = fs::read_to_string(&game_list).unwrap();
    assert!(run(&config, &["list", "activate", MOD]).status.success());
    let status = json_of(&run(&config, &["list", "status"]));
    assert_eq!(status["unsaved"], true);
    assert_eq!(fs::read_to_string(&game_list).unwrap(), before);
    assert!(run(&config, &["list", "save"]).status.success());
    assert!(fs::read_to_string(&game_list).unwrap().contains(MOD));
    assert_eq!(
        json_of(&run(&config, &["list", "status"]))["unsaved"],
        false
    );
}

#[test]
fn a_failure_exits_with_1_and_json_on_stderr() {
    let config = fixture("error");
    let output = run(&config, &["mods", "get", "no.such.mod"]);
    assert_eq!(output.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&output.stderr).expect("stderr is JSON");
    assert!(error.get("error").is_some());
}
