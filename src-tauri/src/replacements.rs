//! "Use This Instead" replacements: downloaded on demand, cached per game in
//! `<config dir>/<game_id>/replacements.json.gz`, and parsed by the adapter.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Duration;

use oxisort_core::{GameAdapter, Mod, Replacement};
use serde::Serialize;

use crate::error::CommandError;
use crate::remote_db;

const FILE_NAME: &str = "replacements.json.gz";
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);
/// End-to-end tests point this at a local server; unset in normal use.
const URL_VAR: &str = "OXISORT_REPLACEMENTS_URL";

/// When the database was downloaded and how many replacements it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ReplacementsInfo {
    /// Seconds since the Unix epoch.
    pub downloaded_at: u64,
    pub count: u32,
}

/// An installed mod that has a suggested replacement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ModReplacement {
    pub mod_id: String,
    pub mod_name: String,
    pub replacement_name: String,
    /// Whether the replacement is already installed.
    pub installed: bool,
    /// Whether the replacement has a page to open.
    pub has_page: bool,
}

/// The cached replacements and their download time, or `None` if never downloaded.
pub fn load(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Option<(Vec<Replacement>, u64)>, CommandError> {
    let Some((bytes, modified_at)) = remote_db::read_cache(base, game_id, FILE_NAME) else {
        return Ok(None);
    };
    Ok(Some((adapter.parse_replacements(&bytes)?, modified_at)))
}

/// Downloads, checks that the adapter can parse it, then caches it.
pub fn update(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Vec<Replacement>, CommandError> {
    let url = download_url(adapter)
        .ok_or_else(|| CommandError::Internal(format!("{game_id} has no replacements")))?;
    let bytes = remote_db::download(&url, DOWNLOAD_TIMEOUT)?;
    let replacements = adapter.parse_replacements(&bytes)?;
    remote_db::write_cache(base, game_id, FILE_NAME, &bytes)?;
    Ok(replacements)
}

fn download_url(adapter: &dyn GameAdapter) -> Option<String> {
    match std::env::var(URL_VAR) {
        Ok(url) if !url.is_empty() => Some(url),
        _ => adapter.replacements_url().map(str::to_string),
    }
}

/// The replacement suggested for `mod_id`, if any.
pub fn find<'a>(replacements: &'a [Replacement], mod_id: &str) -> Option<&'a Replacement> {
    replacements.iter().find(|entry| entry.mod_id == mod_id)
}

/// The scanned `mods` that have a replacement, in scan order, one per id. A
/// mod that is itself the replacement (same Workshop item) is left out.
pub fn outdated_mods(mods: &[Mod], replacements: &[Replacement]) -> Vec<ModReplacement> {
    let mut by_id: HashMap<&str, &Replacement> = HashMap::new();
    for entry in replacements {
        by_id.entry(entry.mod_id.as_str()).or_insert(entry);
    }
    let installed_ids: HashSet<&str> = mods.iter().map(|found| found.id.id.as_str()).collect();
    let workshop_ids: HashSet<&str> = mods.iter().filter_map(workshop_id).collect();
    let mut seen = HashSet::new();
    mods.iter()
        .filter(|found| seen.insert(found.id.id.as_str()))
        .filter_map(|found| {
            let entry = by_id.get(found.id.id.as_str())?;
            let remote = entry.remote_id.as_deref();
            if remote.is_some() && workshop_id(found) == remote {
                return None;
            }
            let by_package = entry.replacement_id != entry.mod_id
                && installed_ids.contains(entry.replacement_id.as_str());
            Some(ModReplacement {
                mod_id: found.id.id.clone(),
                mod_name: found.name.clone(),
                replacement_name: entry.name.clone(),
                installed: by_package || remote.is_some_and(|id| workshop_ids.contains(id)),
                has_page: remote.is_some(),
            })
        })
        .collect()
}

fn workshop_id(found: &Mod) -> Option<&str> {
    found.extra.get("workshop_id")?.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_core::{GameId, ModId};

    fn installed(id: &str, workshop: Option<&str>) -> Mod {
        Mod {
            id: ModId {
                game: GameId::new("rimworld"),
                id: id.into(),
            },
            name: format!("{id} name"),
            version: None,
            description: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: id.into(),
            source: "local".into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: workshop.map_or(
                serde_json::Value::Null,
                |id| serde_json::json!({ "workshop_id": id }),
            ),
        }
    }

    fn rule(old: &str, new: &str, remote: Option<&str>) -> Replacement {
        Replacement {
            mod_id: old.into(),
            replacement_id: new.into(),
            name: format!("{new} name"),
            remote_id: remote.map(str::to_string),
        }
    }

    #[test]
    fn lists_installed_mods_with_a_replacement_and_whether_it_is_installed() {
        let mods = [
            installed("old.a", None),
            installed("old.b", None),
            installed("new.a", None),
            installed("fine", None),
        ];
        let rules = [
            rule("old.a", "new.a", Some("9")),
            rule("old.b", "new.b", None),
        ];
        let found = outdated_mods(&mods, &rules);
        let summary: Vec<_> = found
            .iter()
            .map(|entry| (entry.mod_id.as_str(), entry.installed, entry.has_page))
            .collect();
        assert_eq!(summary, [("old.a", true, true), ("old.b", false, false)]);
        assert_eq!(found[0].replacement_name, "new.a name");
    }

    #[test]
    fn a_replacement_that_reuses_the_package_id_is_told_apart_by_workshop_id() {
        let rules = [rule("same.id", "same.id", Some("9"))];
        let old = outdated_mods(&[installed("same.id", Some("1"))], &rules);
        assert_eq!(old.len(), 1);
        assert!(!old[0].installed);
        let new = outdated_mods(&[installed("same.id", Some("9"))], &rules);
        assert!(new.is_empty());
    }
}
