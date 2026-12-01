//! Writes a game file safely: backs up the current one, writes through a
//! temporary file and a rename so a crash can't leave it half-written, and
//! keeps only the newest backups.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use oxisort_core::AdapterError;

/// Timestamped backups kept next to each file; older ones are deleted.
const BACKUPS_KEPT: usize = 10;

pub fn write_with_backup(path: &Path, content: &str) -> Result<(), AdapterError> {
    if path.is_file() {
        backup(path)?;
    }
    persist(path, content)?;
    prune_backups(path);
    Ok(())
}

fn persist(path: &Path, content: &str) -> Result<(), AdapterError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
    }
    let temp = path.with_file_name(format!("{}.tmp", file_name(path)));
    fs::write(&temp, content).map_err(|e| io_error(&temp, e))?;
    fs::rename(&temp, path).map_err(|e| io_error(path, e))
}

fn backup(path: &Path) -> Result<(), AdapterError> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let target = path.with_file_name(format!("{}.{stamp}.bak", file_name(path)));
    fs::copy(path, &target)
        .map(|_| ())
        .map_err(|e| io_error(&target, e))
}

/// Keeps the newest backups. Failing to delete an old one isn't an error.
fn prune_backups(path: &Path) {
    let Some(dir) = path.parent() else { return };
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let prefix = format!("{}.", file_name(path));
    let mut backups: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".bak"))
        })
        .collect();
    // Timestamps have the same width for centuries, so names sort by age.
    backups.sort();
    let excess = backups.len().saturating_sub(BACKUPS_KEPT);
    for old in backups.into_iter().take(excess) {
        let _ = fs::remove_file(old);
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn io_error(path: &Path, error: std::io::Error) -> AdapterError {
    AdapterError::Io {
        path: path.to_path_buf(),
        message: error.to_string(),
    }
}

pub fn malformed(path: &Path, message: String) -> AdapterError {
    AdapterError::Malformed {
        path: path.to_path_buf(),
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn rewrites_keep_a_backup_and_only_the_newest_ones() {
        let tmp = TempDir::new("kit-files");
        let path = tmp.path().join("Config/list.xml");
        write_with_backup(&path, "first").expect("creates the file");
        for _ in 0..BACKUPS_KEPT + 2 {
            std::thread::sleep(std::time::Duration::from_millis(2));
            write_with_backup(&path, "next").expect("rewrites the file");
        }
        assert_eq!(fs::read_to_string(&path).expect("readable"), "next");
        let backups = fs::read_dir(path.parent().expect("has a folder"))
            .expect("listable")
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".bak"))
            .count();
        assert_eq!(backups, BACKUPS_KEPT);
    }
}
