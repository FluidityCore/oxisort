//! The mods a game's latest saved game was made with.

use oxisort_core::GameAdapter;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::CommandError;

/// The most recently modified file directly inside `dir` whose extension is one
/// of `extensions` (compared ignoring case). `None` if the folder is missing,
/// can't be read or has no such file.
pub fn latest_save(dir: &Path, extensions: &[&str]) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter(|entry| has_extension(&entry.path(), extensions))
        .filter_map(|entry| {
            let meta = entry.metadata().ok().filter(fs::Metadata::is_file)?;
            Some((meta.modified().ok()?, entry.path()))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)))
        .map(|(_, path)| path)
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
    let Some(path) = latest_save(dir, adapter.mod_list_filter().extensions) else {
        return Ok(None);
    };
    let text = fs::read_to_string(&path)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))?;
    Ok(Some(adapter.parse_mod_list(&text)?))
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
    fn a_save_without_a_mod_list_is_an_error() {
        let dir = temp_dir("broken");
        write_with(&dir, "broken.rws", "<savegame />", 5);
        assert!(latest_save_mods(&dir, &RimWorld).is_err());
        let _ = fs::remove_dir_all(dir);
    }
}
