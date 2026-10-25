//! Finds the RimWorld install, its mod folders and its config folder.
//!
//! Adapted from RimSort app/services/path_autodetect_service.py (GPL-3.0)

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, ModRoot};

use crate::vdf;

/// RimWorld's Steam app id, also the Workshop content folder name.
pub const STEAM_APP_ID: u32 = 294100;

const GAME_FOLDER: &str = "RimWorld";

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
    let game_dir = steam_roots()
        .iter()
        .flat_map(|root| libraries(root))
        .find_map(|library| game_in_library(&library))
        .ok_or_else(|| {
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
        mod_root("official", game_dir.join("Data")),
        mod_root("local", game_dir.join("Mods")),
    ];
    if let Some(workshop) = workshop_dir(&game_dir) {
        mod_roots.push(mod_root("workshop", workshop));
    }
    GamePaths {
        game_dir,
        mod_roots,
        config_dir,
    }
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
    let text = fs::read_to_string(game_dir.join("Version.txt")).ok()?;
    major_minor(text.trim())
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

/// The Steam root plus every extra library listed in `libraryfolders.vdf`.
fn libraries(steam_root: &Path) -> Vec<PathBuf> {
    let mut libraries = vec![steam_root.to_path_buf()];
    let vdf_path = steam_root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(text) = fs::read_to_string(vdf_path) {
        for path in vdf::library_paths(&text) {
            if !libraries.contains(&path) {
                libraries.push(path);
            }
        }
    }
    libraries
}

fn game_in_library(library: &Path) -> Option<PathBuf> {
    let game_dir = library.join("steamapps").join("common").join(GAME_FOLDER);
    game_dir.is_dir().then_some(game_dir)
}

/// `<library>/steamapps/common/RimWorld` → `<library>/steamapps/workshop/content/294100`.
fn workshop_dir(game_dir: &Path) -> Option<PathBuf> {
    let common = game_dir.parent()?;
    let is_common = common
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("common"));
    let steamapps = common.parent()?;
    is_common.then(|| {
        steamapps
            .join("workshop")
            .join("content")
            .join(STEAM_APP_ID.to_string())
    })
}

/// Test-only override of the user's home, so end-to-end tests never touch the
/// real game config. Unset in normal use.
const HOME_OVERRIDE: &str = "OXISORT_HOME";

fn home() -> Option<PathBuf> {
    home_from(std::env::var_os(HOME_OVERRIDE))
}

fn home_from(override_dir: Option<std::ffi::OsString>) -> Option<PathBuf> {
    override_dir
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(std::env::home_dir)
}

fn existing_dirs(candidates: Vec<PathBuf>) -> Vec<PathBuf> {
    candidates
        .into_iter()
        .filter(|path| path.is_dir())
        .collect()
}

#[cfg(windows)]
fn steam_roots() -> Vec<PathBuf> {
    let mut candidates = registry_steam_paths();
    candidates.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    existing_dirs(candidates)
}

#[cfg(windows)]
fn registry_steam_paths() -> Vec<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let lookups = [
        (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
    ];
    lookups
        .iter()
        .filter_map(|(hive, key, value)| {
            let subkey = RegKey::predef(*hive).open_subkey(key).ok()?;
            subkey.get_value::<String, _>(value).ok()
        })
        // `SteamPath` is stored with forward slashes (e.g. `d:/apps/steam`).
        .map(|path| PathBuf::from(path.replace('/', "\\")))
        .collect()
}

#[cfg(target_os = "linux")]
fn steam_roots() -> Vec<PathBuf> {
    let Some(home) = home() else {
        return Vec::new();
    };
    existing_dirs(vec![
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ])
}

#[cfg(target_os = "macos")]
fn steam_roots() -> Vec<PathBuf> {
    home()
        .map(|home| existing_dirs(vec![home.join("Library/Application Support/Steam")]))
        .unwrap_or_default()
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn steam_roots() -> Vec<PathBuf> {
    Vec::new()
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
    fn home_override_wins_and_empty_falls_back() {
        let custom = std::ffi::OsString::from("E:/sandbox/home");
        assert_eq!(
            home_from(Some(custom)),
            Some(PathBuf::from("E:/sandbox/home"))
        );
        assert_eq!(
            home_from(Some(std::ffi::OsString::new())),
            std::env::home_dir()
        );
        assert_eq!(home_from(None), std::env::home_dir());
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
    fn finds_game_in_library_and_reads_version() {
        let tmp = TempDir::new("paths-library");
        let game = tmp.path().join("steamapps/common/RimWorld");
        tmp.write(
            "steamapps/common/RimWorld/Version.txt",
            "1.6.4633 rev1261\n",
        );

        assert_eq!(game_in_library(tmp.path()), Some(game.clone()));
        assert_eq!(game_version(&game).as_deref(), Some("1.6"));
    }

    #[test]
    fn libraries_include_root_and_vdf_entries() {
        let tmp = TempDir::new("paths-vdf");
        tmp.write(
            "steamapps/libraryfolders.vdf",
            "\"libraryfolders\"\n{\n\"0\"\n{\n\"path\" \"E:\\\\SteamLibrary\"\n}\n}\n",
        );
        assert_eq!(
            libraries(tmp.path()),
            vec![tmp.path().to_path_buf(), PathBuf::from(r"E:\SteamLibrary")]
        );
    }
}
