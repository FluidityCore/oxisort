use oxisort_core::{AdapterError, SortError};
use serde::Serialize;

/// Errors sent to the frontend, tagged so the UI can react to each kind.
#[derive(Debug, Serialize, specta::Type)]
#[serde(tag = "kind", content = "detail")]
pub enum CommandError {
    /// No adapter is registered for this game id.
    UnknownGame(String),
    /// The game's installation couldn't be found.
    GameNotFound(String),
    /// Sorting or validating before the game was scanned.
    NotScanned(String),
    /// Mods (by id) forming each dependency cycle.
    Cycle(Vec<Vec<String>>),
    Internal(String),
}

impl From<AdapterError> for CommandError {
    fn from(error: AdapterError) -> Self {
        match error {
            AdapterError::GameNotFound(detail) => Self::GameNotFound(detail),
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
