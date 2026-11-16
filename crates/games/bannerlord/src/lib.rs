//! Mount & Blade II: Bannerlord adapter for Oxisort.
//!
//! [`Bannerlord`] implements [`oxisort_core::GameAdapter`]: detection, module
//! scanning and the singleplayer list in `Configs/LauncherData.xml`.

mod adapter;
mod documents;
mod files;
mod launcher_data;
mod paths;
mod rules;
mod scanner;
mod submodule;
mod version;
mod workshop;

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

// ponytail: same helper as RimWorld's test_support; sharing it is #189.
#[cfg(test)]
pub(crate) mod test_support {
    use std::fs;
    use std::path::{Path, PathBuf};

    /// A temporary folder removed on drop, unique per test name and process.
    pub struct TempDir(PathBuf);

    impl TempDir {
        pub fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("oxisort-bannerlord-{name}-{}", std::process::id()));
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
    fn game_id_is_bannerlord() {
        assert_eq!(game_id().as_str(), "bannerlord");
    }
}
