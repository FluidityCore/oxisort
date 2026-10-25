//! History of saved mod lists: one JSON file per snapshot in
//! `<config dir>/<game_id>/history/`, named by the save time in milliseconds
//! so that the file names sort by time.
//!
//! Adapted from RimSort app/services/modlist_history_service.py (GPL-3.0)

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::CommandError;

/// Snapshots kept per game; older ones are deleted.
const KEEP: usize = 100;
const EXTENSION: &str = "json";

/// A mod list as it was when it was saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct Snapshot {
    /// Seconds since the Unix epoch.
    pub saved_at: u64,
    pub game_version: Option<String>,
    /// What was saved, in order: the active mods, then the missing ones.
    pub active: Vec<String>,
}

fn history_dir(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("history")
}

/// Snapshot files, oldest first. A missing folder is an empty history.
fn files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == EXTENSION))
        .collect();
    paths.sort();
    paths
}

fn read(path: &Path) -> Option<Snapshot> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// The save time in the file name, if it has one.
fn file_millis(path: &Path) -> Option<u128> {
    path.file_stem()?.to_str()?.parse().ok()
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis())
}

/// Saves `ids` as a new snapshot unless the newest one already holds exactly
/// that list, then drops the snapshots beyond the newest [`KEEP`].
pub fn record(
    base: &Path,
    game_id: &str,
    game_version: Option<&str>,
    ids: &[String],
) -> Result<(), CommandError> {
    let dir = history_dir(base, game_id);
    let existing = files(&dir);
    if existing
        .last()
        .and_then(|path| read(path))
        .is_some_and(|newest| newest.active == ids)
    {
        return Ok(());
    }
    // Strictly after the newest file, so two saves in one millisecond (or a
    // clock that went back) neither collide nor reorder.
    let newest = existing.last().and_then(|path| file_millis(path));
    let millis = newest.map_or(now_millis(), |newest| now_millis().max(newest + 1));
    let snapshot = Snapshot {
        saved_at: u64::try_from(millis / 1000).unwrap_or(u64::MAX),
        game_version: game_version.map(str::to_string),
        active: ids.to_vec(),
    };
    write(&dir, millis, &snapshot)?;
    prune(&files(&dir));
    Ok(())
}

fn write(dir: &Path, millis: u128, snapshot: &Snapshot) -> Result<(), CommandError> {
    let path = dir.join(format!("{millis:020}.{EXTENSION}"));
    let file_error =
        |error: std::io::Error| CommandError::File(format!("{}: {error}", path.display()));
    fs::create_dir_all(dir).map_err(file_error)?;
    let json = serde_json::to_string_pretty(snapshot)
        .map_err(|error| CommandError::Internal(error.to_string()))?;
    fs::write(&path, json).map_err(file_error)
}

/// Deletes all but the newest [`KEEP`] of `files` (oldest first). A file that
/// can't be deleted is retried by the next save.
fn prune(files: &[PathBuf]) {
    let excess = files.len().saturating_sub(KEEP);
    for path in &files[..excess] {
        let _ = fs::remove_file(path);
    }
}

/// Every readable snapshot, newest first. Unreadable files are skipped.
pub fn list(base: &Path, game_id: &str) -> Vec<Snapshot> {
    files(&history_dir(base, game_id))
        .iter()
        .rev()
        .filter_map(|path| read(path))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &str = "rimworld";

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    fn temp_base(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("oxisort-history-{name}-{}", now_millis()));
        let _ = fs::remove_dir_all(&base);
        base
    }

    #[test]
    fn same_list_saved_twice_is_one_snapshot() {
        let base = temp_base("same");
        let list = ids(&["a", "b"]);
        record(&base, GAME, Some("1.5"), &list).unwrap();
        record(&base, GAME, Some("1.5"), &list).unwrap();
        let snapshots = list_of(&base);
        assert_eq!(snapshots.len(), 1);
        assert_eq!(snapshots[0].active, list);
        assert_eq!(snapshots[0].game_version.as_deref(), Some("1.5"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_list_equal_to_an_older_snapshot_is_still_recorded() {
        let base = temp_base("older");
        record(&base, GAME, None, &ids(&["a"])).unwrap();
        record(&base, GAME, None, &ids(&["b"])).unwrap();
        record(&base, GAME, None, &ids(&["a"])).unwrap();
        assert_eq!(list_of(&base).len(), 3);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn order_counts_as_a_change() {
        let base = temp_base("order");
        record(&base, GAME, None, &ids(&["a", "b"])).unwrap();
        record(&base, GAME, None, &ids(&["b", "a"])).unwrap();
        assert_eq!(list_of(&base).len(), 2);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn lists_newest_first() {
        let base = temp_base("order-newest");
        for name in ["first", "second", "third"] {
            record(&base, GAME, None, &ids(&[name])).unwrap();
        }
        let order: Vec<_> = list_of(&base).into_iter().map(|s| s.active).collect();
        assert_eq!(order, [ids(&["third"]), ids(&["second"]), ids(&["first"])]);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn keeps_only_the_newest_hundred() {
        let base = temp_base("prune");
        for n in 0..KEEP + 5 {
            record(&base, GAME, None, &[n.to_string()]).unwrap();
        }
        let snapshots = list_of(&base);
        assert_eq!(snapshots.len(), KEEP);
        assert_eq!(snapshots[0].active, [(KEEP + 4).to_string()]);
        assert_eq!(snapshots[KEEP - 1].active, ["5".to_string()]);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn unreadable_files_are_skipped() {
        let base = temp_base("broken");
        record(&base, GAME, None, &ids(&["a"])).unwrap();
        fs::write(
            history_dir(&base, GAME).join("99999999999999999999.json"),
            "{",
        )
        .unwrap();
        assert_eq!(list_of(&base).len(), 1);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn no_history_is_an_empty_list() {
        assert!(list(&temp_base("none"), GAME).is_empty());
    }

    fn list_of(base: &Path) -> Vec<Snapshot> {
        list(base, GAME)
    }
}
