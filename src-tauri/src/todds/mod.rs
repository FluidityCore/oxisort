//! todds, a command-line texture encoder (MPL-2.0, https://github.com/todds-encoder/todds)
//! that converts a mod's PNG textures to DDS, which load faster and take less
//! video memory. It is downloaded on request and run as a separate program.
//!
//! Adapted from RimSort app/utils/todds/wrapper.py and
//! app/controllers/todds_controller.py (GPL-3.0).

pub mod args;
pub mod install;
pub mod job;

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::settings::{read_json, write_json};

/// End-to-end tests point this at a stand-in program that records its
/// arguments, so they never download or run the real todds. Unset in normal use.
const PROGRAM_VAR: &str = "OXISORT_TODDS";

const SETTINGS_FILE: &str = "todds.json";
const FOLDER: &str = "todds";
const VERSION_FILE: &str = "version.txt";
const PATHS_FILE: &str = "paths.txt";

/// todds' options, shared by every game.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToddsSettings {
    /// Encode textures that already have a DDS too, instead of only new or changed ones.
    pub overwrite: bool,
    /// Only list what would be done, changing nothing.
    pub dry_run: bool,
}

pub fn load_settings(config_dir: &Path) -> ToddsSettings {
    read_json(&config_dir.join(SETTINGS_FILE))
}

pub fn save_settings(config_dir: &Path, settings: &ToddsSettings) -> Result<(), CommandError> {
    write_json(&config_dir.join(SETTINGS_FILE), settings)
}

/// Where todds lives on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    root: PathBuf,
}

impl Layout {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            root: config_dir.join(FOLDER),
        }
    }

    /// Where the todds program is unpacked.
    pub fn install_dir(&self) -> &Path {
        &self.root
    }

    /// The list of folders handed to todds as its input.
    pub fn paths_file(&self) -> PathBuf {
        self.root.join(PATHS_FILE)
    }

    /// The stand-in from [`PROGRAM_VAR`] if set, otherwise the unpacked program.
    pub fn program(&self) -> PathBuf {
        match std::env::var_os(PROGRAM_VAR).filter(|program| !program.is_empty()) {
            Some(program) => program.into(),
            None => self.unpacked_program(),
        }
    }

    /// Where the program lands when todds is installed.
    pub fn unpacked_program(&self) -> PathBuf {
        self.root.join(program_name())
    }

    pub fn is_installed(&self) -> bool {
        self.program().is_file()
    }

    /// The release that was installed, if known.
    pub fn version(&self) -> Option<String> {
        let text = fs::read_to_string(self.root.join(VERSION_FILE)).ok()?;
        Some(text.trim().to_string()).filter(|version| !version.is_empty())
    }

    pub fn save_version(&self, version: &str) -> Result<(), CommandError> {
        let path = self.root.join(VERSION_FILE);
        fs::write(&path, version)
            .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
    }
}

fn program_name() -> &'static str {
    if cfg!(windows) { "todds.exe" } else { "todds" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lives_in_its_own_folder_of_the_config_dir() {
        let layout = Layout::new(Path::new("config"));
        assert_eq!(layout.install_dir(), Path::new("config").join("todds"));
        assert_eq!(
            layout.paths_file(),
            Path::new("config").join("todds").join("paths.txt")
        );
    }

    #[test]
    fn missing_settings_are_the_defaults() {
        let settings = load_settings(Path::new("no-such-config-folder"));
        assert_eq!(settings, ToddsSettings::default());
    }

    #[test]
    fn nothing_is_installed_in_a_missing_folder() {
        let layout = Layout::new(Path::new("no-such-config-folder"));
        assert_eq!(layout.version(), None);
    }
}
