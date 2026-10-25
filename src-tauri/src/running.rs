//! Games started by Oxisort, so Play doesn't open a second copy.

use std::collections::HashMap;
use std::process::Child;
use std::sync::Mutex;

use crate::error::CommandError;

/// The last process started for each game. A copy started outside Oxisort
/// isn't known here.
#[derive(Default)]
pub struct RunningGames(Mutex<HashMap<String, Child>>);

impl RunningGames {
    /// Whether the last copy started for this game is still alive.
    pub fn is_running(&self, game_id: &str) -> bool {
        let Ok(mut running) = self.0.lock() else {
            return false;
        };
        running
            .get_mut(game_id)
            .is_some_and(|child| matches!(child.try_wait(), Ok(None)))
    }

    /// Runs `spawn` unless the copy started last for `game_id` is still running.
    pub fn start(
        &self,
        game_id: &str,
        spawn: impl FnOnce() -> Result<Child, CommandError>,
    ) -> Result<(), CommandError> {
        let mut running = self
            .0
            .lock()
            .map_err(|_| CommandError::Internal("running games lock poisoned".into()))?;
        // try_wait also reaps a game that exited, so it doesn't linger.
        if let Some(child) = running.get_mut(game_id)
            && matches!(child.try_wait(), Ok(None))
        {
            return Err(CommandError::AlreadyRunning(game_id.to_string()));
        }
        running.insert(game_id.to_string(), spawn()?);
        Ok(())
    }
}
