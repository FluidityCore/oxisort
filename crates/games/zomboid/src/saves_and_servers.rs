//! The saved games and servers that keep a mod list of their own, for the
//! player to pick one: `Saves/<mode>/<save>/mods.txt` and `Server/<name>.ini`.
//!
//! `Saves/Multiplayer/<server>` (a hosted server's world, with
//! `<server>_player` beside it) has no `mods.txt`: it plays its server's
//! list, so only the server is listed.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use oxisort_adapter_kit::scan::folder_name;
use oxisort_core::{OtherList, OtherListKind};

const SAVE_LIST: &str = "mods.txt";
/// The game's own copies in `Server/`, e.g. `__backup__servertest.ini`.
const GAME_BACKUP_PREFIX: &str = "__backup__";

/// The saves and servers in the user folder `user_dir`, newest first.
pub(crate) fn list(user_dir: &Path) -> Vec<OtherList> {
    let mut lists = saves(&user_dir.join("Saves"));
    lists.extend(servers(&user_dir.join("Server")));
    lists.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then_with(|| a.path.cmp(&b.path))
    });
    lists
}

/// Each `<mode>/<save>/` that has its own `mods.txt`.
fn saves(dir: &Path) -> Vec<OtherList> {
    let mut found = Vec::new();
    for mode in subfolders(dir) {
        for save in subfolders(&mode) {
            let path = save.join(SAVE_LIST);
            if path.is_file() {
                found.push(OtherList {
                    kind: OtherListKind::Save,
                    name: folder_name(&save),
                    mode: Some(folder_name(&mode)),
                    modified: last_change(&save),
                    path,
                });
            }
        }
    }
    found
}

/// Each `<name>.ini` but the game's backups. The server's other files
/// (`<name>_SandboxVars.lua`…) and Oxisort's `.bak` copies aren't lists.
fn servers(dir: &Path) -> Vec<OtherList> {
    entries(dir)
        .into_iter()
        .filter(|path| path.is_file() && is_server_list(path))
        .map(|path| OtherList {
            kind: OtherListKind::Server,
            name: path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default(),
            mode: None,
            modified: modified(&path),
            path,
        })
        .collect()
}

fn is_server_list(path: &Path) -> bool {
    let is_ini = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("ini"));
    is_ini && !folder_name(path).starts_with(GAME_BACKUP_PREFIX)
}

/// When a save last changed: the game rewrites the files inside it, which
/// doesn't move the folder's own time.
fn last_change(dir: &Path) -> Option<u64> {
    entries(dir)
        .iter()
        .chain([&dir.to_path_buf()])
        .filter_map(|path| modified(path))
        .max()
}

/// Seconds since the Unix epoch.
fn modified(path: &Path) -> Option<u64> {
    let time = fs::metadata(path).ok()?.modified().ok()?;
    Some(time.duration_since(UNIX_EPOCH).ok()?.as_secs())
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect()
}

fn subfolders(dir: &Path) -> Vec<PathBuf> {
    entries(dir)
        .into_iter()
        .filter(|path| path.is_dir())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::time::{Duration, SystemTime};

    use super::*;
    use crate::test_support::TempDir;

    const LIST: &str = "VERSION = 1,\n\nmods\n{\n    mod = TestA,\n}\n";

    fn names(lists: &[OtherList]) -> Vec<(OtherListKind, Option<&str>, &str)> {
        lists
            .iter()
            .map(|list| (list.kind, list.mode.as_deref(), list.name.as_str()))
            .collect()
    }

    fn touch(path: &Path, from_now: Duration) {
        File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(SystemTime::now() + from_now))
            .expect("set modified");
    }

    #[test]
    fn lists_the_saves_of_each_mode_and_the_servers_but_not_their_other_files() {
        let tmp = TempDir::new("saves-and-servers");
        tmp.write("Saves/Sandbox/Test save/mods.txt", LIST);
        tmp.write("Saves/Sandbox/Test save/map_t.bin", "map");
        tmp.write("Saves/Apocalypse/2026-11-18_11-28-26/mods.txt", LIST);
        // A hosted server's world and the player's side: the server's list plays.
        tmp.write("Saves/Multiplayer/test/map_t.bin", "map");
        tmp.write("Saves/Multiplayer/test_player/serverid.dat", "id");
        fs::create_dir_all(tmp.path().join("Saves/Survivor")).expect("empty mode");
        tmp.write("Server/test.ini", "Mods=TestA\r\n");
        tmp.write("Server/test_SandboxVars.lua", "SandboxVars = {}");
        tmp.write("Server/__backup__test.ini", "Mods=TestOld\r\n");
        tmp.write("Server/test.ini.20261212-101010.bak", "Mods=TestOld\r\n");
        fs::create_dir_all(tmp.path().join("Server/folder.ini")).expect("folder");

        let lists = list(tmp.path());
        let mut found = names(&lists);
        found.sort_by_key(|(_, mode, name)| (*mode, *name));
        assert_eq!(
            found,
            [
                (OtherListKind::Server, None, "test"),
                (
                    OtherListKind::Save,
                    Some("Apocalypse"),
                    "2026-11-18_11-28-26"
                ),
                (OtherListKind::Save, Some("Sandbox"), "Test save"),
            ]
        );
        let server = lists.iter().find(|list| list.kind == OtherListKind::Server);
        assert_eq!(
            server.map(|list| list.path.clone()),
            Some(tmp.path().join("Server/test.ini"))
        );
        assert!(lists.iter().all(|list| list.modified.is_some()));
    }

    #[test]
    fn the_newest_save_or_server_comes_first() {
        let tmp = TempDir::new("saves-and-servers-order");
        tmp.write("Saves/Sandbox/Old/mods.txt", LIST);
        tmp.write("Saves/Sandbox/Played/mods.txt", LIST);
        tmp.write("Saves/Sandbox/Played/map_t.bin", "map");
        tmp.write("Server/test.ini", "Mods=TestA\r\n");
        // Playing rewrites a file inside the save, not the folder itself.
        touch(
            &tmp.path().join("Saves/Sandbox/Played/map_t.bin"),
            Duration::from_secs(120),
        );
        touch(&tmp.path().join("Server/test.ini"), Duration::from_secs(60));

        let order: Vec<String> = list(tmp.path()).into_iter().map(|l| l.name).collect();
        assert_eq!(order, ["Played", "test", "Old"]);
    }

    #[test]
    fn nothing_without_saves_or_servers() {
        let tmp = TempDir::new("saves-and-servers-none");
        assert!(list(tmp.path()).is_empty());
        assert!(list(&tmp.path().join("missing")).is_empty());
    }
}
