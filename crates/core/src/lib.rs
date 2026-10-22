//! Game-agnostic domain for Oxisort.
//!
//! Nothing game-specific belongs here: no packageIds, XML or Steam paths.

mod adapter;
mod ids;
mod model;

pub use adapter::{AdapterError, GameAdapter, GamePaths, ModRoot, ScanIssue, ScanReport};
pub use ids::{GameId, ModId};
pub use model::Mod;
