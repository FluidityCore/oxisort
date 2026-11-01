//! Finds the RimWorld install, its mod folders and its config folder.
//!
//! Adapted from RimSort app/services/path_autodetect_service.py (GPL-3.0)

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, ModRoot};

use oxisort_gog::{GogRegistry, SystemRegistry, install_dirs};
use oxisort_steam::{find_game, home, libraries, steam_roots, workshop_dir};

/// RimWorld's Steam app id, also the Workshop content folder name.
pub const STEAM_APP_ID: u32 = 294100;

const GAME_FOLDER: &str = "RimWorld";

/// Label of the mod root holding the base game and its expansions.
pub(crate) const OFFICIAL_SOURCE: &str = "official";

/// Executable names, in the order they're tried: the RimWorld 1.7 name
/// first, the pre-1.7 names only as a fallback for old installs.
/// Adapted from RimSort app/services/game_layout_service.py (GPL-3.0).
#[cfg(windows)]
const EXECUTABLES: [&str; 3] = ["RimWorld.exe", "RimWorldWin64.exe", "RimWorldWin.exe"];
#[cfg(target_os = "macos")]
const EXECUTABLES: [&str; 2] = ["RimWorld.app", "RimWorldMac.app"];
#[cfg(not(any(windows, target_os = "macos")))]
const EXECUTABLES: [&str; 3] = ["RimWorld", "RimWorldLinux", "RimWorldLinux64"];

/// Detects RimWorld on this machine: a Steam install if there is one,
/// otherwise a GOG Galaxy one.
pub fn detect() -> Result<GamePaths, AdapterError> {
    let roots = steam_roots();
    let steam_libraries = roots.iter().flat_map(|root| libraries(root));
    detect_with(steam_libraries, &SystemRegistry)
}

fn detect_with(
    steam_libraries: impl IntoIterator<Item = PathBuf>,
    gog: &dyn GogRegistry,
) -> Result<GamePaths, AdapterError> {
    let game_dir = find_game(steam_libraries, GAME_FOLDER)
        .or_else(|| install_dirs(gog, is_rimworld).into_iter().next())
        .ok_or_else(|| {
            AdapterError::GameNotFound(
                "RimWorld was not found in any Steam library or GOG Galaxy install".into(),
            )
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
    use oxisort_gog::GogEntry;
    use std::fs;

    #[test]
    fn executable_is_found_only_when_installed() {
        let tmp = TempDir::new("paths-executable");
        assert_eq!(executable(tmp.path()), None);
        tmp.write(EXECUTABLES[1], "");
        assert_eq!(
            executable(tmp.path()),
            Some(tmp.path().join(EXECUTABLES[1]))
        );
    }

    #[test]
    fn new_executable_wins_over_the_old_one() {
        let tmp = TempDir::new("paths-executable-order");
        for name in EXECUTABLES {
            tmp.write(name, "");
        }
        assert_eq!(
            executable(tmp.path()),
            Some(tmp.path().join(EXECUTABLES[0]))
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_prefers_rimworld_exe_over_win64() {
        let tmp = TempDir::new("paths-executable-win");
        tmp.write("RimWorldWin64.exe", "");
        assert_eq!(
            executable(tmp.path()),
            Some(tmp.path().join("RimWorldWin64.exe"))
        );
        tmp.write("RimWorld.exe", "");
        assert_eq!(
            executable(tmp.path()),
            Some(tmp.path().join("RimWorld.exe"))
        );
    }

    struct FakeGog(Vec<GogEntry>);

    impl GogRegistry for FakeGog {
        fn entries(&self) -> Vec<GogEntry> {
            self.0.clone()
        }
    }

    fn gog_game(tmp: &TempDir) -> FakeGog {
        tmp.write("GOG/RimWorld/Data/Core/About/About.xml", "<ModMetaData/>");
        FakeGog(vec![
            GogEntry {
                path: Some(tmp.path().join("GOG/Other")),
                exe: None,
            },
            GogEntry {
                path: Some(tmp.path().join("GOG/RimWorld")),
                exe: None,
            },
        ])
    }

    #[test]
    fn gog_install_is_detected_when_it_looks_like_rimworld() {
        let tmp = TempDir::new("paths-gog");
        let registry = gog_game(&tmp);
        let found = install_dirs(&registry, is_rimworld);
        assert_eq!(found, [tmp.path().join("GOG/RimWorld")]);
    }

    #[test]
    fn gog_is_used_only_when_steam_has_no_rimworld() {
        let tmp = TempDir::new("paths-gog-fallback");
        let registry = gog_game(&tmp);
        let gog_dir = tmp.path().join("GOG/RimWorld");

        let paths = detect_with(Vec::new(), &registry).expect("gog install");
        assert_eq!(paths.game_dir, gog_dir);

        let library = tmp.path().join("steam");
        let steam_dir = library.join("steamapps/common/RimWorld");
        fs::create_dir_all(&steam_dir).expect("create steam game");
        let paths = detect_with([library], &registry).expect("steam install");
        assert_eq!(paths.game_dir, steam_dir);
    }

    #[test]
    fn detection_fails_without_steam_or_gog() {
        let registry = FakeGog(Vec::new());
        assert!(matches!(
            detect_with(Vec::new(), &registry),
            Err(AdapterError::GameNotFound(_))
        ));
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
