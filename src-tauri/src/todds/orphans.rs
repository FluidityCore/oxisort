//! Orphan DDS files: a texture todds made whose PNG is gone, so nothing
//! refreshes or cleans it any more.
//!
//! Adapted from RimSort app/utils/dds_utility.py (GPL-3.0).

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

const DDS: &str = "dds";
const PNG: &str = "png";

/// What a sweep over mod folders did.
#[derive(Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct Sweep {
    pub deleted: u32,
    /// Files that were orphans but couldn't be deleted.
    pub failed: u32,
}

/// Deletes the orphan DDS files under each of `folders`.
pub fn sweep(folders: &[PathBuf]) -> Sweep {
    let mut result = Sweep::default();
    for orphan in folders.iter().flat_map(|folder| find(folder)) {
        match fs::remove_file(&orphan) {
            Ok(()) => result.deleted += 1,
            Err(_) => result.failed += 1,
        }
    }
    result
}

/// Every `.dds` under `folder` with no `.png` of the same name next to it.
pub fn find(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut files = Vec::new();
        for path in entries.flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push(path);
            }
        }
        found.extend(orphans_among(files));
    }
    found.sort();
    found
}

/// The `.dds` files of one folder whose stem no `.png` of that folder shares.
/// Extensions are compared ignoring case without asking the file system, which
/// only folds case on some platforms.
fn orphans_among(files: Vec<PathBuf>) -> Vec<PathBuf> {
    let pngs: HashSet<&OsStr> = files
        .iter()
        .filter(|path| has_extension(path, PNG))
        .filter_map(|path| path.file_stem())
        .collect();
    files
        .iter()
        .filter(|path| has_extension(path, DDS))
        .filter(|path| path.file_stem().is_some_and(|stem| !pngs.contains(stem)))
        .cloned()
        .collect()
}

pub(crate) fn has_extension(path: &Path, wanted: &str) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(wanted))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tree(PathBuf);

    impl Tree {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("oxisort-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).expect("create");
            Self(root)
        }

        fn file(&self, relative: &str) -> PathBuf {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
            fs::write(&path, "x").expect("write");
            path
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_dds_without_a_png_is_an_orphan() {
        let tree = Tree::new("orphan-alone");
        let orphan = tree.file("Textures/Gone.dds");
        assert_eq!(find(&tree.0), [orphan]);
    }

    #[test]
    fn a_dds_next_to_its_png_is_kept() {
        let tree = Tree::new("orphan-paired");
        tree.file("Textures/Thing.png");
        tree.file("Textures/Thing.dds");
        assert!(find(&tree.0).is_empty());
    }

    #[test]
    fn a_png_with_another_name_does_not_save_it() {
        let tree = Tree::new("orphan-other-name");
        tree.file("Textures/Other.png");
        let orphan = tree.file("Textures/Thing.dds");
        assert_eq!(find(&tree.0), [orphan]);
    }

    #[test]
    fn the_extension_is_matched_ignoring_case() {
        let tree = Tree::new("orphan-case");
        let orphan = tree.file("Textures/Loud.DDS");
        tree.file("Textures/Paired.PNG");
        tree.file("Textures/Paired.dds");
        assert_eq!(find(&tree.0), [orphan]);
    }

    #[test]
    fn nested_folders_are_searched_and_other_files_ignored() {
        let tree = Tree::new("orphan-nested");
        let orphan = tree.file("1.5/Textures/Deep/Gone.dds");
        tree.file("About/About.xml");
        tree.file("Textures/Plain.png");
        assert_eq!(find(&tree.0), [orphan]);
    }

    #[test]
    fn sweeping_deletes_only_the_orphans() {
        let first = Tree::new("sweep-a");
        let second = Tree::new("sweep-b");
        let orphan = first.file("Textures/Gone.dds");
        let kept = first.file("Textures/Kept.dds");
        first.file("Textures/Kept.png");
        let other = second.file("Gone.dds");
        let result = sweep(&[first.0.clone(), second.0.clone()]);
        assert_eq!(
            result,
            Sweep {
                deleted: 2,
                failed: 0
            }
        );
        assert!(!orphan.exists() && !other.exists());
        assert!(kept.exists());
    }

    #[test]
    fn a_missing_folder_has_no_orphans() {
        assert!(find(Path::new("no-such-mod-folder")).is_empty());
    }
}
