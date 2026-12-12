//! Mount & Blade II: Bannerlord adapter for Oxisort.
//!
//! [`Bannerlord`] implements [`oxisort_core::GameAdapter`]: detection, module
//! scanning and the singleplayer list in `Configs/LauncherData.xml`.

mod adapter;
mod blocked_dlls;
mod config_resets;
mod documents;
mod launcher_data;
mod paths;
mod rules;
mod save_file;
mod scanner;
mod submodule;
mod version;
mod workshop;

use oxisort_adapter_kit::files;
use oxisort_core::GameId;

pub use adapter::Bannerlord;
pub use paths::{STEAM_APP_ID, detect, from_game_dir, game_version, paths_for_game};
pub use scanner::scan;
pub use submodule::{SubModule, SubModuleError, parse_submodule};
pub use version::compare_versions;

/// Stable id for Bannerlord across caches, profiles and commands.
pub const GAME_ID: &str = "bannerlord";

pub fn game_id() -> GameId {
    GameId::new(GAME_ID)
}

#[cfg(test)]
pub(crate) use oxisort_adapter_kit::test_support;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_id_is_bannerlord() {
        assert_eq!(game_id().as_str(), "bannerlord");
    }
}
