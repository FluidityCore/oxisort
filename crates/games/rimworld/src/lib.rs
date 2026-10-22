//! RimWorld adapter for Oxisort.

use oxisort_core::GameId;

/// Stable id for RimWorld across caches, profiles and commands.
pub const GAME_ID: &str = "rimworld";

pub fn game_id() -> GameId {
    GameId::new(GAME_ID)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_id_is_rimworld() {
        assert_eq!(game_id().as_str(), "rimworld");
    }
}
