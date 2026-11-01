//! GOG Galaxy installation detection. Galaxy records every installed game
//! in the Windows registry; reading it sits behind [`GogRegistry`] so tests
//! can inject a fake one.
//!
//! Adapted from RimSort app/services/path_autodetect_service.py (GPL-3.0).

use std::path::{Path, PathBuf};

/// One game subkey under GOG Galaxy's `Games` registry key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GogEntry {
    /// Install directory (`path` value).
    pub path: Option<PathBuf>,
    /// Game binary (`exe` / `EXE` value), used when `path` is missing.
    pub exe: Option<PathBuf>,
}

/// Source of the games GOG Galaxy has installed.
pub trait GogRegistry {
    fn entries(&self) -> Vec<GogEntry>;
}

/// The real registry: Windows only, empty everywhere else.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemRegistry;

impl GogRegistry for SystemRegistry {
    fn entries(&self) -> Vec<GogEntry> {
        system_entries()
    }
}

/// Install directories of GOG games for which `accept` holds, in registry
/// order and without repeats. A directory comes from `path`, or from the
/// parent of `exe`.
pub fn install_dirs(registry: &dyn GogRegistry, accept: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in registry.entries() {
        let candidates = [
            entry.path,
            entry
                .exe
                .and_then(|exe| exe.parent().map(Path::to_path_buf)),
        ];
        let accepted = candidates.into_iter().flatten().find(|dir| accept(dir));
        if let Some(dir) = accepted.filter(|dir| !found.contains(dir)) {
            found.push(dir);
        }
    }
    found
}

#[cfg(windows)]
fn system_entries() -> Vec<GogEntry> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    let Ok(games) =
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\WOW6432Node\GOG.com\Games")
    else {
        return Vec::new();
    };
    games
        .enum_keys()
        .flatten()
        .filter_map(|name| games.open_subkey(name).ok())
        .map(|game| GogEntry {
            path: string_value(&game, &["path"]),
            exe: string_value(&game, &["exe", "EXE"]),
        })
        .collect()
}

#[cfg(windows)]
fn string_value(key: &winreg::RegKey, names: &[&str]) -> Option<PathBuf> {
    names
        .iter()
        .find_map(|name| key.get_value::<String, _>(name).ok())
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(not(windows))]
fn system_entries() -> Vec<GogEntry> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(Vec<GogEntry>);

    impl GogRegistry for Fake {
        fn entries(&self) -> Vec<GogEntry> {
            self.0.clone()
        }
    }

    fn entry(path: Option<&str>, exe: Option<&str>) -> GogEntry {
        GogEntry {
            path: path.map(PathBuf::from),
            exe: exe.map(PathBuf::from),
        }
    }

    #[test]
    fn only_accepted_dirs_are_returned_without_repeats() {
        let registry = Fake(vec![
            entry(Some("G:/Other"), None),
            entry(Some("G:/RimWorld"), None),
            entry(Some("G:/RimWorld"), None),
        ]);
        let dirs = install_dirs(&registry, |dir| dir.ends_with("RimWorld"));
        assert_eq!(dirs, [PathBuf::from("G:/RimWorld")]);
    }

    #[test]
    fn exe_parent_is_used_when_path_is_not_accepted() {
        let registry = Fake(vec![entry(None, Some("G:/RimWorld/RimWorld.exe"))]);
        let dirs = install_dirs(&registry, |dir| dir.ends_with("RimWorld"));
        assert_eq!(dirs, [PathBuf::from("G:/RimWorld")]);
    }

    #[test]
    fn empty_registry_finds_nothing() {
        assert!(install_dirs(&Fake(Vec::new()), |_| true).is_empty());
    }
}
