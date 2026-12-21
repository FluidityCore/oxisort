//! Finds the Project Zomboid install, its mod folders and its game version.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, InstanceData, ModRoot};
use oxisort_steam::{find_game, home, libraries, steam_roots, workshop_dir};

/// Project Zomboid's Steam app id, also the Workshop content folder name.
pub const STEAM_APP_ID: u32 = 108600;

const GAME_FOLDER: &str = "ProjectZomboid";

/// Label of `~/Zomboid/mods`, the user's local mods.
pub(crate) const LOCAL_SOURCE: &str = "local";
pub(crate) const WORKSHOP_SOURCE: &str = "workshop";

/// Detects a Steam install of Project Zomboid on this machine.
pub fn detect() -> Result<GamePaths, AdapterError> {
    let roots = steam_roots();
    let libraries = roots.iter().flat_map(|root| libraries(root));
    let game_dir = find_game(libraries, GAME_FOLDER).ok_or_else(|| {
        AdapterError::GameNotFound("Project Zomboid was not found in any Steam library".into())
    })?;
    Ok(paths_for_game(game_dir, user_dir()))
}

/// Paths for a user-chosen folder. It must contain the game's `media/lua`
/// folder to count as Project Zomboid.
// ponytail: Windows layout; on Linux and macOS `media` sits deeper, check it when those are supported.
pub fn from_game_dir(game_dir: &Path) -> Result<GamePaths, AdapterError> {
    if !game_dir.join("media").join("lua").is_dir() {
        return Err(AdapterError::GameNotFound(format!(
            "{} is not a Project Zomboid folder (no media/lua)",
            game_dir.display()
        )));
    }
    Ok(paths_for_game(game_dir.to_path_buf(), user_dir()))
}

/// Builds the mod roots: `<user_dir>/mods` (local mods) and, for Steam
/// installs, the Workshop folder. `user_dir` is `~/Zomboid`, which also
/// holds `mods/default.txt` (#52), saves and servers (#53).
pub fn paths_for_game(game_dir: PathBuf, user_dir: Option<PathBuf>) -> GamePaths {
    let mut mod_roots = Vec::new();
    if let Some(user_dir) = &user_dir {
        mod_roots.push(mod_root(LOCAL_SOURCE, user_dir.join("mods")));
    }
    if let Some(workshop) = workshop_dir(&game_dir, STEAM_APP_ID) {
        mod_roots.push(mod_root(WORKSHOP_SOURCE, workshop));
    }
    GamePaths {
        game_dir,
        mod_roots,
        config_dir: user_dir,
    }
}

/// The version the game wrote to `<user_dir>/version.txt` on its last run,
/// e.g. `42.21.0` from `42.21.0 4a0e9546ec`. `None` before the first run.
pub fn game_version(user_dir: &Path) -> Option<String> {
    let text = fs::read_to_string(user_dir.join("version.txt")).ok()?;
    text.split_whitespace().next().map(String::from)
}

/// The game's code, which every update replaces. The version is compiled
/// into it, so it can't be read from the installation.
const GAME_JAR: &str = "projectzomboid.jar";

/// Whether the game updated after its last run in `user_dir`: then
/// [`game_version`] gives the version from before the update.
pub(crate) fn version_outdated(game_dir: &Path, user_dir: &Path) -> bool {
    let modified = |path: PathBuf| fs::metadata(path).and_then(|meta| meta.modified()).ok();
    let written = modified(user_dir.join("version.txt"));
    modified(game_dir.join(GAME_JAR))
        .zip(written)
        .is_some_and(|(updated, written)| updated > written)
}

/// The game empties `default.txt` on its first run in a folder without this
/// marker (checked on 42.22.2), so a copied list needs it too.
const RESET_MODS_MARKER: &str = "reset-mods-42_00.txt";

/// A private `~/Zomboid` for an instance. With `-cachedir=<folder>` the game
/// keeps everything there: local mods in `mods/`, `mods/default.txt`, saves,
/// logs and `version.txt` (checked on 42.22.2).
pub(crate) fn instance_data(data_dir: &Path) -> InstanceData {
    let mods = Path::new("mods");
    InstanceData {
        config_dir: data_dir.to_path_buf(),
        launch_args: vec![format!("-cachedir={}", data_dir.display())],
        seed_files: vec![
            mods.join("default.txt"),
            mods.join(RESET_MODS_MARKER),
            "options.ini".into(),
        ],
        mod_roots: vec![mod_root(LOCAL_SOURCE, data_dir.join("mods"))],
    }
}

fn user_dir() -> Option<PathBuf> {
    home().map(|home| home.join("Zomboid"))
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
    fn an_instance_keeps_local_mods_and_the_list_in_its_own_folder() {
        let data = PathBuf::from("instance data");
        let layout = instance_data(&data);
        assert_eq!(layout.config_dir, data);
        assert_eq!(layout.launch_args, ["-cachedir=instance data"]);
        assert_eq!(
            layout.mod_roots,
            [mod_root(LOCAL_SOURCE, data.join("mods"))]
        );
        for name in ["default.txt", RESET_MODS_MARKER] {
            assert!(layout.seed_files.contains(&Path::new("mods").join(name)));
        }
    }

    #[test]
    fn steam_install_gets_local_and_workshop_roots() {
        let game = PathBuf::from("lib")
            .join("steamapps/common")
            .join(GAME_FOLDER);
        let user = PathBuf::from("home").join("Zomboid");
        let paths = paths_for_game(game, Some(user.clone()));
        let labels: Vec<&str> = paths.mod_roots.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, ["local", "workshop"]);
        assert_eq!(paths.mod_roots[0].path, user.join("mods"));
        assert_eq!(
            paths.mod_roots[1].path,
            PathBuf::from("lib").join("steamapps/workshop/content/108600")
        );
        assert_eq!(paths.config_dir, Some(user));
    }

    #[test]
    fn manual_folder_must_contain_media_lua() {
        let tmp = TempDir::new("manual");
        assert!(matches!(
            from_game_dir(tmp.path()),
            Err(AdapterError::GameNotFound(_))
        ));
        tmp.write("media/lua/shared/readme.txt", "test");
        let paths = from_game_dir(tmp.path()).expect("valid Project Zomboid folder");
        assert_eq!(paths.game_dir, tmp.path());
    }

    #[test]
    fn reads_game_version() {
        let tmp = TempDir::new("version");
        assert_eq!(game_version(tmp.path()), None);
        tmp.write("version.txt", "42.21.0 abc123\nrevision=abc123\n");
        assert_eq!(game_version(tmp.path()).as_deref(), Some("42.21.0"));
    }

    #[test]
    fn version_txt_older_than_the_game_code_is_outdated() {
        let tmp = TempDir::new("updated");
        tmp.write("game/projectzomboid.jar", "test");
        tmp.write("user/version.txt", "42.22.2 test");
        let (game, user) = (tmp.path().join("game"), tmp.path().join("user"));
        let set_modified = |path: PathBuf, ago: u64| {
            let time = std::time::SystemTime::now() - std::time::Duration::from_secs(ago);
            let file = fs::File::options()
                .write(true)
                .open(path)
                .expect("fixture file");
            file.set_modified(time).expect("settable time");
        };
        set_modified(user.join("version.txt"), 86_400);
        assert!(version_outdated(&game, &user));
        assert!(!version_outdated(&game, &tmp.path().join("never-ran")));
        set_modified(game.join("projectzomboid.jar"), 2 * 86_400);
        assert!(!version_outdated(&game, &user));
    }
}
