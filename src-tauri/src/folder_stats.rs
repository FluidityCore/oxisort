use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use oxisort_core::RemoteVersion;
use serde::Serialize;

/// What one walk over a mod's folder finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
pub struct FolderStats {
    /// Total bytes of the files under the folder.
    pub size: u64,
    /// Newest modification time among those files, in seconds since the Unix
    /// epoch. `None` when the folder holds no file with a readable time.
    pub modified: Option<u64>,
    /// When the mod's remote catalog last updated the installed copy, in seconds
    /// since the Unix epoch. `None` for mods the game has no remote catalog for.
    pub remote_updated: Option<u64>,
}

/// Stats per mod id, walking each mod's folder once. Folders that can't be read
/// count what could be read, so one bad file never hides a mod.
pub fn stats_by_id(folders: Vec<(String, PathBuf)>) -> HashMap<String, FolderStats> {
    folders
        .into_iter()
        .map(|(id, folder)| (id, folder_stats(&folder)))
        .collect()
}

/// Records each mod's remote update time in `stats`; mods without one stay `None`.
pub fn add_remote_updates(stats: &mut HashMap<String, FolderStats>, versions: &[RemoteVersion]) {
    for version in versions {
        if let Some(found) = stats.get_mut(&version.mod_id) {
            found.remote_updated = Some(version.local_updated);
        }
    }
}

/// Size and newest file time under `root`. Unreadable entries are skipped and
/// symlinks aren't followed, so a loop can't make it run forever.
pub fn folder_stats(root: &Path) -> FolderStats {
    let mut stats = FolderStats {
        size: 0,
        modified: None,
        remote_updated: None,
    };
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
                add_file(&mut stats, &entry);
            }
        }
    }
    stats
}

fn add_file(stats: &mut FolderStats, entry: &fs::DirEntry) {
    let Ok(meta) = entry.metadata() else {
        return;
    };
    stats.size += meta.len();
    let seconds = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed| elapsed.as_secs());
    stats.modified = stats.modified.max(seconds);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-stats-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_at(path: &Path, bytes: usize, seconds: u64) {
        fs::write(path, vec![0u8; bytes]).unwrap();
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(time)
            .unwrap();
    }

    #[test]
    fn sums_files_recursively() {
        let dir = temp_dir("sum");
        fs::create_dir_all(dir.join("a/b")).unwrap();
        fs::write(dir.join("one.txt"), [0u8; 10]).unwrap();
        fs::write(dir.join("a/two.txt"), [0u8; 20]).unwrap();
        fs::write(dir.join("a/b/three.txt"), [0u8; 300]).unwrap();
        assert_eq!(folder_stats(&dir).size, 330);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn modified_is_the_newest_file_time_at_any_depth() {
        let dir = temp_dir("modified");
        fs::create_dir_all(dir.join("a/b")).unwrap();
        write_at(&dir.join("old.txt"), 1, 1_000);
        write_at(&dir.join("a/b/newest.txt"), 1, 3_000);
        write_at(&dir.join("a/mid.txt"), 1, 2_000);
        assert_eq!(folder_stats(&dir).modified, Some(3_000));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_and_empty_folders_have_no_size_or_time() {
        let dir = temp_dir("empty");
        let none = FolderStats {
            size: 0,
            modified: None,
            remote_updated: None,
        };
        assert_eq!(folder_stats(&dir), none);
        assert_eq!(folder_stats(&dir.join("missing")), none);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn stats_are_keyed_by_mod_id() {
        let dir = temp_dir("by-id");
        fs::create_dir_all(dir.join("a")).unwrap();
        write_at(&dir.join("a/file"), 5, 4_000);
        let stats = stats_by_id(vec![
            ("mod.a".into(), dir.join("a")),
            ("mod.gone".into(), dir.join("gone")),
        ]);
        assert_eq!(
            stats["mod.a"],
            FolderStats {
                size: 5,
                modified: Some(4_000),
                remote_updated: None,
            }
        );
        assert_eq!(stats["mod.gone"].size, 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn remote_update_times_are_added_to_known_mods() {
        let dir = temp_dir("remote");
        let mut stats = stats_by_id(vec![("mod.a".into(), dir.join("a"))]);
        let version = |mod_id: &str, local_updated| RemoteVersion {
            mod_id: mod_id.into(),
            remote_id: "1".into(),
            local_updated,
        };
        add_remote_updates(&mut stats, &[version("mod.a", 7), version("mod.other", 9)]);
        assert_eq!(stats["mod.a"].remote_updated, Some(7));
        assert_eq!(stats.len(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }
}
