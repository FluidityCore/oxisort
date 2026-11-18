//! Shared Steam installation paths and file formats.
//!
//! Adapted from RimSort app/services/path_autodetect_service.py (GPL-3.0).

pub mod acf;
pub mod art;
pub mod vdf;

use std::fs;
use std::path::{Path, PathBuf};

/// Steam roots that exist on this machine.
pub fn steam_roots() -> Vec<PathBuf> {
    if let Some(root) = std::env::var_os("OXISORT_STEAM_ROOT").filter(|root| !root.is_empty()) {
        return existing_dirs(vec![root.into()]);
    }
    platform_roots()
}

/// The Steam root and each extra library listed in `libraryfolders.vdf`.
pub fn libraries(steam_root: &Path) -> Vec<PathBuf> {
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

/// Finds an installed game by its folder name across the given libraries.
pub fn find_game(libraries: impl IntoIterator<Item = PathBuf>, folder: &str) -> Option<PathBuf> {
    libraries.into_iter().find_map(|library| {
        let game_dir = library.join("steamapps").join("common").join(folder);
        game_dir.is_dir().then_some(game_dir)
    })
}

/// Workshop content for a Steam game directory, if it is in `steamapps/common`.
pub fn workshop_dir(game_dir: &Path, app_id: u32) -> Option<PathBuf> {
    let common = game_dir.parent()?;
    let is_common = common
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("common"));
    let steamapps = common.parent()?;
    is_common.then(|| {
        steamapps
            .join("workshop")
            .join("content")
            .join(app_id.to_string())
    })
}

/// Workshop install-state file for a game's Workshop content directory.
pub fn appworkshop_acf_path(content_dir: &Path, app_id: u32) -> Option<PathBuf> {
    let workshop = content_dir.parent()?.parent()?;
    Some(workshop.join(format!("appworkshop_{app_id}.acf")))
}

/// The `steamapps` folder of a game installed in `steamapps/common`.
pub fn steamapps_dir(game_dir: &Path) -> Option<PathBuf> {
    let common = game_dir.parent()?;
    let steamapps = common.parent()?;
    let named = |dir: &Path, name: &str| {
        dir.file_name()
            .is_some_and(|found| found.eq_ignore_ascii_case(name))
    };
    (named(common, "common") && named(steamapps, "steamapps")).then(|| steamapps.to_path_buf())
}

/// Ids of the games installed in the given libraries (those with an
/// `appmanifest_<id>.acf` in their `steamapps` folder), sorted and without repeats.
pub fn installed_app_ids(libraries: &[PathBuf]) -> Vec<u32> {
    let mut ids: Vec<u32> = libraries
        .iter()
        .filter_map(|library| fs::read_dir(library.join("steamapps")).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| manifest_app_id(&entry.file_name().to_string_lossy()))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn manifest_app_id(file_name: &str) -> Option<u32> {
    file_name
        .strip_prefix("appmanifest_")?
        .strip_suffix(".acf")?
        .parse()
        .ok()
}

/// User home, with the test-only `OXISORT_HOME` override.
pub fn home() -> Option<PathBuf> {
    home_from(std::env::var_os("OXISORT_HOME"))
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
fn platform_roots() -> Vec<PathBuf> {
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
            let path = subkey.get_value::<String, _>(value).ok()?;
            // SteamPath is stored with forward slashes on Windows.
            Some(PathBuf::from(path.replace('/', "\\")))
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn platform_roots() -> Vec<PathBuf> {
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
fn platform_roots() -> Vec<PathBuf> {
    home()
        .map(|home| existing_dirs(vec![home.join("Library/Application Support/Steam")]))
        .unwrap_or_default()
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn platform_roots() -> Vec<PathBuf> {
    Vec::new()
}

// Adapted from RimSort app/windows/missing_mods_panel.py (GPL-3.0).
/// The Steam Workshop search of `app_id` for `text`, e.g. a missing mod's id.
pub fn workshop_search_url(app_id: u32, text: &str) -> String {
    let search = encode_search_text(text);
    format!(
        "https://steamcommunity.com/workshop/browse/?appid={app_id}&searchtext={search}&browsesort=textsearch"
    )
}

/// Percent-encodes everything but unreserved URL characters, for a search
/// query in a URL (the Workshop's, or another site's).
pub fn encode_search_text(text: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_override_wins_and_empty_falls_back() {
        assert_eq!(
            home_from(Some("E:/sandbox/home".into())),
            Some(PathBuf::from("E:/sandbox/home"))
        );
        assert_eq!(
            home_from(Some(std::ffi::OsString::new())),
            std::env::home_dir()
        );
        assert_eq!(home_from(None), std::env::home_dir());
    }

    #[test]
    fn finds_game_across_libraries() {
        let root = std::env::temp_dir().join(format!("oxisort-steam-{}", std::process::id()));
        let library = root.join("library");
        let game = library.join("steamapps").join("common").join("ExampleGame");
        fs::create_dir_all(&game).expect("create game");
        assert_eq!(
            find_game([root.clone(), library], "ExampleGame"),
            Some(game)
        );
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn libraries_include_root_and_vdf_entries() {
        let root = std::env::temp_dir().join(format!("oxisort-steam-vdf-{}", std::process::id()));
        fs::create_dir_all(root.join("steamapps")).expect("create steamapps");
        fs::write(
            root.join("steamapps").join("libraryfolders.vdf"),
            "\"libraryfolders\"\n{\n\"0\"\n{\n\"path\" \"E:\\\\SteamLibrary\"\n}\n}\n",
        )
        .expect("write vdf");
        assert_eq!(
            libraries(&root),
            vec![root.clone(), PathBuf::from(r"E:\SteamLibrary")]
        );
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn steamapps_is_found_only_for_games_in_common() {
        let game = PathBuf::from("lib")
            .join("steamapps")
            .join("common")
            .join("Game");
        assert_eq!(
            steamapps_dir(&game),
            Some(PathBuf::from("lib").join("steamapps"))
        );
        assert_eq!(steamapps_dir(Path::new("games/Game")), None);
        assert_eq!(steamapps_dir(Path::new("lib/other/common/Game")), None);
        assert_eq!(steamapps_dir(Path::new("Game")), None);
    }

    #[test]
    fn lists_installed_games_by_their_manifests() {
        let root = std::env::temp_dir().join(format!("oxisort-steam-apps-{}", std::process::id()));
        let steamapps = root.join("steamapps");
        fs::create_dir_all(&steamapps).expect("create steamapps");
        for name in [
            "appmanifest_400.acf",
            "appmanifest_12.acf",
            "appmanifest_x.acf",
            "other.acf",
        ] {
            fs::write(steamapps.join(name), "").expect("write manifest");
        }
        let libraries = [root.clone(), root.join("missing"), root.clone()];
        assert_eq!(installed_app_ids(&libraries), [12, 400]);
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn workshop_paths_use_app_id() {
        let game = PathBuf::from("library")
            .join("steamapps")
            .join("common")
            .join("ExampleGame");
        let content = workshop_dir(&game, 12345).expect("steam game");
        assert_eq!(
            content,
            PathBuf::from("library")
                .join("steamapps")
                .join("workshop")
                .join("content")
                .join("12345")
        );
        assert_eq!(
            appworkshop_acf_path(&content, 12345),
            Some(
                PathBuf::from("library")
                    .join("steamapps")
                    .join("workshop")
                    .join("appworkshop_12345.acf")
            )
        );
        assert_eq!(workshop_dir(Path::new("games/ExampleGame"), 12345), None);
    }
}
