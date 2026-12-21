//! Which Workshop item each mod came from, kept per game in
//! `<config dir>/<game_id>/workshop_items.json`, to tell when an item now
//! ships an active mod under another id: the list keeps the old id, and the
//! game skips it without a word.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use oxisort_core::Mod;
use serde::{Deserialize, Serialize};

use crate::commands::unsubscribe::WORKSHOP_ID_KEY;
use crate::settings;

const FILE: &str = "workshop_items.json";

/// An active mod no longer installed whose Workshop item now ships `to`
/// instead: the same mod under a new id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct RenamedMod {
    pub from: String,
    pub to: String,
}

/// The scans that saw each mod id, numbered from the first.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Seen {
    scans: u64,
    mods: BTreeMap<String, SeenMod>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SeenMod {
    item: String,
    first: u64,
    last: u64,
}

/// Records the Workshop item of each of `mods`, the game's installed mods
/// after a scan, then gives [`renamed`]. Failing to record only logs it.
pub fn update(
    base: &Path,
    game_id: &str,
    active: Option<&[String]>,
    mods: &[Mod],
) -> Vec<RenamedMod> {
    let path = file(base, game_id);
    let mut seen: Seen = settings::read_json(&path);
    record(&mut seen, mods);
    if let Err(error) = settings::write_json(&path, &seen) {
        log::warn!("{game_id}: couldn't record the mods' Workshop items: {error:?}");
    }
    renamed_in(&seen, active.unwrap_or_default(), mods)
}

/// The `active` ids no installed mod has, each with the one mod its
/// Workshop item started shipping after the scans last saw it there, if
/// that mod isn't active. Uses what the last [`update`] recorded.
pub fn renamed(base: &Path, game_id: &str, active: &[String], mods: &[Mod]) -> Vec<RenamedMod> {
    renamed_in(&settings::read_json(&file(base, game_id)), active, mods)
}

fn file(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join(FILE)
}

fn record(seen: &mut Seen, mods: &[Mod]) {
    seen.scans += 1;
    let scan = seen.scans;
    for (found, item) in mods
        .iter()
        .filter_map(|found| Some((found, item_of(found)?)))
    {
        let entry = seen.mods.entry(found.id.id.clone()).or_insert(SeenMod {
            item: item.to_string(),
            first: scan,
            last: scan,
        });
        entry.item = item.to_string();
        entry.last = scan;
    }
}

fn renamed_in(seen: &Seen, active: &[String], mods: &[Mod]) -> Vec<RenamedMod> {
    let installed = |id: &str| mods.iter().any(|found| found.id.id == id);
    active
        .iter()
        .filter(|id| !installed(id))
        .filter_map(|from| {
            let gone = seen.mods.get(from)?;
            let mut newer = mods.iter().filter(|found| {
                let since = seen.mods.get(&found.id.id).map_or(0, |entry| entry.first);
                item_of(found) == Some(gone.item.as_str())
                    && since > gone.last
                    && !active.contains(&found.id.id)
            });
            let to = newer.next()?;
            newer.next().is_none().then(|| RenamedMod {
                from: from.clone(),
                to: to.id.id.clone(),
            })
        })
        .collect()
}

fn item_of(found: &Mod) -> Option<&str> {
    found.extra.get(WORKSHOP_ID_KEY)?.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_core::{GameId, ModId};

    fn installed(id: &str, item: Option<&str>) -> Mod {
        Mod {
            id: ModId::new(GameId::new("zomboid"), id),
            name: format!("{id} name"),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: id.into(),
            source: "workshop".into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: item.map_or(
                serde_json::Value::Null,
                |item| serde_json::json!({ "workshop_id": item }),
            ),
        }
    }

    fn temp_base(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        std::env::temp_dir().join(format!("oxisort-workshop-items-{name}-{nanos}"))
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    fn renamed_mod(from: &str, to: &str) -> RenamedMod {
        RenamedMod {
            from: from.into(),
            to: to.into(),
        }
    }

    #[test]
    fn an_item_that_now_ships_its_mod_under_another_id_suggests_it() {
        let dir = temp_base("renamed");
        let before = [
            installed("TestOld", Some("1")),
            installed("TestShared", Some("1")),
        ];
        let active = ids(&["TestOld", "TestShared"]);
        assert_eq!(update(&dir, "zomboid", Some(&active), &before), []);

        let after = [
            installed("TestNew", Some("1")),
            installed("TestShared", Some("1")),
        ];
        let suggested = vec![renamed_mod("TestOld", "TestNew")];
        assert_eq!(update(&dir, "zomboid", Some(&active), &after), suggested);
        assert_eq!(update(&dir, "zomboid", Some(&active), &after), suggested);
        assert_eq!(renamed(&dir, "zomboid", &active, &after), suggested);
    }

    #[test]
    fn an_uninstalled_item_or_a_mod_already_there_suggests_nothing() {
        let dir = temp_base("gone");
        let both = [
            installed("TestOld", Some("1")),
            installed("TestOther", Some("1")),
        ];
        update(&dir, "zomboid", Some(&ids(&["TestOld"])), &both);
        let active = ids(&["TestOld"]);
        let gone = [installed("TestLocal", None)];
        assert_eq!(update(&dir, "zomboid", Some(&active), &gone), []);
        let other_left = [installed("TestOther", Some("1"))];
        assert_eq!(update(&dir, "zomboid", Some(&active), &other_left), []);
    }

    #[test]
    fn an_item_split_in_two_new_mods_suggests_neither() {
        let dir = temp_base("split");
        let active = ids(&["TestOld"]);
        update(
            &dir,
            "zomboid",
            Some(&active),
            &[installed("TestOld", Some("1"))],
        );
        let split = [installed("TestA", Some("1")), installed("TestB", Some("1"))];
        assert_eq!(update(&dir, "zomboid", Some(&active), &split), []);
    }

    #[test]
    fn a_new_mod_already_active_is_not_suggested() {
        let dir = temp_base("active");
        let active = ids(&["TestOld", "TestNew"]);
        update(
            &dir,
            "zomboid",
            Some(&active),
            &[installed("TestOld", Some("1"))],
        );
        let after = [installed("TestNew", Some("1"))];
        assert_eq!(update(&dir, "zomboid", Some(&active), &after), []);
    }
}
