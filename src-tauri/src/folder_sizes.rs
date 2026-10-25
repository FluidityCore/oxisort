use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Bytes per mod id, summing every file under each mod's folder. Folders that
/// can't be read count what could be read, so one bad file never hides a mod.
pub fn sizes_by_id(folders: Vec<(String, PathBuf)>) -> HashMap<String, u64> {
    folders
        .into_iter()
        .map(|(id, folder)| (id, folder_size(&folder)))
        .collect()
}

/// Total size in bytes of the files under `root`. Unreadable entries are
/// skipped and symlinks aren't followed, so a loop can't make it run forever.
pub fn folder_size(root: &Path) -> u64 {
    let mut total = 0;
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() {
                total += entry.metadata().map_or(0, |meta| meta.len());
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-sizes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn sums_files_recursively() {
        let dir = temp_dir("sum");
        fs::create_dir_all(dir.join("a/b")).unwrap();
        fs::write(dir.join("one.txt"), [0u8; 10]).unwrap();
        fs::write(dir.join("a/two.txt"), [0u8; 20]).unwrap();
        fs::write(dir.join("a/b/three.txt"), [0u8; 300]).unwrap();
        assert_eq!(folder_size(&dir), 330);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_folder_and_empty_folder_are_zero() {
        let dir = temp_dir("empty");
        assert_eq!(folder_size(&dir), 0);
        assert_eq!(folder_size(&dir.join("missing")), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sizes_are_keyed_by_mod_id() {
        let dir = temp_dir("by-id");
        fs::create_dir_all(dir.join("a")).unwrap();
        fs::write(dir.join("a/file"), [0u8; 5]).unwrap();
        let sizes = sizes_by_id(vec![
            ("mod.a".into(), dir.join("a")),
            ("mod.gone".into(), dir.join("gone")),
        ]);
        assert_eq!(sizes["mod.a"], 5);
        assert_eq!(sizes["mod.gone"], 0);
        fs::remove_dir_all(&dir).unwrap();
    }
}
