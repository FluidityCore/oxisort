//! The game's remote mod catalog (e.g. RimWorld's Steam Workshop Database):
//! downloaded on demand, cached per game in `<config dir>/<game_id>/catalog.json`,
//! parsed by the adapter and indexed here by mod id and by remote id.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::path::Path;

use oxisort_core::{CatalogMod, GameAdapter};
use serde::Serialize;

use crate::database_source::{self, Database};
use crate::error::CommandError;
use crate::remote_db;

const DATABASE: Database = Database::Catalog;

/// What the UI shows about the catalog: how old it is and how big.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct CatalogStatus {
    /// Seconds since the Unix epoch.
    pub downloaded_at: u64,
    pub mod_count: u32,
}

/// What the catalog knows about a mod the UI asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct CatalogEntry {
    pub mod_id: String,
    pub name: String,
    pub remote_id: String,
}

/// A mod the catalog advises against downloading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct BlacklistedMod {
    pub remote_id: String,
    pub name: String,
    /// Why it is blacklisted; may be empty.
    pub comment: String,
}

/// A parsed catalog with lookups by mod id and by remote id.
pub struct Catalog {
    downloaded_at: u64,
    mods: Vec<CatalogMod>,
    by_mod_id: HashMap<String, usize>,
    by_remote_id: HashMap<String, usize>,
}

impl Catalog {
    /// Indexes `mods`. Several remote items can share a mod id (forks,
    /// re-uploads, translations): the first one that isn't a translation wins.
    pub fn new(mods: Vec<CatalogMod>, downloaded_at: u64) -> Self {
        let mut by_mod_id: HashMap<String, usize> = HashMap::new();
        let mut by_remote_id = HashMap::with_capacity(mods.len());
        for (index, found) in mods.iter().enumerate() {
            by_remote_id.insert(found.remote_id.clone(), index);
            let Some(id) = &found.mod_id else { continue };
            match by_mod_id.entry(id.clone()) {
                Entry::Vacant(slot) => {
                    slot.insert(index);
                }
                Entry::Occupied(mut slot) => {
                    if is_translation(&mods[*slot.get()]) && !is_translation(found) {
                        slot.insert(index);
                    }
                }
            }
        }
        Self {
            downloaded_at,
            mods,
            by_mod_id,
            by_remote_id,
        }
    }

    pub fn status(&self) -> CatalogStatus {
        CatalogStatus {
            downloaded_at: self.downloaded_at,
            mod_count: u32::try_from(self.mods.len()).unwrap_or(u32::MAX),
        }
    }

    /// The catalog item for a game-specific mod id.
    pub fn by_mod_id(&self, mod_id: &str) -> Option<&CatalogMod> {
        self.by_mod_id.get(mod_id).map(|&index| &self.mods[index])
    }

    /// The catalog item for a remote id.
    pub fn by_remote_id(&self, remote_id: &str) -> Option<&CatalogMod> {
        self.by_remote_id
            .get(remote_id)
            .map(|&index| &self.mods[index])
    }

    /// The `remote_ids` the catalog blacklists, in the order asked.
    pub fn blacklisted(&self, remote_ids: &[String]) -> Vec<BlacklistedMod> {
        remote_ids
            .iter()
            .filter_map(|id| {
                let found = self.by_remote_id(id)?;
                Some(BlacklistedMod {
                    remote_id: id.clone(),
                    name: found.name.clone(),
                    comment: found.blacklist.clone()?,
                })
            })
            .collect()
    }

    /// Name and remote id of each of `mod_ids` the catalog knows, in that order.
    pub fn entries(&self, mod_ids: &[String]) -> Vec<CatalogEntry> {
        mod_ids
            .iter()
            .filter_map(|id| {
                let found = self.by_mod_id(id)?;
                Some(CatalogEntry {
                    mod_id: id.clone(),
                    name: found.name.clone(),
                    remote_id: found.remote_id.clone(),
                })
            })
            .collect()
    }
}

fn is_translation(found: &CatalogMod) -> bool {
    !found.translation_of.is_empty()
}

/// The cached catalog, or `None` if it was never downloaded.
pub fn load(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Option<Catalog>, CommandError> {
    let Some((bytes, modified_at)) = remote_db::read_cache(base, game_id, DATABASE.file_name())
    else {
        return Ok(None);
    };
    let mods = adapter.parse_catalog(&bytes)?;
    Ok(Some(Catalog::new(mods, modified_at)))
}

/// Downloads, checks that the adapter can parse it, then caches it.
pub fn update(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Catalog, CommandError> {
    let mods = database_source::update_cached(base, game_id, DATABASE, adapter, |bytes| {
        adapter.parse_catalog(bytes)
    })?;
    Ok(Catalog::new(mods, remote_db::now_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(remote_id: &str, mod_id: Option<&str>, name: &str, translates: &[&str]) -> CatalogMod {
        CatalogMod {
            remote_id: remote_id.into(),
            mod_id: mod_id.map(str::to_string),
            name: name.into(),
            requires: vec![],
            translation_of: translates.iter().map(|id| id.to_string()).collect(),
            blacklist: None,
        }
    }

    fn catalog() -> Catalog {
        Catalog::new(
            vec![
                item("1", Some("a.mod"), "A (Spanish)", &["9"]),
                item("2", Some("a.mod"), "A", &[]),
                item("3", Some("a.mod"), "A fork", &[]),
                item("4", None, "No package id", &[]),
                item("5", Some("b.mod"), "B", &[]),
            ],
            1234,
        )
    }

    #[test]
    fn looks_up_by_remote_id_and_by_mod_id() {
        let catalog = catalog();
        assert_eq!(
            catalog.by_remote_id("4").map(|m| m.name.as_str()),
            Some("No package id")
        );
        assert_eq!(
            catalog.by_mod_id("b.mod").map(|m| m.remote_id.as_str()),
            Some("5")
        );
        assert!(catalog.by_mod_id("c.mod").is_none() && catalog.by_remote_id("6").is_none());
    }

    #[test]
    fn a_shared_mod_id_prefers_the_first_item_that_is_not_a_translation() {
        assert_eq!(
            catalog().by_mod_id("a.mod").map(|m| m.remote_id.as_str()),
            Some("2")
        );
    }

    #[test]
    fn entries_keep_the_asked_order_and_leave_out_unknown_mods() {
        let asked = ["b.mod".to_string(), "zzz".to_string(), "a.mod".to_string()];
        let entries = catalog().entries(&asked);
        assert_eq!(
            entries,
            vec![
                CatalogEntry {
                    mod_id: "b.mod".into(),
                    name: "B".into(),
                    remote_id: "5".into()
                },
                CatalogEntry {
                    mod_id: "a.mod".into(),
                    name: "A".into(),
                    remote_id: "2".into()
                },
            ]
        );
    }

    #[test]
    fn blacklisted_lists_only_the_marked_items_among_those_asked() {
        let mut bad = item("7", Some("bad.mod"), "Bad", &[]);
        bad.blacklist = Some("Breaks saves".into());
        let catalog = Catalog::new(vec![item("5", Some("b.mod"), "B", &[]), bad], 0);
        let asked = ["5".to_string(), "7".to_string(), "99".to_string()];
        assert_eq!(
            catalog.blacklisted(&asked),
            vec![BlacklistedMod {
                remote_id: "7".into(),
                name: "Bad".into(),
                comment: "Breaks saves".into()
            }]
        );
    }

    #[test]
    fn status_counts_every_item() {
        assert_eq!(
            catalog().status(),
            CatalogStatus {
                downloaded_at: 1234,
                mod_count: 5
            }
        );
    }

    #[test]
    fn load_reads_the_per_game_cache_and_is_none_without_one() {
        let base = std::env::temp_dir().join(format!("oxisort-catalog-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let game = crate::test_support::ExampleGame;
        assert!(
            load(&base, "example", &game)
                .expect("no cache is fine")
                .is_none()
        );

        remote_db::write_cache(&base, "example", DATABASE.file_name(), b"{}").expect("write cache");
        let loaded = load(&base, "example", &game)
            .expect("loads")
            .expect("cached");
        assert_eq!(loaded.status().mod_count, 0);
        assert!(loaded.status().downloaded_at > 0);
        std::fs::remove_dir_all(&base).expect("clean up");
    }
}
