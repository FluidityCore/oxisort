//! Finds the Factorio install, its user data folder ("write data") and its
//! game version.

use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, ModRoot};
use oxisort_steam::{find_game, home, libraries, steam_roots};

/// Factorio's Steam app id.
pub const STEAM_APP_ID: u32 = 427520;

const GAME_FOLDER: &str = "Factorio";

/// Label of `<game>/data`, where the official mods ship.
pub(crate) const OFFICIAL_SOURCE: &str = "official";
/// Label of `<write data>/mods`, the user's mods.
pub(crate) const LOCAL_SOURCE: &str = "local";

const SYSTEM_WRITE_DATA: &str = "__PATH__system-write-data__";
const EXECUTABLE_DIR: &str = "__PATH__executable__";

/// Detects a Steam install of Factorio on this machine.
pub fn detect() -> Result<GamePaths, AdapterError> {
    let roots = steam_roots();
    let libraries = roots.iter().flat_map(|root| libraries(root));
    let game_dir = find_game(libraries, GAME_FOLDER).ok_or_else(|| {
        AdapterError::GameNotFound("Factorio was not found in any Steam library".into())
    })?;
    Ok(paths_for_game(game_dir, system_write_data()))
}

/// Paths for a user-chosen folder (e.g. a standalone or zip install). It
/// must hold `data/base/info.json` to count as Factorio.
pub fn from_game_dir(game_dir: &Path) -> Result<GamePaths, AdapterError> {
    if !base_info(game_dir).is_file() {
        return Err(AdapterError::GameNotFound(format!(
            "{} is not a Factorio folder (no data/base/info.json)",
            game_dir.display()
        )));
    }
    Ok(paths_for_game(game_dir.to_path_buf(), system_write_data()))
}

/// Mod roots `<game>/data` (official mods) and `<write data>/mods`; the
/// write data folder holds `mods/mod-list.json`. `system_write_data` is the
/// folder the game uses when it keeps its data in the system's user folders.
pub fn paths_for_game(game_dir: PathBuf, system_write_data: Option<PathBuf>) -> GamePaths {
    let write_data = write_data_dir(&game_dir, system_write_data.as_deref());
    let mut mod_roots = vec![mod_root(OFFICIAL_SOURCE, game_dir.join("data"))];
    if let Some(write_data) = &write_data {
        mod_roots.push(mod_root(LOCAL_SOURCE, write_data.join("mods")));
    }
    GamePaths {
        game_dir,
        mod_roots,
        config_dir: write_data,
    }
}

/// The game's version, from `data/base/info.json`.
pub fn game_version(game_dir: &Path) -> Option<String> {
    let text = fs::read_to_string(base_info(game_dir)).ok()?;
    let info: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    info["version"].as_str().map(String::from)
}

/// Where the game keeps its user data. `config-path.cfg` in the game folder
/// says whether that is the system's user folder or the game folder itself,
/// and where `config.ini` is; its `write-data` overrides both.
pub fn write_data_dir(game_dir: &Path, system_write_data: Option<&Path>) -> Option<PathBuf> {
    let cfg = read_settings(&game_dir.join("config-path.cfg"), None);
    let use_system = cfg
        .get("use-system-read-write-data-directories")
        .is_none_or(|value| value == "true");
    let system = if use_system {
        system_write_data?.to_path_buf()
    } else {
        game_dir.to_path_buf()
    };
    let expand = |value: &str| expand(value, &system, game_dir);
    let config_dir = cfg
        .get("config-path")
        .map_or_else(|| system.join("config"), |value| expand(value));
    let ini = read_settings(&config_dir.join("config.ini"), Some("path"));
    Some(
        ini.get("write-data")
            .map_or_else(|| system.clone(), |value| expand(value)),
    )
}

/// `key=value` lines of a file, only those under `[section]` when given.
/// A missing or unreadable file has none.
fn read_settings(path: &Path, section: Option<&str>) -> HashMap<String, String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut current: Option<String> = None;
    let mut settings = HashMap::new();
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = Some(name.trim().to_string());
        } else if let Some((key, value)) = line.split_once('=')
            && !line.starts_with([';', '#'])
            && section.is_none_or(|wanted| current.as_deref() == Some(wanted))
        {
            settings.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    settings
}

/// A path setting with the game's placeholders replaced; relative paths are
/// taken from the game folder.
fn expand(value: &str, system_write_data: &Path, game_dir: &Path) -> PathBuf {
    let executable_dir = game_dir.join("bin").join("x64");
    let text = value
        .replace(SYSTEM_WRITE_DATA, &system_write_data.to_string_lossy())
        .replace(EXECUTABLE_DIR, &executable_dir.to_string_lossy());
    normalize(&game_dir.join(text))
}

/// Resolves `.` and `..` without touching the disk.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

fn base_info(game_dir: &Path) -> PathBuf {
    game_dir.join("data").join("base").join("info.json")
}

/// `%APPDATA%\Factorio` on Windows.
// ponytail: `~/.factorio` on Linux is not verified; check it when Linux is supported.
fn system_write_data() -> Option<PathBuf> {
    let home = home()?;
    if cfg!(windows) {
        Some(home.join("AppData").join("Roaming").join(GAME_FOLDER))
    } else {
        Some(home.join(".factorio"))
    }
}

fn mod_root(label: &str, path: PathBuf) -> ModRoot {
    ModRoot {
        label: label.into(),
        path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    const SYSTEM_CFG: &str = "config-path=__PATH__system-write-data__/config\n\
        use-system-read-write-data-directories=true\n";
    const PORTABLE_CFG: &str = "config-path=__PATH__system-write-data__/config\n\
        use-system-read-write-data-directories=false\n";

    #[test]
    fn system_install_keeps_data_in_the_user_folder() {
        let tmp = TempDir::new("factorio-system");
        let game = tmp.path().join("game");
        let appdata = tmp.path().join("appdata");
        tmp.write("game/config-path.cfg", SYSTEM_CFG);
        assert_eq!(write_data_dir(&game, Some(&appdata)), Some(appdata));
    }

    #[test]
    fn portable_install_keeps_data_in_the_game_folder() {
        let tmp = TempDir::new("factorio-portable");
        let game = tmp.path().join("game");
        tmp.write("game/config-path.cfg", PORTABLE_CFG);
        let appdata = tmp.path().join("appdata");
        assert_eq!(write_data_dir(&game, Some(&appdata)), Some(game.clone()));
        assert_eq!(write_data_dir(&game, None), Some(game));
    }

    #[test]
    fn config_ini_write_data_overrides_the_default() {
        let tmp = TempDir::new("factorio-ini");
        let game = tmp.path().join("game");
        let appdata = tmp.path().join("appdata");
        tmp.write("game/config-path.cfg", SYSTEM_CFG);
        tmp.write(
            "appdata/config/config.ini",
            "; version=12\n[path]\nread-data=__PATH__executable__/../../data\n\
             write-data=__PATH__system-write-data__/../elsewhere\n[other]\nwrite-data=ignored\n",
        );
        assert_eq!(
            write_data_dir(&game, Some(&appdata)),
            Some(tmp.path().join("elsewhere"))
        );
    }

    #[test]
    fn config_path_can_point_at_the_game_folder() {
        let tmp = TempDir::new("factorio-config-path");
        let game = tmp.path().join("game");
        tmp.write(
            "game/config-path.cfg",
            "config-path=__PATH__executable__/../../config\n\
             use-system-read-write-data-directories=true\n",
        );
        tmp.write("game/config/config.ini", "[path]\nwrite-data=my-data\n");
        let appdata = tmp.path().join("appdata");
        assert_eq!(
            write_data_dir(&game, Some(&appdata)),
            Some(game.join("my-data"))
        );
    }

    #[test]
    fn without_config_path_cfg_the_user_folder_is_used() {
        let tmp = TempDir::new("factorio-no-cfg");
        let appdata = tmp.path().join("appdata");
        assert_eq!(write_data_dir(tmp.path(), Some(&appdata)), Some(appdata));
        assert_eq!(write_data_dir(tmp.path(), None), None);
    }

    #[test]
    fn roots_are_the_data_folder_and_the_user_mods() {
        let tmp = TempDir::new("factorio-roots");
        let game = tmp.path().join("game");
        let appdata = tmp.path().join("appdata");
        let paths = paths_for_game(game.clone(), Some(appdata.clone()));
        assert_eq!(
            paths.mod_roots,
            [
                mod_root(OFFICIAL_SOURCE, game.join("data")),
                mod_root(LOCAL_SOURCE, appdata.join("mods")),
            ]
        );
        assert_eq!(paths.config_dir, Some(appdata));
    }

    #[test]
    fn manual_folder_needs_the_base_mod_and_gives_the_version() {
        let tmp = TempDir::new("factorio-manual");
        assert!(matches!(
            from_game_dir(tmp.path()),
            Err(AdapterError::GameNotFound(_))
        ));
        tmp.write(
            "data/base/info.json",
            r#"{"name":"base","version":"2.1.25","title":"Base mod"}"#,
        );
        assert!(from_game_dir(tmp.path()).is_ok());
        assert_eq!(game_version(tmp.path()).as_deref(), Some("2.1.25"));
    }
}
