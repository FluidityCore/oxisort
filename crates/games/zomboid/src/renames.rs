//! `renamedFromId` in `mod.info`: a mod that changed its id still answers to
//! the old one. Like the game (`ChooseGameInfo.getModDetails`, build 42.23),
//! an old id means the renamed mod only when no installed mod has that id.

use std::collections::{HashMap, HashSet};

use oxisort_core::Mod;

/// Replaces old ids with the new ones in what each mod requires, is
/// incompatible with, or loads after or before. `renames` holds
/// `(old id, new id)` pairs.
pub(crate) fn apply(mods: &mut [Mod], renames: Vec<(String, String)>) {
    let installed: HashSet<String> = mods.iter().map(|found| found.id.id.clone()).collect();
    let renames: HashMap<String, String> = renames
        .into_iter()
        .filter(|(old, _)| !installed.contains(old))
        .collect();
    if renames.is_empty() {
        return;
    }
    for found in mods {
        found
            .requires
            .iter_mut()
            .for_each(|dep| rename(&mut dep.id, &renames));
        let lists = [
            &mut found.load_after,
            &mut found.load_before,
            &mut found.incompatible_with,
        ];
        for id in lists.into_iter().flatten() {
            rename(id, &renames);
        }
    }
}

fn rename(id: &mut String, renames: &HashMap<String, String>) {
    if let Some(new) = renames.get(id.as_str()) {
        id.clone_from(new);
    }
}
