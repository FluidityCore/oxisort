//! The mods a game's latest saved game was made with.

use oxisort_core::GameAdapter;
use std::fs;
use std::path::{Path, PathBuf};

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

/// The file listing the mods of the latest save in `dir`, if there is one.
fn latest_mod_list(dir: &Path, adapter: &dyn GameAdapter) -> Option<PathBuf> {
    match adapter.save_folders() {
        Some(folders) => newest_folders(dir, folders.depth, 1)
            .into_iter()
            .next()
            .map(|save| save.join(folders.mod_list))
            .filter(|path| path.is_file()),
        None => latest_save(dir, adapter.save_filter().extensions),
    }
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

/// Mod ids of the latest save in `dir`, in the order the save lists them.
/// `None` if there is no save.
pub fn latest_save_mods(
    dir: &Path,
    adapter: &dyn GameAdapter,
) -> Result<Option<Vec<String>>, CommandError> {
    let Some(path) = latest_mod_list(dir, adapter) else {
        return Ok(None);
    };
    Ok(Some(
        read_save_list(&path, adapter)?
            .iter()
            .map(|id| adapter.canonical_mod_id(id))
            .collect(),
    ))
}

/// Mod ids of the save (or save's list file) at `path`, as the file lists them.
/// Read as bytes: some games' saves are binary.
pub fn read_save_list(path: &Path, adapter: &dyn GameAdapter) -> Result<Vec<String>, CommandError> {
    let bytes = fs::read(path)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))?;
    Ok(adapter.parse_save_list(&bytes)?)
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

    #[test]
    fn a_game_with_a_folder_per_save_reads_the_newest_one() {
        let dir = temp_dir("folders");
        let list = |id: &str| {
            format!(
                "VERSION = 1,

mods
{{
    mod = {id},
}}
"
            )
        };
        // Each save folder gets its mods.txt as it is created, so the later one is newer.
        for (save, id) in [("Sandbox/Old", "TestOld"), ("Apocalypse/New", "TestNew")] {
            fs::create_dir_all(dir.join(save)).expect("create save");
            fs::write(dir.join(save).join("mods.txt"), list(id)).expect("write list");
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
        let mods = latest_save_mods(&dir, &oxisort_zomboid::Zomboid).expect("readable");
        assert_eq!(mods, Some(vec!["TestOld".to_string()]));
        let _ = fs::remove_dir_all(dir);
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
        let dir = temp_dir("mods");
        write_with(&dir, "old.rws", &save_xml(&["old.mod"]), 100);
        write_with(&dir, "new.rws", &save_xml(&["Core.Mod", "other.mod"]), 5);
        let ids = latest_save_mods(&dir, &RimWorld).expect("save is readable");
        assert_eq!(ids, Some(vec!["core.mod".to_string(), "other.mod".into()]));
        assert_eq!(
            latest_save_mods(&dir.join("missing"), &RimWorld).expect("no save is not an error"),
            None
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn reads_the_modules_of_the_newest_binary_save() {
        let dir = temp_dir("binary");
        let save = |modules: &str| {
            let json = format!(r#"{{"List":{{"Modules":"{modules}"}}}}"#);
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
        write_save("old.sav", save("TestOld"), 100);
        write_save("new.sav", save("TestModA;Test Mod With Spaces"), 10);
        // Newer, but not a save.
        write(&dir, "LauncherData.xml", 1);
        let bannerlord = oxisort_bannerlord::Bannerlord;
        let ids = latest_save_mods(&dir, &bannerlord).expect("save is readable");
        assert_eq!(
            ids,
            Some(vec!["TestModA".to_string(), "Test Mod With Spaces".into()])
        );
        write_save("new.sav", vec![0x40, 0x00], 10);
        assert!(latest_save_mods(&dir, &bannerlord).is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_save_without_a_mod_list_is_an_error() {
        let dir = temp_dir("broken");
        write_with(&dir, "broken.rws", "<savegame />", 5);
        assert!(latest_save_mods(&dir, &RimWorld).is_err());
        let _ = fs::remove_dir_all(dir);
    }
}
