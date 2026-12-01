//! Factorio adapter for Oxisort.
//!
//! [`Factorio`] implements [`oxisort_core::GameAdapter`]: detection (Steam or
//! a folder the user picks), the user data folder from `config-path.cfg` and
//! `config.ini`, mod scanning (zipped and unpacked) and the active list
//! (`mods/mod-list.json`). Registered in `src-tauri/src/state.rs`.
//! [`portal`] browses and installs from the official mod portal.

mod adapter;
mod archive;
mod checks;
mod dependency;
mod info;
mod load_order;
mod mod_list;
mod paths;
pub mod portal;
mod scanner;
mod thumbnails;
mod version;

use oxisort_core::GameId;

pub use adapter::Factorio;
pub use paths::{
    STEAM_APP_ID, detect, from_game_dir, game_version, paths_for_game, write_data_dir,
};
pub use scanner::scan;

/// Stable id for Factorio across caches, profiles and commands.
pub const GAME_ID: &str = "factorio";

pub fn game_id() -> GameId {
    GameId::new(GAME_ID)
}

#[cfg(test)]
pub(crate) use oxisort_adapter_kit::test_support;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_id_is_factorio() {
        assert_eq!(game_id().as_str(), "factorio");
    }
}
