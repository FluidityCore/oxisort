//! The mods a game's latest saved game was made with, and keeping a save that
//! loads its own list in step with the launched one.

use oxisort_core::{GameAdapter, GamePaths, Mod, SaveFolders};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::active_list::{self, canonical_ids};
use crate::error::CommandError;

/// The most recently modified file directly inside `dir` whose extension is one
/// of `extensions` (compared ignoring case). `None` if the folder is missing,
/// can't be read or has no such file.
pub fn latest_save(dir: &Path, extensions: &[&str]) -> Option<PathBuf> {
    newest_files(dir, 1, |path| has_extension(path, extensions))
        .into_iter()
        .next()
}

/// The `count` most recently modified files directly inside `dir` that
/// `wanted` accepts, newest first (ties by name). Empty if the folder is
/// missing or can't be read.
pub fn newest_files(dir: &Path, count: usize, wanted: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut saves: Vec<_> = entries
        .filter_map(Result::ok)
        .filter(|entry| wanted(&entry.path()))
        .filter_map(|entry| {
            let meta = entry.metadata().ok().filter(fs::Metadata::is_file)?;
            Some((meta.modified().ok()?, entry.path()))
        })
        .collect();
    saves.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    saves
        .into_iter()
        .take(count)
        .map(|(_, path)| path)
        .collect()
}

/// The `count` most recently modified folders `depth` levels inside `dir`,
/// newest first (ties by path): the saves of a game that keeps one per folder.
pub fn newest_folders(dir: &Path, depth: usize, count: usize) -> Vec<PathBuf> {
    let mut level = vec![dir.to_path_buf()];
    for _ in 0..depth {
        level = level.iter().flat_map(|parent| subfolders(parent)).collect();
    }
    let mut saves: Vec<_> = level
        .into_iter()
        .filter_map(|path| Some((last_change(&path)?, path)))
        .collect();
    saves.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    saves
        .into_iter()
        .take(count)
        .map(|(_, path)| path)
        .collect()
}

/// When a save folder last changed: a folder's own time only moves when entries
/// are added or removed, so the files directly inside count too (a save
/// rewritten in place).
fn last_change(dir: &Path) -> Option<std::time::SystemTime> {
    let own = fs::metadata(dir).ok()?.modified().ok()?;
    let files = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.metadata().ok()?.modified().ok());
    files.chain([own]).max()
}

fn subfolders(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

/// The file listing the mods of the game's latest save, if there is one.
fn latest_mod_list(paths: &GamePaths, adapter: &dyn GameAdapter) -> Option<PathBuf> {
    let dir = adapter.saves_dir(paths)?;
    match adapter.save_folders() {
        Some(folders) => latest_folder_list(&dir, folders, adapter.continued_save(paths)),
        None => latest_save(&dir, adapter.save_filter().extensions),
    }
}

/// The mod list of the save the game continues, if it records one that has
/// its list, else of the newest save that has one: a save without (a
/// multiplayer session's) doesn't hide an older one.
fn latest_folder_list(
    dir: &Path,
    folders: SaveFolders,
    continued: Option<PathBuf>,
) -> Option<PathBuf> {
    let list = |save: PathBuf| Some(save.join(folders.mod_list)).filter(|path| path.is_file());
    continued.and_then(list).or_else(|| {
        newest_folders(dir, folders.depth, usize::MAX)
            .into_iter()
            .find_map(list)
    })
}

/// The latest save's list, for games whose saves load their own when continued.
fn own_list(paths: &GamePaths, adapter: &dyn GameAdapter) -> Option<PathBuf> {
    adapter
        .save_folders()
        .and_then(|_| latest_mod_list(paths, adapter))
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extensions
                .iter()
                .any(|wanted| wanted.eq_ignore_ascii_case(extension))
        })
}

/// The mods of a game's latest saved game.
#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct LatestSave {
    /// Ids in the order the save lists them.
    pub ids: Vec<String>,
    /// The ids the save has with another version than the installed mod's.
    pub changed: Vec<String>,
}

/// The mods of the game's latest save, compared with the installed `mods`.
/// `None` if there is no save.
pub fn latest_save_mods(
    paths: &GamePaths,
    adapter: &dyn GameAdapter,
    mods: &[Mod],
) -> Result<Option<LatestSave>, CommandError> {
    let Some(path) = latest_mod_list(paths, adapter) else {
        return Ok(None);
    };
    let bytes = read_bytes(&path)?;
    Ok(Some(LatestSave {
        ids: canonical_ids(adapter, &adapter.parse_save_list(&bytes)?),
        changed: canonical_ids(adapter, &adapter.save_version_changes(&bytes, mods)),
    }))
}

/// The latest save that loads its own mod list when continued, named from the
/// saves folder (e.g. `Sandbox/My save`), if that list isn't the one the
/// launch publishes: instance `key`'s saved list. `None` when the game's saves
/// keep no list of their own, none has one, or there is no list to launch.
pub fn differing_save(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
) -> Result<Option<String>, CommandError> {
    let (Some(dir), Some(list)) = (adapter.saves_dir(paths), own_list(paths, adapter)) else {
        return Ok(None);
    };
    // Without a list to launch, the launch leaves the game's own list alone.
    let Some(launched) = active_list::load(base, key, adapter, paths)? else {
        return Ok(None);
    };
    let saved = canonical_ids(adapter, &read_save_list(&list, adapter)?);
    Ok((saved != launched).then(|| save_name(&dir, &list)))
}

/// Writes instance `key`'s saved list, the one the launch publishes, into the
/// latest save that loads its own, keeping a backup of that save's list.
pub fn write_launched_list(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    mods: &[Mod],
) -> Result<(), CommandError> {
    let list = own_list(paths, adapter)
        .ok_or_else(|| CommandError::Unavailable("no save keeps its own mod list".into()))?;
    let launched = active_list::load(base, key, adapter, paths)?
        .ok_or_else(|| CommandError::Unavailable("there is no list to launch".into()))?;
    adapter.write_other_list(&list, &adapter.mod_list_ids(&launched, mods), mods)?;
    Ok(())
}

/// The save holding `list`, relative to the saves folder `dir`, `/`-separated.
fn save_name(dir: &Path, list: &Path) -> String {
    let save = list.parent().unwrap_or(list);
    let relative = save.strip_prefix(dir).unwrap_or(save);
    let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}

/// Mod ids of the save (or save's list file) at `path`, as the file lists them.
/// Read as bytes: some games' saves are binary.
pub fn read_save_list(path: &Path, adapter: &dyn GameAdapter) -> Result<Vec<String>, CommandError> {
    Ok(adapter.parse_save_list(&read_bytes(path)?)?)
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, CommandError> {
    fs::read(path).map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::time::{Duration, SystemTime};

    use oxisort_rimworld::RimWorld;

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-saves-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn write(dir: &Path, name: &str, age_secs: u64) {
        write_with(dir, name, name, age_secs);
    }

    fn write_with(dir: &Path, name: &str, content: &str, age_secs: u64) {
        let path = dir.join(name);
        fs::write(&path, content).expect("write save");
        let time = SystemTime::now() - Duration::from_secs(age_secs);
        File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(time))
            .expect("set modified");
    }

    /// Paths of a game in `root`, with the saves folder `adapter` gives them created.
    fn game_with_saves(root: &Path, adapter: &dyn GameAdapter) -> (GamePaths, PathBuf) {
        let paths = GamePaths {
            game_dir: root.join("game"),
            mod_roots: Vec::new(),
            config_dir: Some(root.join("Config")),
        };
        let saves = adapter.saves_dir(&paths).expect("saves folder");
        fs::create_dir_all(&saves).expect("create saves");
        (paths, saves)
    }

    fn zomboid_list(ids: &[&str]) -> String {
        let entries: String = ids.iter().map(|id| format!("    mod = {id},\n")).collect();
        format!("VERSION = 1,\n\nmods\n{{\n{entries}}}\n\nmaps\n{{\n}}\n")
    }

    /// A Zomboid save folder `save` (`<mode>/<name>`) last changed `offset_secs`
    /// from now, with a `mods.txt` listing `ids` unless they are `None`.
    fn zomboid_save(saves: &Path, save: &str, ids: Option<&[&str]>, offset_secs: i64) {
        let dir = saves.join(save);
        fs::create_dir_all(&dir).expect("create save");
        let file = match ids {
            Some(ids) => write_text(&dir.join("mods.txt"), &zomboid_list(ids)),
            None => write_text(&dir.join("players.db"), "players"),
        };
        let time = if offset_secs < 0 {
            SystemTime::now() - Duration::from_secs(offset_secs.unsigned_abs())
        } else {
            SystemTime::now() + Duration::from_secs(offset_secs.unsigned_abs())
        };
        file.set_modified(time).expect("set modified");
    }

    fn write_text(path: &Path, text: &str) -> File {
        fs::write(path, text).expect("write file");
        File::options().write(true).open(path).expect("open file")
    }

    #[test]
    fn a_game_with_a_folder_per_save_reads_the_newest_one() {
        let root = temp_dir("folders");
        let (paths, dir) = game_with_saves(&root, &oxisort_zomboid::Zomboid);
        // Each save folder gets its mods.txt as it is created, so the later one is newer.
        for (save, id) in [("Sandbox/Old", "TestOld"), ("Apocalypse/New", "TestNew")] {
            fs::create_dir_all(dir.join(save)).expect("create save");
            fs::write(dir.join(save).join("mods.txt"), zomboid_list(&[id])).expect("write list");
        }
        fs::write(dir.join("notes.txt"), "not a save").expect("write file");
        assert_eq!(
            newest_folders(&dir, 2, 5),
            [dir.join("Apocalypse/New"), dir.join("Sandbox/Old")]
        );
        // Rewriting a file in place doesn't touch its folder's time, but still counts.
        let future = SystemTime::now() + Duration::from_secs(60);
        File::options()
            .write(true)
            .open(dir.join("Sandbox/Old/mods.txt"))
            .and_then(|file| file.set_modified(future))
            .expect("set modified");
        assert_eq!(newest_folders(&dir, 2, 1), [dir.join("Sandbox/Old")]);
        let mods = latest_save_mods(&paths, &oxisort_zomboid::Zomboid, &[]).expect("readable");
        assert_eq!(mods.map(|save| save.ids), Some(vec!["TestOld".to_string()]));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_newer_save_without_a_mod_list_doesnt_hide_an_older_one() {
        let root = temp_dir("multiplayer");
        let (paths, saves) = game_with_saves(&root, &oxisort_zomboid::Zomboid);
        zomboid_save(&saves, "Sandbox/Test save", Some(&["TestA"]), -60);
        zomboid_save(&saves, "Multiplayer/Test server", None, 60);
        let mods = latest_save_mods(&paths, &oxisort_zomboid::Zomboid, &[]).expect("readable");
        assert_eq!(mods.map(|save| save.ids), Some(vec!["TestA".to_string()]));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn the_save_the_game_continues_wins_over_a_newer_one() {
        let root = temp_dir("continued");
        let (paths, saves) = game_with_saves(&root, &oxisort_zomboid::Zomboid);
        zomboid_save(&saves, "Sandbox/Continued", Some(&["TestOld"]), -60);
        zomboid_save(&saves, "Apocalypse/Newer", Some(&["TestNew"]), 60);
        let latest = root.join("Config").join("latestSave.ini");
        fs::write(&latest, "Continued\r\nSandbox\r\n").expect("write record");
        let mods = latest_save_mods(&paths, &oxisort_zomboid::Zomboid, &[]).expect("readable");
        assert_eq!(mods.map(|save| save.ids), Some(vec!["TestOld".to_string()]));
        // A save that is gone leaves the newest one.
        fs::write(&latest, "Deleted\r\nSandbox\r\n").expect("write record");
        let mods = latest_save_mods(&paths, &oxisort_zomboid::Zomboid, &[]).expect("readable");
        assert_eq!(mods.map(|save| save.ids), Some(vec!["TestNew".to_string()]));
        let _ = fs::remove_dir_all(root);
    }

    fn strings(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn names_the_latest_save_only_when_its_own_list_differs_from_the_launched_one() {
        let root = temp_dir("differing");
        let base = root.join("oxisort");
        let zomboid = oxisort_zomboid::Zomboid;
        let (paths, saves) = game_with_saves(&root, &zomboid);
        crate::active_list::assign(&base, "zomboid", strings(&["TestA", "TestB"])).expect("list");
        let differing = || differing_save(&base, "zomboid", &zomboid, &paths).expect("readable");
        assert_eq!(differing(), None, "no saves");
        zomboid_save(&saves, "Sandbox/Test save", Some(&["TestA", "TestB"]), -60);
        assert_eq!(differing(), None, "the same list");
        zomboid_save(&saves, "Sandbox/Test save", Some(&["TestB", "TestA"]), -60);
        assert_eq!(differing(), Some("Sandbox/Test save".to_string()));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_game_whose_saves_keep_no_own_list_never_differs() {
        let root = temp_dir("differing-rimworld");
        let base = root.join("oxisort");
        let (paths, saves) = game_with_saves(&root, &RimWorld);
        crate::active_list::assign(&base, "rimworld", strings(&["core.mod"])).expect("list");
        write_with(&saves, "new.rws", &save_xml(&["other.mod"]), 5);
        let differing = differing_save(&base, "rimworld", &RimWorld, &paths).expect("readable");
        assert_eq!(differing, None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn writing_the_launched_list_into_the_save_backs_up_its_own() {
        let root = temp_dir("write-save");
        let base = root.join("oxisort");
        let zomboid = oxisort_zomboid::Zomboid;
        let (paths, saves) = game_with_saves(&root, &zomboid);
        crate::active_list::assign(&base, "zomboid", strings(&["TestA", "TestB"])).expect("list");
        zomboid_save(&saves, "Sandbox/Test save", Some(&["TestOld"]), -60);
        write_launched_list(&base, "zomboid", &zomboid, &paths, &[]).expect("written");
        let save = saves.join("Sandbox/Test save");
        let written = fs::read_to_string(save.join("mods.txt")).expect("list");
        assert_eq!(written, zomboid_list(&["TestA", "TestB"]));
        let backups = fs::read_dir(&save).expect("save").count();
        assert_eq!(backups, 2, "mods.txt and its backup");
        let differing = differing_save(&base, "zomboid", &zomboid, &paths).expect("readable");
        assert_eq!(differing, None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn writing_without_a_save_that_keeps_its_own_list_is_unavailable() {
        let root = temp_dir("write-no-save");
        let base = root.join("oxisort");
        let (paths, _) = game_with_saves(&root, &oxisort_zomboid::Zomboid);
        crate::active_list::assign(&base, "zomboid", strings(&["TestA"])).expect("list");
        let written = write_launched_list(&base, "zomboid", &oxisort_zomboid::Zomboid, &paths, &[]);
        assert!(matches!(written, Err(CommandError::Unavailable(_))));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn without_a_list_to_launch_a_save_neither_differs_nor_is_emptied() {
        let root = temp_dir("no-launched-list");
        let base = root.join("oxisort");
        let zomboid = oxisort_zomboid::Zomboid;
        let (paths, saves) = game_with_saves(&root, &zomboid);
        zomboid_save(&saves, "Sandbox/Test save", Some(&["TestA"]), -60);
        let differing = differing_save(&base, "zomboid", &zomboid, &paths).expect("readable");
        assert_eq!(differing, None);
        let written = write_launched_list(&base, "zomboid", &zomboid, &paths, &[]);
        assert!(matches!(written, Err(CommandError::Unavailable(_))));
        let list = fs::read_to_string(saves.join("Sandbox/Test save/mods.txt")).expect("list");
        assert_eq!(list, zomboid_list(&["TestA"]));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn picks_the_most_recently_modified_save() {
        let dir = temp_dir("newest");
        write(&dir, "old.rws", 300);
        write(&dir, "newest.RWS", 10);
        write(&dir, "middle.rws", 100);
        write(&dir, "notes.txt", 1);
        fs::create_dir(dir.join("folder.rws")).expect("create folder");
        assert_eq!(
            latest_save(&dir, &["rws"]),
            Some(dir.join("newest.RWS")),
            "the newest save wins whatever its name or extension case"
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn picks_the_n_newest_files_newest_first() {
        let dir = temp_dir("n-newest");
        write(&dir, "old.rws", 300);
        write(&dir, "newest.rws", 10);
        write(&dir, "middle.RWS", 100);
        write(&dir, "notes.txt", 1);
        fs::create_dir(dir.join("folder.rws")).expect("create folder");
        let any = |_: &Path| true;
        assert_eq!(
            newest_files(&dir, 2, any),
            [dir.join("notes.txt"), dir.join("newest.rws")]
        );
        let saves = |path: &Path| has_extension(path, &["rws"]);
        assert_eq!(
            newest_files(&dir, 2, saves),
            [dir.join("newest.rws"), dir.join("middle.RWS")]
        );
        assert_eq!(newest_files(&dir, 10, saves).len(), 3);
        assert!(newest_files(&dir, 0, saves).is_empty());
        assert!(newest_files(&dir.join("missing"), 2, saves).is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn no_save_in_an_empty_or_missing_folder() {
        let dir = temp_dir("empty");
        assert_eq!(latest_save(&dir, &["rws"]), None);
        write(&dir, "notes.txt", 1);
        assert_eq!(latest_save(&dir, &["rws"]), None);
        assert_eq!(latest_save(&dir.join("missing"), &["rws"]), None);
        let _ = fs::remove_dir_all(dir);
    }

    fn save_xml(ids: &[&str]) -> String {
        let items: String = ids.iter().map(|id| format!("<li>{id}</li>")).collect();
        format!("<savegame><meta><modIds>{items}</modIds></meta></savegame>")
    }

    #[test]
    fn reads_the_mod_ids_of_the_newest_save() {
        let root = temp_dir("mods");
        let (paths, dir) = game_with_saves(&root, &RimWorld);
        write_with(&dir, "old.rws", &save_xml(&["old.mod"]), 100);
        write_with(&dir, "new.rws", &save_xml(&["Core.Mod", "other.mod"]), 5);
        let found = latest_save_mods(&paths, &RimWorld, &[]).expect("save is readable");
        assert_eq!(
            found,
            Some(LatestSave {
                ids: vec!["core.mod".to_string(), "other.mod".into()],
                changed: Vec::new(),
            })
        );
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(
            latest_save_mods(&paths, &RimWorld, &[]).expect("no save is not an error"),
            None
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reads_the_modules_of_the_newest_binary_save() {
        let root = temp_dir("binary");
        let bannerlord = oxisort_bannerlord::Bannerlord;
        let (paths, dir) = game_with_saves(&root, &bannerlord);
        let save = |list: &str| {
            let json = format!(r#"{{"List":{{{list}}}}}"#);
            let length = u32::try_from(json.len()).expect("small header");
            let mut bytes = length.to_le_bytes().to_vec();
            bytes.extend_from_slice(json.as_bytes());
            bytes.extend_from_slice(&[0x00, 0xff, 0x8b]);
            bytes
        };
        let write_save = |name: &str, bytes: Vec<u8>, age_secs: u64| {
            fs::write(dir.join(name), bytes).expect("write save");
            let time = SystemTime::now() - Duration::from_secs(age_secs);
            File::options()
                .write(true)
                .open(dir.join(name))
                .and_then(|file| file.set_modified(time))
                .expect("set modified");
        };
        write_save("old.sav", save(r#""Modules":"TestOld""#), 100);
        write_save(
            "new.sav",
            save(
                r#""Modules":"TestModA;Test Mod With Spaces","Module_TestModA":"v1.0.0.0","Module_Test Mod With Spaces":"v2.0.0.0""#,
            ),
            10,
        );
        // Newer, but not a save.
        write(&dir, "LauncherData.xml", 1);
        let mods = bannerlord_modules(&paths.game_dir);
        let found = latest_save_mods(&paths, &bannerlord, &mods).expect("save is readable");
        assert_eq!(
            found,
            Some(LatestSave {
                ids: vec!["TestModA".to_string(), "Test Mod With Spaces".into()],
                changed: vec!["Test Mod With Spaces".to_string()],
            })
        );
        write_save("new.sav", vec![0x40, 0x00], 10);
        assert!(latest_save_mods(&paths, &bannerlord, &mods).is_err());
        let _ = fs::remove_dir_all(root);
    }

    /// Bannerlord modules installed in `game`, with the version the save has
    /// for the first and a newer one for the second.
    fn bannerlord_modules(game: &Path) -> Vec<Mod> {
        for (id, version) in [("TestModA", "v1.0.0"), ("Test Mod With Spaces", "v2.1.0")] {
            let module = game.join("Modules").join(id);
            fs::create_dir_all(&module).expect("create module");
            let xml = format!(r#"<Module><Id value="{id}"/><Version value="{version}"/></Module>"#);
            fs::write(module.join("SubModule.xml"), xml).expect("write module");
        }
        oxisort_bannerlord::scan(&oxisort_bannerlord::paths_for_game(game.into(), None)).mods
    }

    #[test]
    fn a_save_without_a_mod_list_is_an_error() {
        let root = temp_dir("broken");
        let (paths, dir) = game_with_saves(&root, &RimWorld);
        write_with(&dir, "broken.rws", "<savegame />", 5);
        assert!(latest_save_mods(&paths, &RimWorld, &[]).is_err());
        let _ = fs::remove_dir_all(root);
    }
}
