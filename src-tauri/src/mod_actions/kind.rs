//! What a scanned mod is for the delete and convert actions, and which of them
//! each kind allows.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::Mod;
use serde::Serialize;

use crate::commands::deletion::PROTECTED_SOURCES;
use crate::commands::unsubscribe::{WORKSHOP_ID_KEY, WORKSHOP_SOURCE};
use crate::error::CommandError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The game's own content: never touched.
    Official,
    /// Installed by Steam in its Workshop folder.
    Workshop,
    /// Downloaded by SteamCMD and linked into the game's mods folder.
    SteamCmd,
    /// Any other mod in the game's mods folders.
    Local,
}

/// A scanned mod an action will act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub mod_id: String,
    pub name: String,
    pub path: PathBuf,
    pub kind: Kind,
    /// Its published file id, if it has a valid one.
    pub workshop_id: Option<String>,
}

impl Target {
    /// Its published file id, or why it has none.
    pub fn item_id(&self) -> Result<&str, CommandError> {
        self.workshop_id.as_deref().ok_or_else(|| {
            CommandError::Unavailable(format!("{} has no Workshop item id", self.mod_id))
        })
    }
}

/// What `found` is, given the folder SteamCMD downloads the game's items into.
pub fn kind_of(found: &Mod, steamcmd_content: Option<&Path>) -> Kind {
    if found.source == WORKSHOP_SOURCE {
        Kind::Workshop
    } else if PROTECTED_SOURCES.contains(&found.source.as_str()) {
        Kind::Official
    } else if steamcmd_content.is_some_and(|content| folder_in(&found.path, content).is_some()) {
        Kind::SteamCmd
    } else {
        Kind::Local
    }
}

/// The folder of `dir` that `path` (following links) is in or is, if any.
fn folder_in(path: &Path, dir: &Path) -> Option<String> {
    let path = fs::canonicalize(path).ok()?;
    let inside = path.strip_prefix(fs::canonicalize(dir).ok()?).ok()?;
    let first = inside.components().next()?;
    Some(first.as_os_str().to_string_lossy().into_owned())
}

/// The Workshop item SteamCMD downloaded into `path`: its folder is named by the item id.
fn steamcmd_item(path: &Path, content: &Path) -> Option<String> {
    folder_in(path, content).filter(|folder| folder.parse::<u64>().is_ok())
}

fn workshop_id(found: &Mod) -> Option<String> {
    let id = found.extra.get(WORKSHOP_ID_KEY)?.as_str()?;
    id.parse::<u64>().ok()?;
    Some(id.to_string())
}

/// The mods in `ids` (once each, the first copy scanned), if all of them are of a
/// kind in `allowed`; otherwise why `action` can't be done.
pub fn plan(
    mods: &[Mod],
    ids: &[String],
    steamcmd_content: Option<&Path>,
    allowed: &[Kind],
    action: &str,
) -> Result<Vec<Target>, CommandError> {
    let mut seen = HashSet::new();
    let targets: Vec<Target> = ids
        .iter()
        .filter(|id| seen.insert(id.as_str()))
        .map(|id| {
            let found = mods
                .iter()
                .find(|found| found.id.id == *id)
                .ok_or_else(|| CommandError::UnknownMod(id.clone()))?;
            let kind = kind_of(found, steamcmd_content);
            if !allowed.contains(&kind) {
                return Err(CommandError::Unavailable(format!("{id} can't {action}")));
            }
            Ok(target_of(found, kind, steamcmd_content))
        })
        .collect::<Result<_, _>>()?;
    if targets.is_empty() {
        return Err(CommandError::Unavailable(format!("No mods to {action}")));
    }
    Ok(targets)
}

/// The target for `found`. A SteamCMD mod's item is the one it was downloaded from.
fn target_of(found: &Mod, kind: Kind, steamcmd_content: Option<&Path>) -> Target {
    let downloaded = steamcmd_content
        .filter(|_| kind == Kind::SteamCmd)
        .and_then(|content| steamcmd_item(&found.path, content));
    Target {
        mod_id: found.id.id.clone(),
        name: found.name.clone(),
        path: found.path.clone(),
        kind,
        workshop_id: downloaded.or_else(|| workshop_id(found)),
    }
}

/// The scanned mods that SteamCMD downloaded for these Workshop items.
pub fn steamcmd_targets(mods: &[Mod], steamcmd_content: &Path, item_ids: &[String]) -> Vec<Target> {
    mods.iter()
        .filter(|found| kind_of(found, Some(steamcmd_content)) == Kind::SteamCmd)
        .map(|found| target_of(found, Kind::SteamCmd, Some(steamcmd_content)))
        .filter(|target| {
            target
                .workshop_id
                .as_ref()
                .is_some_and(|id| item_ids.contains(id))
        })
        .collect()
}

/// A scanned mod that SteamCMD downloaded, and the Workshop item it came from.
#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct SteamCmdMod {
    pub mod_id: String,
    pub workshop_id: String,
}

/// The scanned mods that SteamCMD downloaded (once each id, the first copy).
pub fn steamcmd_mods(mods: &[Mod], steamcmd_content: &Path) -> Vec<SteamCmdMod> {
    let mut seen = HashSet::new();
    mods.iter()
        .filter(|found| seen.insert(found.id.id.as_str()))
        .filter(|found| kind_of(found, Some(steamcmd_content)) == Kind::SteamCmd)
        .filter_map(|found| {
            let workshop_id = steamcmd_item(&found.path, steamcmd_content)?;
            Some(SteamCmdMod {
                mod_id: found.id.id.clone(),
                workshop_id,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use oxisort_core::{GameId, ModId};

    use super::*;

    fn installed(id: &str, source: &str, path: &Path, item_id: Option<&str>) -> Mod {
        Mod {
            id: ModId::new(GameId::new("testgame"), id),
            name: id.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: path.to_path_buf(),
            source: source.into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::json!({ "workshop_id": item_id }),
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    fn fixture(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-kind-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("content").join("7")).expect("create content");
        fs::create_dir_all(dir.join("mods").join("mine")).expect("create local");
        dir
    }

    #[test]
    fn tells_each_kind_apart() {
        let dir = fixture("kinds");
        let content = dir.join("content");
        let mods = [
            installed("core", "official", &dir, None),
            installed("shared", "workshop", &dir, Some("1")),
            installed("cmd", "local", &content.join("7"), None),
            installed("mine", "local", &dir.join("mods").join("mine"), None),
        ];
        let kinds: Vec<Kind> = mods
            .iter()
            .map(|found| kind_of(found, Some(&content)))
            .collect();
        assert_eq!(
            kinds,
            [Kind::Official, Kind::Workshop, Kind::SteamCmd, Kind::Local]
        );
        assert_eq!(kind_of(&mods[2], None), Kind::Local);
        let downloaded = steamcmd_mods(&mods, &content);
        assert_eq!(downloaded.len(), 1);
        assert_eq!(downloaded[0].mod_id, "cmd");
        assert_eq!(downloaded[0].workshop_id, "7");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn plans_only_the_allowed_kinds_once_each() {
        let dir = fixture("plan");
        let mods = [
            installed("a", "local", &dir, Some("11")),
            installed("b", "local", &dir, Some("not-a-number")),
            installed("core", "official", &dir, None),
            installed("shared", "workshop", &dir, Some("22")),
        ];
        let local = [Kind::Local];
        let planned = plan(&mods, &ids(&["b", "a", "b"]), None, &local, "convert").ok();
        let planned = planned.expect("local mods can be converted");
        let listed: Vec<(&str, Option<&str>)> = planned
            .iter()
            .map(|target| (target.mod_id.as_str(), target.workshop_id.as_deref()))
            .collect();
        assert_eq!(listed, [("b", None), ("a", Some("11"))]);
        for refused in ["core", "shared"] {
            let refused = plan(&mods, &ids(&["a", refused]), None, &local, "convert");
            assert!(matches!(refused, Err(CommandError::Unavailable(_))));
        }
        let ghost = plan(&mods, &ids(&["ghost"]), None, &local, "convert");
        assert!(matches!(ghost, Err(CommandError::UnknownMod(id)) if id == "ghost"));
        assert!(plan(&mods, &[], None, &local, "convert").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_mod_without_a_valid_item_id_has_no_item() {
        let dir = fixture("item");
        let mods = [installed("a", "local", &dir, None)];
        let planned = plan(&mods, &ids(&["a"]), None, &[Kind::Local], "convert").expect("planned");
        assert!(matches!(
            planned[0].item_id(),
            Err(CommandError::Unavailable(_))
        ));
        let _ = fs::remove_dir_all(&dir);
    }
}
