//! Project Zomboid adapter for Oxisort.
//!
//! [`Zomboid`] implements [`oxisort_core::GameAdapter`]: detection, mod
//! scanning and the main-menu active list (`~/Zomboid/mods/default.txt`).
//! Saved games and servers keep their own lists (`other_lists`). Registered in `src-tauri/src/state.rs`.

mod adapter;
mod default_txt;
mod files;
mod layout;
mod logs;
mod modinfo;
mod other_lists;
mod paths;
mod scanner;
mod versions;
mod workshop;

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

// ponytail: same helper as RimWorld's test_support; sharing it is #189.
#[cfg(test)]
pub(crate) mod test_support {
    use std::fs;
    use std::path::{Path, PathBuf};

    /// A temporary folder removed on drop, unique per test name and process.
    pub struct TempDir(PathBuf);

    impl TempDir {
        pub fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("oxisort-zomboid-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temp dir");
            Self(path)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }

        /// Writes `content` at `relative`, creating parent folders.
        pub fn write(&self, relative: &str, content: &str) {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().expect("file has a parent")).expect("create parents");
            fs::write(path, content).expect("write file");
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_id_is_zomboid() {
        assert_eq!(game_id().as_str(), "zomboid");
    }
}
