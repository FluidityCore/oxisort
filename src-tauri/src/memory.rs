//! Memory use of a running game, reported to the UI while it plays.

use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter as _};

/// Event with a [`GameMemory`] payload, emitted about every second per game.
const SAMPLE_EVENT: &str = "game-memory";
/// Event whose payload is the instance key of a game that just closed.
const STOPPED_EVENT: &str = "game-memory-stopped";

/// What the UI shows next to the play button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GameMemory {
    /// The instance key `RunningGames` tracks the game by.
    pub game_id: String,
    /// Working set of the game process now, in bytes.
    pub bytes: u64,
    /// Highest `bytes` seen since the game started.
    pub peak_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryEvent {
    Sample(GameMemory),
    Stopped(String),
}

/// Delivers [`MemoryEvent`]s to whoever listens; the monitor thread calls it.
pub type Emitter = Arc<dyn Fn(MemoryEvent) + Send + Sync>;

/// An emitter that sends the events to the app's windows.
pub fn tauri_emitter(app: AppHandle) -> Emitter {
    Arc::new(move |event| {
        let result = match event {
            MemoryEvent::Sample(sample) => app.emit(SAMPLE_EVENT, sample),
            MemoryEvent::Stopped(game_id) => app.emit(STOPPED_EVENT, game_id),
        };
        if let Err(error) = result {
            log::warn!("game memory event: {error}");
        }
    })
}

/// Remembers the highest value of a session.
#[derive(Debug, Default)]
pub struct PeakMeter {
    peak: u64,
}

impl PeakMeter {
    /// Records a reading and returns the peak so far, this reading included.
    pub fn record(&mut self, bytes: u64) -> u64 {
        self.peak = self.peak.max(bytes);
        self.peak
    }
}

/// Working set of process `pid` in bytes, or `None` when it can't be read:
/// the process is gone, access is denied, or the platform isn't supported yet.
pub fn working_set(pid: u32) -> Option<u64> {
    counters(pid).map(|counters| counters.now)
}

/// The most memory process `pid` has committed since it started, in bytes, or
/// `None` like [`working_set`].
pub fn peak_committed(pid: u32) -> Option<u64> {
    counters(pid).map(|counters| counters.peak_committed)
}

/// Memory of a process, in bytes.
struct Counters {
    /// Its working set.
    now: u64,
    peak_committed: u64,
}

#[cfg(windows)]
fn counters(pid: u32) -> Option<Counters> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    // SAFETY: the handle is checked before use and closed on every path, and
    // `counters` is a live struct whose size is passed along with it.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut counters = std::mem::zeroed::<PROCESS_MEMORY_COUNTERS>();
        let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        let read = K32GetProcessMemoryInfo(handle, &mut counters, size);
        CloseHandle(handle);
        (read != 0).then_some(Counters {
            now: counters.WorkingSetSize as u64,
            peak_committed: counters.PeakPagefileUsage as u64,
        })
    }
}

#[cfg(not(windows))]
fn counters(_pid: u32) -> Option<Counters> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peak_follows_the_highest_reading() {
        let mut meter = PeakMeter::default();
        assert_eq!(meter.record(6), 6);
        assert_eq!(meter.record(9), 9);
        assert_eq!(meter.record(4), 9);
    }

    #[cfg(windows)]
    #[test]
    fn reads_the_memory_of_this_process() {
        assert!(working_set(std::process::id()).is_some_and(|bytes| bytes > 0));
        assert!(peak_committed(std::process::id()).is_some_and(|bytes| bytes > 0));
    }

    #[test]
    fn unknown_process_has_no_reading() {
        assert_eq!(working_set(u32::MAX), None);
    }
}
