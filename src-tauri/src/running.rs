//! Process monitoring and per-instance play history for games launched here.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::error::CommandError;
use crate::playtime::{self, Playtime};

enum Process {
    Child(Child),
    External(PathBuf),
}

struct RunningGame {
    process: Process,
    history: Option<(PathBuf, Playtime)>,
}

impl RunningGame {
    fn refresh(&mut self) -> bool {
        let alive = match &mut self.process {
            Process::Child(child) => match child.try_wait() {
                Ok(status) => Some(status.is_none()),
                Err(_) => None,
            },
            Process::External(path) => Some(crate::game_process::executable_is_running(path)),
        };
        if let Some((dir, history)) = self.history.as_mut() {
            if alive.is_some() {
                history.observe(playtime::now());
            }
            if alive != Some(true) {
                history.finish();
            }
            if let Err(error) = history.save(dir) {
                log::warn!("play history: {error:?}");
            }
        }
        alive == Some(true)
    }
}

#[derive(Clone, Default)]
pub struct RunningGames(Arc<Mutex<HashMap<String, RunningGame>>>);

impl RunningGames {
    pub fn new(base: &Path) -> Self {
        playtime::recover(base);
        let running = Self::default();
        let weak = Arc::downgrade(&running.0);
        let started = std::thread::Builder::new()
            .name("game-monitor".into())
            .spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    let Some(shared) = weak.upgrade() else { break };
                    if let Ok(mut games) = shared.lock() {
                        games.retain(|_, game| game.refresh());
                    }
                }
            });
        if let Err(error) = started {
            log::error!("game monitor: {error}");
        }
        running
    }

    pub fn is_running(&self, game_id: &str) -> bool {
        let Ok(mut games) = self.0.lock() else {
            return false;
        };
        games.get_mut(game_id).is_some_and(RunningGame::refresh)
    }

    /// Runs `spawn` unless the copy started last for this instance still runs.
    pub fn start(
        &self,
        game_id: &str,
        spawn: impl FnOnce() -> Result<Child, CommandError>,
    ) -> Result<(), CommandError> {
        self.insert(game_id, None, || spawn().map(Process::Child))
    }

    pub fn start_tracked(
        &self,
        base: &Path,
        game_id: &str,
        spawn: impl FnOnce() -> Result<Child, CommandError>,
    ) -> Result<(), CommandError> {
        self.insert(game_id, Some(base.join(game_id)), || {
            spawn().map(Process::Child)
        })
    }

    fn insert(
        &self,
        key: &str,
        dir: Option<PathBuf>,
        spawn: impl FnOnce() -> Result<Process, CommandError>,
    ) -> Result<(), CommandError> {
        let mut games = self
            .0
            .lock()
            .map_err(|_| CommandError::Internal("running games lock poisoned".into()))?;
        if games.get_mut(key).is_some_and(RunningGame::refresh) {
            return Err(CommandError::AlreadyRunning(key.into()));
        }
        let process = spawn()?;
        let history = dir.map(|dir| {
            let mut history = Playtime::load(&dir);
            history.begin(playtime::now());
            if let Err(error) = history.save(&dir) {
                log::warn!("play history: {error:?}");
            }
            (dir, history)
        });
        games.insert(key.into(), RunningGame { process, history });
        Ok(())
    }

    /// Steam exposes no child: begin only after observing the actual executable.
    pub fn watch_external(&self, base: PathBuf, key: String, executable: PathBuf) {
        let running = Arc::downgrade(&self.0);
        let started = std::thread::Builder::new()
            .name("steam-game-start".into())
            .spawn(move || {
                for _ in 0..120 {
                    let Some(shared) = running.upgrade() else {
                        break;
                    };
                    if crate::game_process::executable_is_running(&executable) {
                        let _ = Self(shared).insert(&key, Some(base.join(&key)), || {
                            Ok(Process::External(executable.clone()))
                        });
                        break;
                    }
                    drop(shared);
                    std::thread::sleep(Duration::from_secs(1));
                }
            });
        if let Err(error) = started {
            log::error!("Steam game monitor: {error}");
        }
    }
}
