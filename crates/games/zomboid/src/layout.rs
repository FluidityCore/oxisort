//! Where a mod folder keeps its `mod.info`.
//!
//! Build 41 puts it at the folder's root. Build 42 adds `common/` plus one
//! folder per game version (`42`, `42.20`…), each with its own `mod.info`;
//! the game uses the newest one not above its own version. A mod can ship
//! both layouts to support both builds.

use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const MOD_INFO: &str = "mod.info";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Layout {
    /// The folder whose `mod.info` the game reads.
    pub manifest_dir: PathBuf,
    /// Name of that folder when it is a version folder (`42.20`).
    pub version_dir: Option<String>,
    /// Builds the mod ships a `mod.info` for: `41` for the root, then each
    /// version folder, oldest first.
    pub builds: Vec<String>,
}

/// The layout of `dir` for `game_version`, or `None` without any `mod.info`.
pub(crate) fn resolve(dir: &Path, game_version: Option<&str>) -> Option<Layout> {
    let has_root = dir.join(MOD_INFO).is_file();
    let versions = version_dirs(dir);
    let game = game_version.and_then(parse_version);
    let fitting = versions
        .iter()
        .rev()
        .find(|(version, _)| game.as_ref().is_none_or(|game| not_above(version, game)));
    let chosen = fitting.or_else(|| (!has_root).then(|| versions.last()).flatten());

    let mut builds: Vec<String> = has_root.then(|| "41".to_string()).into_iter().collect();
    builds.extend(versions.iter().map(|(_, name)| name.clone()));
    match chosen {
        Some((_, name)) => Some(Layout {
            manifest_dir: dir.join(name),
            version_dir: Some(name.clone()),
            builds,
        }),
        None if has_root => Some(Layout {
            manifest_dir: dir.to_path_buf(),
            version_dir: None,
            builds,
        }),
        None => None,
    }
}

/// Subfolders named like a version that hold a `mod.info`, oldest first.
fn version_dirs(dir: &Path) -> Vec<(Vec<u32>, String)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(Vec<u32>, String)> = entries
        .flatten()
        .filter(|entry| entry.path().join(MOD_INFO).is_file())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            parse_version(&name).map(|version| (version, name))
        })
        .collect();
    found.sort();
    found
}

/// `version` is at most `game`, missing parts counting as 0 (`42.0` fits `42`).
fn not_above(version: &[u32], game: &[u32]) -> bool {
    compare_parts(version, game).is_le()
}

/// Compares version parts, missing ones counting as 0.
pub(crate) fn compare_parts(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    let part = |parts: &[u32], i: usize| parts.get(i).copied().unwrap_or(0);
    (0..a.len().max(b.len()))
        .map(|i| part(a, i).cmp(&part(b, i)))
        .find(|order| order.is_ne())
        .unwrap_or(std::cmp::Ordering::Equal)
}

/// `42.20.1` -> `[42, 20, 1]`; `None` unless every part is a number.
pub(crate) fn parse_version(text: &str) -> Option<Vec<u32>> {
    text.split('.').map(|part| part.parse().ok()).collect()
}

/// Map folders under `media/maps` of the chosen folder and of `common/`.
pub(crate) fn maps(dir: &Path, layout: &Layout) -> Vec<String> {
    let mut maps: Vec<String> = [layout.manifest_dir.clone(), dir.join("common")]
        .iter()
        .filter_map(|base| fs::read_dir(base.join("media").join("maps")).ok())
        .flat_map(|entries| entries.flatten())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    maps.sort();
    maps.dedup();
    maps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    fn dual_mod(tmp: &TempDir) -> PathBuf {
        for info in [
            "mod.info",
            "42/mod.info",
            "42.20/mod.info",
            "42.30/mod.info",
        ] {
            tmp.write(&format!("TestMod/{info}"), "id=TestMod");
        }
        tmp.write("TestMod/common/readme.txt", "not a version");
        tmp.path().join("TestMod")
    }

    #[test]
    fn picks_the_newest_version_folder_the_game_supports() {
        let tmp = TempDir::new("layout-pick");
        let dir = dual_mod(&tmp);
        let layout = resolve(&dir, Some("42.21.0")).expect("has mod.info");
        assert_eq!(layout.version_dir.as_deref(), Some("42.20"));
        assert_eq!(layout.builds, ["41", "42", "42.20", "42.30"]);
    }

    #[test]
    fn build_41_and_unknown_versions() {
        let tmp = TempDir::new("layout-41");
        let dir = dual_mod(&tmp);
        let b41 = resolve(&dir, Some("41.78.16")).expect("has mod.info");
        assert_eq!(b41.manifest_dir, dir);
        assert_eq!(b41.version_dir, None);
        let unknown = resolve(&dir, None).expect("has mod.info");
        assert_eq!(unknown.version_dir.as_deref(), Some("42.30"));
    }

    #[test]
    fn missing_version_parts_count_as_zero() {
        assert!(not_above(&[42, 0], &[42]));
        assert!(not_above(&[42, 20], &[42, 21, 0]));
        assert!(!not_above(&[42, 30], &[42, 21, 0]));
    }

    #[test]
    fn a_folder_without_mod_info_has_no_layout() {
        let tmp = TempDir::new("layout-none");
        tmp.write("Empty/media/readme.txt", "test");
        assert_eq!(resolve(&tmp.path().join("Empty"), Some("42.21.0")), None);
    }

    #[test]
    fn only_too_new_version_folders_still_resolve() {
        let tmp = TempDir::new("layout-new");
        tmp.write("TestNew/42.30/mod.info", "id=TestNew");
        let layout = resolve(&tmp.path().join("TestNew"), Some("42.21.0")).expect("resolves");
        assert_eq!(layout.version_dir.as_deref(), Some("42.30"));
    }
}
