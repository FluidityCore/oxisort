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
