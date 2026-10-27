//! Finds the RimWorld install, its mod folders and its config folder.
//!
//! Adapted from RimSort app/services/path_autodetect_service.py (GPL-3.0)

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, ModRoot};

use oxisort_steam::{find_game, home, libraries, steam_roots, workshop_dir};

/// RimWorld's Steam app id, also the Workshop content folder name.
pub const STEAM_APP_ID: u32 = 294100;

const GAME_FOLDER: &str = "RimWorld";

/// Label of the mod root holding the base game and its expansions.
pub(crate) const OFFICIAL_SOURCE: &str = "official";

/// Executable names, in the order they're tried.
/// Adapted from RimSort app/services/game_layout_service.py (GPL-3.0).
#[cfg(windows)]
const EXECUTABLES: [&str; 3] = ["RimWorldWin64.exe", "RimWorldWin.exe", "RimWorld.exe"];
#[cfg(target_os = "macos")]
const EXECUTABLES: [&str; 2] = ["RimWorldMac.app", "RimWorld.app"];
#[cfg(not(any(windows, target_os = "macos")))]
const EXECUTABLES: [&str; 3] = ["RimWorldLinux", "RimWorldLinux64", "RimWorld"];

/// Detects a Steam install of RimWorld on this machine.
pub fn detect() -> Result<GamePaths, AdapterError> {
    let roots = steam_roots();
    let libraries = roots.iter().flat_map(|root| libraries(root));
    let game_dir = find_game(libraries, GAME_FOLDER).ok_or_else(|| {
        AdapterError::GameNotFound("RimWorld was not found in any Steam library".into())
    })?;
    Ok(paths_for_game(game_dir, config_dir()))
}

/// Paths for a user-chosen folder (e.g. a GOG or manual install). It must
/// contain the official `Data/Core` content to count as RimWorld.
pub fn from_game_dir(game_dir: &Path) -> Result<GamePaths, AdapterError> {
    if !is_rimworld(game_dir) {
        return Err(AdapterError::GameNotFound(format!(
            "{} is not a RimWorld folder (no Data/Core/About/About.xml)",
            game_dir.display()
        )));
    }
    Ok(paths_for_game(game_dir.to_path_buf(), config_dir()))
}

fn is_rimworld(game_dir: &Path) -> bool {
    game_dir.join("Data/Core/About/About.xml").is_file()
}

/// Builds the mod roots for a known game folder: official content, local
/// mods and, for Steam installs, the Workshop folder.
pub fn paths_for_game(game_dir: PathBuf, config_dir: Option<PathBuf>) -> GamePaths {
    let mut mod_roots = vec![
        mod_root(OFFICIAL_SOURCE, game_dir.join("Data")),
        mod_root("local", local_mods_dir(&game_dir)),
    ];
    if let Some(workshop) = workshop_dir(&game_dir, STEAM_APP_ID) {
        mod_roots.push(mod_root("workshop", workshop));
    }
    GamePaths {
        game_dir,
        mod_roots,
        config_dir,
    }
}

pub(super) fn local_mods_dir(game_dir: &Path) -> PathBuf {
    game_dir.join("Mods")
}

/// The first of this platform's executables found in `game_dir`.
pub fn executable(game_dir: &Path) -> Option<PathBuf> {
    EXECUTABLES
        .iter()
        .map(|name| game_dir.join(name))
        .find(|path| path.exists())
}

/// Reads `Version.txt` (e.g. `1.7.4985 rev1269`) and returns `major.minor`.
pub fn game_version(game_dir: &Path) -> Option<String> {
    major_minor(&full_game_version(game_dir)?)
}

/// `Version.txt` as is (e.g. `1.7.4985 rev1269`), the way the game records it in its config.
pub(crate) fn full_game_version(game_dir: &Path) -> Option<String> {
    let text = fs::read_to_string(game_dir.join("Version.txt")).ok()?;
    Some(text.trim().to_string()).filter(|version| !version.is_empty())
}

/// `1.7.4985 rev1269` → `1.7`.
pub fn major_minor(version: &str) -> Option<String> {
    let mut parts = version.split(['.', ' ']);
    let major = parts.next().filter(|p| !p.is_empty())?;
    let minor = parts.next().filter(|p| !p.is_empty())?;
    Some(format!("{major}.{minor}"))
}

fn mod_root(label: &str, path: PathBuf) -> ModRoot {
    ModRoot {
        label: label.into(),
        path,
    }
}

/// Expected config folder. It may not exist if the game was never launched.
fn config_dir() -> Option<PathBuf> {
    let home = home()?;
    let ludeon = Path::new("Ludeon Studios").join("RimWorld by Ludeon Studios");
    let base = if cfg!(windows) {
        home.join("AppData").join("LocalLow").join(ludeon)
    } else if cfg!(target_os = "macos") {
        home.join("Library/Application Support/Rimworld")
    } else {
        home.join(".config/unity3d").join(ludeon)
    };
    Some(base.join("Config"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn executable_is_found_only_when_installed() {
        let tmp = TempDir::new("paths-executable");
        assert_eq!(executable(tmp.path()), None);
        tmp.write(EXECUTABLES[1], "");
        assert_eq!(
            executable(tmp.path()),
            Some(tmp.path().join(EXECUTABLES[1]))
        );
        tmp.write(EXECUTABLES[0], "");
        assert_eq!(
            executable(tmp.path()),
            Some(tmp.path().join(EXECUTABLES[0]))
        );
    }

    #[test]
    fn major_minor_handles_full_version_strings() {
        assert_eq!(major_minor("1.7.4985 rev1269").as_deref(), Some("1.7"));
        assert_eq!(major_minor("1.6").as_deref(), Some("1.6"));
        assert_eq!(major_minor("garbage"), None);
    }

    #[test]
    fn steam_install_gets_official_local_and_workshop_roots() {
        let game = PathBuf::from("lib").join("steamapps/common/RimWorld");
        let paths = paths_for_game(game.clone(), None);
        let labels: Vec<&str> = paths.mod_roots.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, ["official", "local", "workshop"]);
        assert_eq!(
            paths.mod_roots[2].path,
            PathBuf::from("lib").join("steamapps/workshop/content/294100")
        );
    }

    #[test]
    fn non_steam_install_has_no_workshop_root() {
        let paths = paths_for_game(PathBuf::from("Games").join("RimWorld"), None);
        assert_eq!(paths.mod_roots.len(), 2);
    }

    #[test]
    fn manual_folder_must_contain_core() {
        let tmp = TempDir::new("paths-manual");
        assert!(matches!(
            from_game_dir(tmp.path()),
            Err(AdapterError::GameNotFound(_))
        ));

        tmp.write(
            "Data/Core/About/About.xml",
            "<ModMetaData><packageId>ludeon.rimworld</packageId></ModMetaData>",
        );
        let paths = from_game_dir(tmp.path()).expect("valid RimWorld folder");
        assert_eq!(paths.game_dir, tmp.path());
    }

    #[test]
    fn reads_game_version() {
        let tmp = TempDir::new("paths-version");
        tmp.write("Version.txt", "1.6.4633 rev1261\n");
        assert_eq!(game_version(tmp.path()).as_deref(), Some("1.6"));
    }
}
