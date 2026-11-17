//! Listing the mod folders under each mod root.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{ModRoot, ScanIssue, ScanIssueKind};

/// Every subfolder of every existing root that `keep` accepts, sorted per
/// root and paired with the root's label. Missing roots (e.g. no Workshop
/// folder) are skipped silently; an unreadable one is a scan issue.
pub fn mod_dirs(
    roots: &[ModRoot],
    keep: impl Fn(&Path) -> bool,
) -> (Vec<(PathBuf, &str)>, Vec<ScanIssue>) {
    let mut dirs = Vec::new();
    let mut issues = Vec::new();
    for root in roots.iter().filter(|root| root.path.is_dir()) {
        match fs::read_dir(&root.path) {
            Ok(entries) => {
                let mut found: Vec<PathBuf> = entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.is_dir() && keep(path))
                    .collect();
                found.sort();
                dirs.extend(found.into_iter().map(|dir| (dir, root.label.as_str())));
            }
            Err(error) => issues.push(failed(&root.path, error.to_string())),
        }
    }
    (dirs, issues)
}

/// The entry of `dir` named `name`, ignoring ASCII case.
pub fn entry_ignoring_case(dir: &Path, name: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|entry| entry.file_name().eq_ignore_ascii_case(name))
        .map(|entry| entry.path())
}

pub fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A folder or file that couldn't be read.
pub fn failed(path: &Path, message: String) -> ScanIssue {
    ScanIssue {
        path: path.to_path_buf(),
        kind: ScanIssueKind::Failed,
        message,
    }
}

/// A mod folder without the game's manifest file.
pub fn missing_manifest(dir: &Path, message: &str) -> ScanIssue {
    ScanIssue {
        path: dir.to_path_buf(),
        kind: ScanIssueKind::MissingManifest,
        message: message.into(),
    }
}
