//! Finds the Bannerlord install, its module folders and its game version.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, ModRoot};
use oxisort_steam::{find_game, libraries, steam_roots, workshop_dir};
use roxmltree::Document;

/// Bannerlord's Steam app id, also the Workshop content folder name.
pub const STEAM_APP_ID: u32 = 261550;

const GAME_FOLDER: &str = "Mount & Blade II Bannerlord";

/// Label of the game's `Modules` folder, which holds official and local modules.
pub(crate) const LOCAL_SOURCE: &str = "local";

/// Detects a Steam install of Bannerlord on this machine.
pub fn detect() -> Result<GamePaths, AdapterError> {
    let roots = steam_roots();
    let libraries = roots.iter().flat_map(|root| libraries(root));
    let game_dir = find_game(libraries, GAME_FOLDER).ok_or_else(|| {
        AdapterError::GameNotFound("Bannerlord was not found in any Steam library".into())
    })?;
    Ok(paths_for_game(game_dir, configs_dir()))
}

/// Paths for a user-chosen folder. It must contain the official `Native`
/// module to count as Bannerlord.
pub fn from_game_dir(game_dir: &Path) -> Result<GamePaths, AdapterError> {
    if !game_dir.join("Modules/Native/SubModule.xml").is_file() {
        return Err(AdapterError::GameNotFound(format!(
            "{} is not a Bannerlord folder (no Modules/Native/SubModule.xml)",
            game_dir.display()
        )));
    }
    Ok(paths_for_game(game_dir.to_path_buf(), configs_dir()))
}

/// Builds the mod roots for a known game folder: `Modules` (official and
/// local modules together) and, for Steam installs, the Workshop folder.
/// `config_dir` holds `LauncherData.xml`.
pub fn paths_for_game(game_dir: PathBuf, config_dir: Option<PathBuf>) -> GamePaths {
    let mut mod_roots = vec![mod_root(LOCAL_SOURCE, game_dir.join("Modules"))];
    if let Some(workshop) = workshop_dir(&game_dir, STEAM_APP_ID) {
        mod_roots.push(mod_root("workshop", workshop));
    }
    GamePaths {
        game_dir,
        mod_roots,
        config_dir,
    }
}

/// `<Documents>/Mount and Blade II Bannerlord/Configs`, holding `LauncherData.xml`.
fn configs_dir() -> Option<PathBuf> {
    Some(user_dir()?.join("Configs"))
}

/// `<Documents>/Mount and Blade II Bannerlord`: the game's configs and saves.
pub(crate) fn user_dir() -> Option<PathBuf> {
    Some(crate::documents::documents_dir()?.join("Mount and Blade II Bannerlord"))
}

/// `<ProgramData>/Mount and Blade II Bannerlord/logs`, holding `rgl_log_*.txt`.
/// With `OXISORT_HOME` set (tests, e2e) it is under `<home>/ProgramData`.
pub(crate) fn logs_dir() -> Option<PathBuf> {
    let sandbox = std::env::var_os("OXISORT_HOME").filter(|home| !home.is_empty());
    let program_data = match sandbox {
        Some(home) => PathBuf::from(home).join("ProgramData"),
        None => PathBuf::from(std::env::var_os("PROGRAMDATA")?),
    };
    Some(
        program_data
            .join("Mount and Blade II Bannerlord")
            .join("logs"),
    )
}

/// The client folder, holding the executable and `Version.xml`.
pub(crate) fn client_bin(game_dir: &Path) -> PathBuf {
    game_dir.join("bin").join("Win64_Shipping_Client")
}

/// Reads `<Singleplayer Value="v1.4.8"/>` from the client's `Version.xml`.
pub fn game_version(game_dir: &Path) -> Option<String> {
    let text = fs::read_to_string(client_bin(game_dir).join("Version.xml")).ok()?;
    let doc = Document::parse(text.trim_start_matches('\u{feff}')).ok()?;
    doc.descendants()
        .find(|node| node.has_tag_name("Singleplayer"))
        .and_then(|node| node.attribute("Value"))
        .map(|version| version.trim().to_string())
        .filter(|version| !version.is_empty())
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

    #[test]
    fn steam_install_gets_modules_and_workshop_roots() {
        let game = PathBuf::from("lib")
            .join("steamapps/common")
            .join(GAME_FOLDER);
        let paths = paths_for_game(game.clone(), None);
        let labels: Vec<&str> = paths.mod_roots.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, ["local", "workshop"]);
        assert_eq!(paths.mod_roots[0].path, game.join("Modules"));
        assert_eq!(
            paths.mod_roots[1].path,
            PathBuf::from("lib").join("steamapps/workshop/content/261550")
        );
    }

    #[test]
    fn manual_folder_must_contain_native() {
        let tmp = TempDir::new("manual");
        assert!(matches!(
            from_game_dir(tmp.path()),
            Err(AdapterError::GameNotFound(_))
        ));

        tmp.write(
            "Modules/Native/SubModule.xml",
            r#"<Module><Id value="Native"/></Module>"#,
        );
        let paths = from_game_dir(tmp.path()).expect("valid Bannerlord folder");
        assert_eq!(paths.game_dir, tmp.path());
        assert_eq!(paths.mod_roots.len(), 1);
    }

    #[test]
    fn reads_game_version() {
        let tmp = TempDir::new("version");
        assert_eq!(game_version(tmp.path()), None);
        tmp.write(
            "bin/Win64_Shipping_Client/Version.xml",
            "\u{feff}<Version>\n\t<Singleplayer Value=\"v1.4.8\"/>\n</Version>",
        );
        assert_eq!(game_version(tmp.path()).as_deref(), Some("v1.4.8"));
    }
}
