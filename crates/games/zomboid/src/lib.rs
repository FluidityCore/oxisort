//! Project Zomboid adapter for Oxisort.
//!
//! [`Zomboid`] implements [`oxisort_core::GameAdapter`]: detection, mod
//! scanning and the main-menu active list (`~/Zomboid/mods/default.txt`).
//! Saved games and servers keep their own lists (`other_lists`). Registered in `src-tauri/src/state.rs`.

mod adapter;
mod default_txt;
mod game_mod_lists;
mod layout;
mod logs;
mod modinfo;
mod other_lists;
mod paths;
mod probe;
mod saves_and_servers;
mod scanner;
mod versions;
mod workshop;
mod zombie_buddy;

use oxisort_adapter_kit::files;
use oxisort_core::GameId;

pub use adapter::Zomboid;
pub use modinfo::{ModInfo, ModInfoError, parse_mod_info};
pub use paths::{STEAM_APP_ID, detect, from_game_dir, game_version, paths_for_game};
pub use scanner::scan;

/// Stable id for Project Zomboid across caches, profiles and commands.
pub const GAME_ID: &str = "zomboid";

pub fn game_id() -> GameId {
    GameId::new(GAME_ID)
}

#[cfg(test)]
pub(crate) use oxisort_adapter_kit::test_support;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_id_is_zomboid() {
        assert_eq!(game_id().as_str(), "zomboid");
    }
}
