//! Thumbnails of zipped mods. The game shows `thumbnail.png` only for
//! unpacked mods, so the one inside a zip is extracted to a per-game cache,
//! named after the zip and its modification time: a changed zip gets a new
//! file and the old one is pruned.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use oxisort_core::Mod;

use crate::archive;

/// Gives the zipped mods in `mods` a preview from the cache in `cache_dir`,
/// extracting the missing ones, and drops cached files nothing uses. A zip
/// that can't be read just has no preview.
pub(crate) fn cache(mods: &mut [Mod], cache_dir: &Path) {
    let mut keep: HashSet<PathBuf> = HashSet::new();
    for found in mods
        .iter_mut()
        .filter(|found| found.extra["archive"] == true && found.preview.is_none())
    {
        let Some(target) = cached_path(&found.path, cache_dir) else {
            continue;
        };
        if !target.is_file() && !extract(&found.path, &target) {
            continue;
        }
        // A zero-byte file records "no thumbnail", so the zip isn't reopened.
        if fs::metadata(&target).is_ok_and(|meta| meta.len() > 0) {
            found.preview = Some(target.clone());
        }
        keep.insert(target);
    }
    prune(cache_dir, &keep);
}

/// `<cache_dir>/<zip name>-<modified seconds>.png`.
fn cached_path(zip: &Path, cache_dir: &Path) -> Option<PathBuf> {
    let name = zip.file_name()?.to_string_lossy();
    let modified = fs::metadata(zip).ok()?.modified().ok()?;
    let seconds = modified.duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(cache_dir.join(format!("{name}-{seconds}.png")))
}

/// Writes the zip's thumbnail (or an empty file if it has none) to `target`.
/// Returns whether the zip could be read and the file written.
fn extract(zip: &Path, target: &Path) -> bool {
    let Ok(bytes) = archive::read_thumbnail(zip) else {
        return false;
    };
    target
        .parent()
        .is_some_and(|dir| fs::create_dir_all(dir).is_ok())
        && write_whole(target, &bytes.unwrap_or_default())
}

/// Writes through a temporary file, so an interrupted write never leaves a
/// half-written thumbnail that looks cached.
fn write_whole(target: &Path, bytes: &[u8]) -> bool {
    let temporary = target.with_extension("tmp");
    fs::write(&temporary, bytes).is_ok() && fs::rename(&temporary, target).is_ok()
}

/// Removes the files of `cache_dir` that aren't in `keep`.
fn prune(cache_dir: &Path, keep: &HashSet<PathBuf>) {
    let Ok(entries) = fs::read_dir(cache_dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_file() && !keep.contains(&path) {
            let _ = fs::remove_file(&path);
        }
    }
}
