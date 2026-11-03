//! Per-instance play history. An interrupted session ends at its last observation.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::settings::{read_json, write_json};

pub const FILE: &str = "playtime.json";

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Playtime {
    pub last_played: Option<String>,
    pub played_seconds: u64,
    session: Option<Session>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Session {
    started: u64,
    last_seen: u64,
}

impl Playtime {
    pub fn load(dir: &Path) -> Self {
        read_json(&dir.join(FILE))
    }

    pub fn total_seconds(&self) -> u64 {
        self.played_seconds
            .saturating_add(self.session.as_ref().map_or(0, |session| {
                session.last_seen.saturating_sub(session.started)
            }))
    }

    pub fn begin(&mut self, now: u64) {
        self.finish();
        self.last_played = Some(crate::dates::iso_utc(now));
        self.session = Some(Session {
            started: now,
            last_seen: now,
        });
    }

    pub fn observe(&mut self, now: u64) {
        if let Some(session) = self.session.as_mut() {
            session.last_seen = session.last_seen.max(now);
        }
    }

    pub fn finish(&mut self) {
        self.played_seconds = self.total_seconds();
        self.session = None;
    }

    pub fn save(&self, dir: &Path) -> Result<(), CommandError> {
        // A crash during a heartbeat must not truncate the previous observation.
        let temporary = dir.join(".playtime.json");
        write_json(&temporary, self)?;
        std::fs::rename(&temporary, dir.join(FILE))
            .map_err(|error| CommandError::File(format!("{}: {error}", dir.display())))
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Called once at app startup, before monitoring any newly launched processes.
pub fn recover(base: &Path) {
    for entry in std::fs::read_dir(base).into_iter().flatten().flatten() {
        let dir = entry.path();
        let mut history = Playtime::load(&dir);
        if history.session.is_some() {
            history.finish();
            if let Err(error) = history.save(&dir) {
                log::warn!("play history recovery: {error:?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_multiple_sessions_without_counting_time_between_them() {
        let mut history = Playtime::default();
        history.begin(100);
        history.observe(130);
        history.finish();
        history.begin(1_000);
        history.observe(1_045);
        history.finish();
        history.finish();
        assert_eq!(history.total_seconds(), 75);
        assert_eq!(history.last_played, Some(crate::dates::iso_utc(1_000)));
    }

    #[test]
    fn orphaned_session_recovers_only_until_its_last_observation() {
        let base = std::env::temp_dir().join(format!("oxisort-playtime-{}", std::process::id()));
        let dir = base.join("example@work");
        let mut history = Playtime::default();
        history.begin(100);
        history.observe(120);
        history.save(&dir).unwrap();
        recover(&base);
        recover(&base);
        let mut history = Playtime::load(&dir);
        assert!(history.session.is_none());
        assert_eq!(history.total_seconds(), 20);
        history.begin(100_000);
        history.observe(100_005);
        history.finish();
        assert_eq!(history.total_seconds(), 25);
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn clock_moving_backwards_does_not_underflow_or_double_count() {
        let mut history = Playtime::default();
        history.begin(100);
        history.observe(110);
        history.observe(90);
        history.finish();
        assert_eq!(history.total_seconds(), 10);
    }
}
