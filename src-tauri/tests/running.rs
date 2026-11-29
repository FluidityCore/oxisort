//! A second launch is refused while the first copy runs, and allowed after it exits.

use std::process::{Child, Command};

use oxisort_lib::error::CommandError;
use oxisort_lib::running::RunningGames;

/// A process that runs for a few seconds, standing in for the game.
fn long_running() -> Result<Child, CommandError> {
    let mut command = if cfg!(windows) {
        let mut ping = Command::new("ping");
        ping.args(["-n", "30", "127.0.0.1"]);
        ping
    } else {
        let mut sleep = Command::new("sleep");
        sleep.arg("30");
        sleep
    };
    command
        .stdout(std::process::Stdio::null())
        .spawn()
        .map_err(|error| CommandError::Internal(error.to_string()))
}

fn short_lived() -> Result<Child, CommandError> {
    let program = if cfg!(windows) { "hostname" } else { "true" };
    Command::new(program)
        .stdout(std::process::Stdio::null())
        .spawn()
        .map_err(|error| CommandError::Internal(error.to_string()))
}

#[test]
fn a_running_game_is_not_launched_again() {
    let running = RunningGames::default();
    running.start("game", long_running).expect("first launch");
    assert!(matches!(
        running.start("game", short_lived),
        Err(CommandError::AlreadyRunning(id)) if id == "game"
    ));
    // Other games are independent.
    running.start("other", short_lived).expect("other game");
}

#[test]
fn a_game_that_exited_can_be_launched_again() {
    let running = RunningGames::default();
    running.start("game", short_lived).expect("first launch");
    std::thread::sleep(std::time::Duration::from_secs(2));
    running
        .start("game", short_lived)
        .expect("relaunch after exit");
}

#[test]
fn monitored_process_closes_its_session_without_a_frontend_poll() {
    let base = std::env::temp_dir().join(format!("oxisort-running-{}", std::process::id()));
    let running = RunningGames::new(&base, None);
    running
        .start_tracked(&base, "example@played", short_lived)
        .expect("launch");
    let path = base.join("example@played/playtime.json");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let text = std::fs::read_to_string(&path).expect("play history");
        let value: serde_json::Value = serde_json::from_str(&text).expect("valid history");
        if value["session"].is_null() {
            assert!(value["last_played"].is_string());
            assert!(!base.join("example/playtime.json").exists());
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "monitor did not close session"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    drop(running);
    std::fs::remove_dir_all(base).expect("clean up");
}

#[test]
fn a_failed_spawn_never_records_a_play_session() {
    let base = std::env::temp_dir().join(format!("oxisort-running-failed-{}", std::process::id()));
    let running = RunningGames::new(&base, None);
    let result = running.start_tracked(&base, "example", || {
        Err(CommandError::File("spawn failed".into()))
    });
    assert!(result.is_err());
    assert!(!base.join("example/playtime.json").exists());
}
