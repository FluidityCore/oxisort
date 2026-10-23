use std::fmt;

use serde::{Deserialize, Serialize};

/// Identifies a supported game, e.g. `rimworld`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(transparent)]
pub struct GameId(String);

impl GameId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A mod id namespaced by its game, so ids from different games never collide.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
pub struct ModId {
    pub game: GameId,
    pub id: String,
}

impl ModId {
    pub fn new(game: GameId, id: impl Into<String>) -> Self {
        Self {
            game,
            id: id.into(),
        }
    }
}

impl fmt::Display for ModId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.game, self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_id_displays_with_game_namespace() {
        let id = ModId::new(GameId::new("testgame"), "test.mod.a");
        assert_eq!(id.to_string(), "testgame:test.mod.a");
    }

    #[test]
    fn same_id_in_different_games_is_different() {
        let a = ModId::new(GameId::new("game-a"), "shared");
        let b = ModId::new(GameId::new("game-b"), "shared");
        assert_ne!(a, b);
    }
}
