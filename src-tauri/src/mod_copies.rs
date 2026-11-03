//! Instance-scoped preferences for installed copies of the same logical mod.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, Mod};

use crate::error::CommandError;
use crate::settings::{read_json, write_json};
use crate::state::AppState;

type Preferences = HashMap<String, PathBuf>;

fn file(base: &Path, key: &str) -> PathBuf {
    base.join(key).join("mod-copies.json")
}

pub fn apply_saved(base: &Path, key: &str, mods: &mut [Mod]) {
    let preferences: Preferences = read_json(&file(base, key));
    apply(mods, &preferences);
}

fn apply(mods: &mut [Mod], preferences: &Preferences) {
    for (id, path) in preferences {
        let first = mods.iter().position(|found| found.id.id == *id);
        let chosen = mods
            .iter()
            .position(|found| found.id.id == *id && found.path == *path);
        if let (Some(first), Some(chosen)) = (first, chosen) {
            mods.swap(first, chosen);
        }
    }
}

pub fn choose(
    state: &AppState,
    key: &str,
    id: &str,
    path: &Path,
) -> Result<Vec<Mod>, CommandError> {
    state.adapter(key)?;
    let mods = state.with_game(key, |game| game.mods.clone())?;
    if !mods
        .iter()
        .any(|found| found.id.id == id && found.path == path)
    {
        return Err(CommandError::UnknownMod(id.into()));
    }
    persist(state, key, mods, [(id.into(), path.into())].into())
}

/// Resolve copy selectors before normalizing external ids away.
pub fn import(state: &AppState, key: &str, ids: &[String]) -> Result<Vec<Mod>, CommandError> {
    let adapter = state.adapter(key)?;
    let mods = state.with_game(key, |game| game.mods.clone())?;
    let choices = entry_choices(adapter.as_ref(), ids, &mods);
    persist(state, key, mods, choices)
}

/// Select the copies named by an instance-owned list without changing its preferences.
pub(crate) fn apply_entries(adapter: &dyn GameAdapter, ids: &[String], mods: &mut [Mod]) {
    let choices = entry_choices(adapter, ids, mods);
    apply(mods, &choices);
}

fn entry_choices(adapter: &dyn GameAdapter, ids: &[String], mods: &[Mod]) -> Preferences {
    let mut choices = Preferences::new();
    for id in ids {
        let canonical = adapter.canonical_mod_id(id);
        if mods.iter().filter(|found| found.id.id == canonical).count() < 2 {
            continue;
        }
        if let Some(path) = adapter.preferred_mod_copy(id, mods) {
            choices.entry(canonical).or_insert(path);
        }
    }
    choices
}

fn persist(
    state: &AppState,
    key: &str,
    mut mods: Vec<Mod>,
    choices: Preferences,
) -> Result<Vec<Mod>, CommandError> {
    let path = file(&state.config_dir, key);
    let mut saved: Preferences = read_json(&path);
    saved.extend(choices);
    apply(&mut mods, &saved);
    write_json(&path, &saved)?;
    state.replace_mod_copies(key, mods.clone())?;
    Ok(mods)
}
