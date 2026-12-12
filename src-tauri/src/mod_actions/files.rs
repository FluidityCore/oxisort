//! File operations of the delete and convert actions.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::todds::orphans::has_extension;

/// The texture files todds writes: kept when a mod of a game whose textures it
/// optimizes is cleared out.
pub const DDS: &str = "dds";

/// What to remove from `dir` to leave only the files with extension `keep`
/// (ignoring case) and the folders leading to them. A folder with none of them
/// is listed whole, and links are listed rather than followed.
pub fn removable_keeping(dir: &Path, keep: &str) -> io::Result<Vec<PathBuf>> {
    let mut doomed = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type()?.is_dir() {
            if !has_extension(&path, keep) {
                doomed.push(path);
            }
        } else if holds_file(&path, keep)? {
            doomed.extend(removable_keeping(&path, keep)?);
        } else {
            doomed.push(path);
        }
    }
    Ok(doomed)
}

/// Whether a file with extension `wanted` is anywhere under `dir`.
fn holds_file(dir: &Path, wanted: &str) -> io::Result<bool> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let found = if entry.file_type()?.is_dir() {
            holds_file(&path, wanted)?
        } else {
            has_extension(&path, wanted)
        };
        if found {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Moves to the recycle bin everything in `dir`, but the `.dds` files when `keep_dds`.
pub fn trash_contents(dir: &Path, keep_dds: bool) -> io::Result<()> {
    remove_contents(dir, keep_dds, |paths| {
        trash::delete_all(paths).map_err(io::Error::other)
    })
}

/// Hands what `dir` holds to `remove`, but the `.dds` files when `keep_dds`.
pub fn remove_contents(
    dir: &Path,
    keep_dds: bool,
    remove: impl FnOnce(Vec<PathBuf>) -> io::Result<()>,
) -> io::Result<()> {
    let doomed = if keep_dds {
        removable_keeping(dir, DDS)?
    } else {
        fs::read_dir(dir)?
            .map(|entry| Ok(entry?.path()))
            .collect::<io::Result<_>>()?
    };
    if doomed.is_empty() {
        return Ok(());
    }
    remove(doomed)
}

/// Copies the folder `from` (following links) to the new folder `to`, which
/// must not exist. It is removed again if the copy fails halfway.
pub fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    let copied = copy_contents(from, to);
    if copied.is_err() {
        let _ = fs::remove_dir_all(to);
    }
    copied
}

fn copy_contents(from: &Path, to: &Path) -> io::Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            fs::create_dir(&target)?;
            copy_contents(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Removes the link `path` without touching what it points to; fails on a real folder.
pub fn remove_link(path: &Path) -> io::Result<()> {
    fs::remove_dir(path).or_else(|_| fs::remove_file(path))
}

/// `name` as a folder name, or `None` if nothing usable is left of it.
pub fn folder_name(name: &str) -> Option<String> {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim().trim_end_matches('.').trim();
    (!cleaned.is_empty()).then(|| cleaned.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("oxisort-files-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }

        fn file(&self, relative: &str) {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().expect("has parent")).expect("create parent");
            fs::write(path, relative).expect("write file");
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn remove_all(paths: Vec<PathBuf>) -> io::Result<()> {
        paths.iter().try_for_each(|path| {
            if path.is_dir() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            }
        })
    }

    fn relative(temp: &Temp, paths: Vec<PathBuf>) -> Vec<String> {
        let mut names: Vec<String> = paths
            .iter()
            .map(|path| {
                let inside = path.strip_prefix(&temp.0).expect("inside the temp dir");
                inside.to_string_lossy().replace('\\', "/")
            })
            .collect();
        names.sort();
        names
    }

    #[test]
    fn lists_everything_but_the_dds_files_and_their_folders() {
        let temp = Temp::new("keep");
        for file in [
            "About/About.xml",
            "Defs/a.xml",
            "Textures/Things/a.DDS",
            "Textures/Things/a.png",
            "Textures/Empty/b.png",
            "readme.txt",
            "Textures/c.dds",
        ] {
            temp.file(file);
        }
        let doomed = removable_keeping(&temp.0, DDS).expect("readable");
        assert_eq!(
            relative(&temp, doomed),
            [
                "About",
                "Defs",
                "Textures/Empty",
                "Textures/Things/a.png",
                "readme.txt"
            ]
        );
    }

    #[test]
    fn clearing_a_mod_leaves_only_the_dds_files() {
        let temp = Temp::new("clear");
        for file in [
            "About/About.xml",
            "Textures/a.dds",
            "Textures/a.png",
            "x.dll",
        ] {
            temp.file(file);
        }
        remove_contents(&temp.0, true, remove_all).expect("cleared");
        assert!(temp.0.join("Textures").join("a.dds").is_file());
        assert!(!temp.0.join("Textures").join("a.png").exists());
        assert!(!temp.0.join("About").exists());
        assert!(!temp.0.join("x.dll").exists());
    }

    #[test]
    fn clearing_a_mod_without_keeping_textures_leaves_nothing() {
        let temp = Temp::new("all");
        for file in ["42/mod.info", "42/media/textures/a.dds", "poster.png"] {
            temp.file(file);
        }
        remove_contents(&temp.0, false, remove_all).expect("cleared");
        assert!(temp.0.is_dir());
        assert_eq!(fs::read_dir(&temp.0).expect("readable").count(), 0);
    }

    #[test]
    fn a_mod_with_only_dds_files_has_nothing_to_remove() {
        let temp = Temp::new("only");
        temp.file("Textures/a.dds");
        let removed = remove_contents(&temp.0, true, |_| Err(io::Error::other("nothing to do")));
        assert!(removed.is_ok());
    }

    #[test]
    fn copies_a_folder_with_its_subfolders() {
        let temp = Temp::new("copy");
        temp.file("from/About/About.xml");
        temp.file("from/Textures/a.png");
        copy_folder(&temp.0.join("from"), &temp.0.join("to")).expect("copied");
        assert!(temp.0.join("to").join("About").join("About.xml").is_file());
        assert!(temp.0.join("to").join("Textures").join("a.png").is_file());
        assert!(temp.0.join("from").join("About").is_dir());
    }

    #[test]
    fn a_copy_never_replaces_a_folder_that_exists() {
        let temp = Temp::new("exists");
        temp.file("from/a.txt");
        temp.file("to/mine.txt");
        assert!(copy_folder(&temp.0.join("from"), &temp.0.join("to")).is_err());
        assert!(temp.0.join("to").join("mine.txt").is_file());
    }

    #[test]
    fn removing_a_link_keeps_its_target_and_refuses_real_folders() {
        let temp = Temp::new("link");
        temp.file("target/a.txt");
        let link = temp.0.join("link");
        crate::steamcmd::link::create(&link, &temp.0.join("target")).expect("link");
        remove_link(&link).expect("removed");
        assert!(!link.exists());
        assert!(temp.0.join("target").join("a.txt").is_file());
        assert!(remove_link(&temp.0.join("target")).is_err());
        assert!(temp.0.join("target").join("a.txt").is_file());
    }

    #[test]
    fn names_a_folder_after_a_mod() {
        assert_eq!(folder_name("My Mod: 2/3?"), Some("My Mod_ 2_3_".into()));
        assert_eq!(folder_name("  Dotted.. "), Some("Dotted".into()));
        assert_eq!(folder_name("???").as_deref(), Some("___"));
        assert_eq!(folder_name(" . "), None);
        assert_eq!(folder_name(""), None);
    }
}
