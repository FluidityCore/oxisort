//! SteamCMD, Valve's command-line Steam client: downloads Workshop items with
//! an anonymous login, so mods can be installed without the Steam client (GOG,
//! DRM-free or manual installs).
//!
//! Adapted from RimSort app/utils/steam/steamcmd/wrapper.py (GPL-3.0).

pub mod install;
pub mod job;
pub mod link;
pub mod script;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::settings::{read_json, write_json};

/// End-to-end tests point this at a stand-in program that prints canned
/// output, so they never talk to the real Steam. Unset in normal use.
const PROGRAM_VAR: &str = "OXISORT_STEAMCMD";

const SETTINGS_FILE: &str = "steamcmd.json";
const DEFAULT_FOLDER: &str = "steamcmd";

/// SteamCMD's options, shared by every game.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SteamCmdSettings {
    /// Folder holding SteamCMD and what it downloads; `None` uses Oxisort's own.
    pub folder: Option<PathBuf>,
    /// Ask SteamCMD to check every downloaded file (slower, repairs bad copies).
    pub validate: bool,
}

pub fn load_settings(config_dir: &Path) -> SteamCmdSettings {
    read_json(&config_dir.join(SETTINGS_FILE))
}

pub fn save_settings(config_dir: &Path, settings: &SteamCmdSettings) -> Result<(), CommandError> {
    write_json(&config_dir.join(SETTINGS_FILE), settings)
}

/// Where SteamCMD and its downloads live on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    root: PathBuf,
}

impl Layout {
    pub fn new(config_dir: &Path, settings: &SteamCmdSettings) -> Self {
        let root = settings
            .folder
            .clone()
            .unwrap_or_else(|| config_dir.join(DEFAULT_FOLDER));
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Where the SteamCMD program is unpacked.
    pub fn install_dir(&self) -> PathBuf {
        self.root.join("install")
    }

    /// SteamCMD's `force_install_dir`: what it downloads goes under here.
    pub fn download_dir(&self) -> PathBuf {
        self.root.join("steam")
    }

    /// Where SteamCMD puts the items it downloaded for `app_id`, one folder per item.
    pub fn content_dir(&self, app_id: u32) -> PathBuf {
        self.download_dir()
            .join("steamapps")
            .join("workshop")
            .join("content")
            .join(app_id.to_string())
    }

    /// SteamCMD's cache of downloaded depots.
    pub fn depot_cache(&self) -> PathBuf {
        self.install_dir().join("depotcache")
    }

    /// The script handed to SteamCMD with `+runscript`.
    pub fn script_path(&self) -> PathBuf {
        self.root.join("download.txt")
    }

    /// The stand-in from [`PROGRAM_VAR`] if set, otherwise the unpacked program.
    pub fn program(&self) -> PathBuf {
        match std::env::var_os(PROGRAM_VAR).filter(|program| !program.is_empty()) {
            Some(program) => program.into(),
            None => self.install_dir().join(program_name()),
        }
    }

    pub fn is_installed(&self) -> bool {
        self.program().is_file()
    }
}

fn program_name() -> &'static str {
    if cfg!(windows) {
        "steamcmd.exe"
    } else {
        "steamcmd.sh"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(folder: Option<&str>) -> Layout {
        let settings = SteamCmdSettings {
            folder: folder.map(PathBuf::from),
            validate: false,
        };
        Layout::new(Path::new("config"), &settings)
    }

    #[test]
    fn defaults_to_a_folder_in_the_config_dir() {
        assert_eq!(layout(None).root(), Path::new("config").join("steamcmd"));
    }

    #[test]
    fn a_chosen_folder_holds_the_program_and_the_downloads() {
        let layout = layout(Some("tools"));
        assert_eq!(layout.install_dir(), Path::new("tools").join("install"));
        assert_eq!(
            layout.content_dir(42),
            Path::new("tools")
                .join("steam")
                .join("steamapps")
                .join("workshop")
                .join("content")
                .join("42")
        );
    }

    #[test]
    fn missing_settings_are_the_defaults() {
        let settings = load_settings(Path::new("no-such-config-folder"));
        assert_eq!(settings, SteamCmdSettings::default());
    }
}
