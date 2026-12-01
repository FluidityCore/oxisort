use oxisort_core::{AdapterError, SortError};
use serde::Serialize;

/// Errors sent to the frontend, tagged so the UI can react to each kind.
#[derive(Debug, Serialize, specta::Type)]
#[serde(tag = "kind", content = "detail")]
pub enum CommandError {
    /// Steamworks could not connect to the Steam client for collection export.
    SteamNotRunning,
    /// A notes exchange file could not be parsed or validated.
    InvalidNotes(String),
    /// Notes changed since the import preview was shown.
    NotesChanged,
    /// No adapter is registered for this game id.
    UnknownGame(String),
    /// The game's installation couldn't be found.
    GameNotFound(String),
    /// Sorting or validating before the game was scanned.
    NotScanned(String),
    /// No scanned mod has this id.
    UnknownMod(String),
    /// The mod has no such thing (preview image, web page) or it can't be used.
    Unavailable(String),
    /// Mods (by id) forming each dependency cycle.
    Cycle(Vec<Vec<String>>),
    /// Reading or writing a game file failed.
    File(String),
    /// A game file Oxisort writes can't be parsed, so the list can't be saved into it.
    /// The user may choose to regenerate it from the current list.
    DamagedGameFile {
        path: String,
        message: String,
    },
    /// Testing a list needs this mod (by id), which the user hasn't installed.
    ProbeModMissing(String),
    /// The copy of this game (by id) that Oxisort started is still running.
    AlreadyRunning(String),
    /// A download failed (no connection, timeout, HTTP error…).
    Network(String),
    Internal(String),
}

impl From<AdapterError> for CommandError {
    fn from(error: AdapterError) -> Self {
        match error {
            AdapterError::GameNotFound(detail) => Self::GameNotFound(detail),
            error @ (AdapterError::Io { .. } | AdapterError::Malformed { .. }) => {
                Self::File(error.to_string())
            }
        }
    }
}

impl From<SortError> for CommandError {
    fn from(error: SortError) -> Self {
        match error {
            SortError::Cycle(cycles) => Self::Cycle(
                cycles
                    .into_iter()
                    .map(|cycle| cycle.into_iter().map(|id| id.id).collect())
                    .collect(),
            ),
        }
    }
}
