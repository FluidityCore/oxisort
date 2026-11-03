//! RimWorld's external ids distinguish a Workshop copy from a local duplicate.
// Adapted from RimSort app/controllers/metadata_controller.py (GPL-3.0).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use oxisort_core::Mod;

const STEAM_SUFFIX: &str = "_steam";

pub fn canonical(id: &str) -> String {
    let lower = id.trim().to_lowercase();
    lower
        .strip_suffix(STEAM_SUFFIX)
        .unwrap_or(&lower)
        .to_string()
}

pub fn preferred(id: &str, mods: &[Mod]) -> Option<PathBuf> {
    let canonical = canonical(id);
    let workshop = id.trim().to_lowercase().ends_with(STEAM_SUFFIX);
    let matching = || mods.iter().filter(|found| found.id.id == canonical);
    matching()
        .find(|found| (found.source == "workshop") == workshop)
        .or_else(|| matching().next())
        .map(|found| found.path.clone())
}

/// The selected copy is first; only Workshop copies with a local duplicate need a suffix.
pub fn encode(ids: &[String], mods: &[Mod]) -> Vec<String> {
    ids.iter().map(|id| encode_id(id, mods)).collect()
}

fn encode_id(id: &str, mods: &[Mod]) -> String {
    let canonical = canonical(id);
    let Some(selected) = mods.iter().find(|found| found.id.id == canonical) else {
        return id.to_lowercase();
    };
    let has_local = mods
        .iter()
        .any(|found| found.id == selected.id && found.source != "workshop");
    copy_id(selected, has_local)
}

fn copy_id(found: &Mod, has_local: bool) -> String {
    if found.source == "workshop" && has_local {
        format!("{}{STEAM_SUFFIX}", found.id.id)
    } else {
        found.id.id.clone()
    }
}

/// The UI can share a selected copy without knowing RimWorld's suffix convention.
pub fn annotate(mods: &mut [Mod]) {
    let local: HashSet<String> = mods
        .iter()
        .filter(|found| found.source != "workshop")
        .map(|found| found.id.id.clone())
        .collect();
    for found in mods {
        found.extra["list_id"] =
            serde_json::Value::String(copy_id(found, local.contains(&found.id.id)));
    }
}

/// Put the copies named by the game's file before the other installed copies.
pub fn prioritize(mods: &mut [Mod], ids: &[String]) {
    let mut choices = HashMap::new();
    for id in ids {
        if let Some(path) = preferred(id, mods) {
            choices.entry(canonical(id)).or_insert(path);
        }
    }
    mods.sort_by_key(|found| {
        choices
            .get(&found.id.id)
            .is_some_and(|path| *path != found.path)
    });
}
