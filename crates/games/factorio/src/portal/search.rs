//! Text search without an account: the portal's own search needs a login,
//! so Oxisort keeps the whole mod list (`GET /api/mods?page_size=max`) in a
//! cache file and searches it locally.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::api::ModList;
use super::{PortalError, PortalHttp, PortalMod, PortalModFull, is_compatible};
use crate::version::compare;

/// How long the cached list is used before it is fetched again.
pub const CACHE_MAX_AGE_SECS: u64 = 24 * 60 * 60;

const LIST_PATH: &str = "/api/mods?page_size=max";

/// The cached mod list and when it was fetched (seconds since the epoch).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PortalCache {
    pub fetched_at: u64,
    pub mods: Vec<PortalMod>,
}

impl PortalCache {
    pub fn is_fresh(&self, now: u64) -> bool {
        now.saturating_sub(self.fetched_at) < CACHE_MAX_AGE_SECS
    }
}

/// A missing or unreadable cache is no cache.
pub fn read_cache(path: &Path) -> Option<PortalCache> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub fn write_cache(path: &Path, cache: &PortalCache) -> Result<(), PortalError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let text = serde_json::to_vec(cache).map_err(|e| PortalError::File(e.to_string()))?;
    fs::write(path, text)?;
    Ok(())
}

/// Every mod on the portal: the cache at `cache_path` while it is fresh
/// (unless `refresh`), else a new list, which is cached. When the portal
/// can't be reached, an old cache is still used.
pub fn portal_list(
    http: &dyn PortalHttp,
    cache_path: &Path,
    now: u64,
    refresh: bool,
) -> Result<Vec<PortalMod>, PortalError> {
    let cached = read_cache(cache_path);
    if let Some(cache) = cached.as_ref().filter(|c| !refresh && c.is_fresh(now)) {
        return Ok(cache.mods.clone());
    }
    let fetched = http.get_json(LIST_PATH).and_then(|text| {
        serde_json::from_str::<ModList>(&text).map_err(|e| PortalError::Malformed(e.to_string()))
    });
    match (fetched, cached) {
        (Ok(list), _) => {
            let cache = PortalCache {
                fetched_at: now,
                mods: list.results,
            };
            write_cache(cache_path, &cache)?;
            Ok(cache.mods)
        }
        (Err(PortalError::Network(_)), Some(old)) => Ok(old.mods),
        (Err(error), _) => Err(error),
    }
}

/// A mod's details and releases (`GET /api/mods/{name}/full`).
pub fn fetch_full(http: &dyn PortalHttp, name: &str) -> Result<PortalModFull, PortalError> {
    let text = http
        .get_json(&format!("/api/mods/{}/full", encode(name)))
        .map_err(|error| match error {
            PortalError::NotFound(_) => PortalError::NotFound(name.to_string()),
            other => other,
        })?;
    serde_json::from_str(&text).map_err(|e| PortalError::Malformed(e.to_string()))
}

/// Percent-encodes a mod name for a URL path (names may hold spaces).
pub(super) fn encode(name: &str) -> String {
    name.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                (byte as char).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

/// A search result, with what is installed locally.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct PortalSearchHit {
    pub item: PortalMod,
    pub thumbnail_url: Option<String>,
    pub installed_version: Option<String>,
    /// The portal's latest release is newer than the installed one and fits
    /// the game.
    pub update_available: bool,
}

/// One page of results; `page` counts from 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct PortalSearchPage {
    pub hits: Vec<PortalSearchHit>,
    pub page: u32,
    pub page_size: u32,
    pub total: u32,
}

/// Mods matching `query` (in name, title, owner or summary, ignoring case),
/// best first: exact name, then name prefix, then title, then the rest;
/// more downloads first within each. An empty query lists every mod by
/// downloads. `installed` maps mod names to their installed versions.
pub fn search(
    mods: &[PortalMod],
    query: &str,
    page: u32,
    page_size: u32,
    installed: &HashMap<String, String>,
    game_version: Option<&str>,
) -> PortalSearchPage {
    let query = query.trim().to_lowercase();
    let mut ranked: Vec<(u8, &PortalMod)> = mods
        .iter()
        .filter_map(|found| Some((rank(found, &query)?, found)))
        .collect();
    ranked.sort_by_key(|(rank, found)| (*rank, Reverse(found.downloads_count)));
    let (page, page_size) = (page.max(1), page_size.max(1));
    let start = (page - 1) as usize * page_size as usize;
    let hits = ranked
        .iter()
        .skip(start)
        .take(page_size as usize)
        .map(|(_, found)| hit(found, installed, game_version))
        .collect();
    PortalSearchPage {
        hits,
        page,
        page_size,
        total: u32::try_from(ranked.len()).unwrap_or(u32::MAX),
    }
}

/// Lower is better; `None` when the mod doesn't match.
fn rank(found: &PortalMod, query: &str) -> Option<u8> {
    let name = found.name.to_lowercase();
    let contains = |text: &str| text.to_lowercase().contains(query);
    if query.is_empty() || name == query {
        Some(0)
    } else if name.starts_with(query) {
        Some(1)
    } else if contains(&found.title) {
        Some(2)
    } else if name.contains(query) || contains(&found.owner) || contains(&found.summary) {
        Some(3)
    } else {
        None
    }
}

/// Whether the portal's latest release of `found` is newer than the
/// `installed` version and fits the game.
pub(super) fn has_update(installed: Option<&str>, found: &PortalMod, game: Option<&str>) -> bool {
    match (installed, &found.latest_release) {
        (Some(local), Some(latest)) => {
            is_compatible(latest.info_json.factorio_version.as_deref(), game)
                && compare(&latest.version, local).is_some_and(|o| o.is_gt())
        }
        _ => false,
    }
}

fn hit(
    found: &PortalMod,
    installed: &HashMap<String, String>,
    game: Option<&str>,
) -> PortalSearchHit {
    let installed_version = installed.get(&found.name).cloned();
    let update_available = has_update(installed_version.as_deref(), found, game);
    PortalSearchHit {
        item: found.clone(),
        thumbnail_url: found.thumbnail_url(),
        installed_version,
        update_available,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::fixtures::{self, FakePortal};
    use crate::test_support::TempDir;

    fn listed() -> Vec<PortalMod> {
        serde_json::from_str::<ModList>(fixtures::LIST)
            .expect("fixture")
            .results
    }

    fn names(page: &PortalSearchPage) -> Vec<&str> {
        page.hits.iter().map(|h| h.item.name.as_str()).collect()
    }

    #[test]
    fn ranks_name_then_prefix_then_title_then_the_rest() {
        let page = search(&listed(), "RAILS", 1, 10, &HashMap::new(), None);
        assert_eq!(
            names(&page),
            ["rails", "rails-plus", "mod-rails", "test-mod-a"]
        );
        assert_eq!(page.total, 4);
        let by_owner = search(&listed(), "tester", 1, 10, &HashMap::new(), None);
        assert_eq!(names(&by_owner), ["test-mod-a"]);
        assert!(
            search(&listed(), "nothing", 1, 10, &HashMap::new(), None)
                .hits
                .is_empty()
        );
    }

    #[test]
    fn pages_through_the_results() {
        let first = search(&listed(), "", 1, 3, &HashMap::new(), None);
        assert_eq!(names(&first), ["mod-rails", "test-mod-a", "rails-plus"]);
        let second = search(&listed(), "", 2, 3, &HashMap::new(), None);
        assert_eq!(names(&second), ["rails"]);
        assert_eq!(second.total, 4);
        assert!(
            search(&listed(), "", 3, 3, &HashMap::new(), None)
                .hits
                .is_empty()
        );
    }

    #[test]
    fn marks_installed_mods_and_updates() {
        let installed = HashMap::from([("test-mod-a".to_string(), "1.0.0".to_string())]);
        let page = search(&listed(), "test-mod-a", 1, 10, &installed, Some("2.1.25"));
        assert_eq!(page.hits[0].installed_version.as_deref(), Some("1.0.0"));
        assert!(page.hits[0].update_available);
        let old_game = search(&listed(), "test-mod-a", 1, 10, &installed, Some("1.1.110"));
        assert!(!old_game.hits[0].update_available);
    }

    #[test]
    fn uses_a_fresh_cache_and_refreshes_a_stale_one() {
        let tmp = TempDir::new("factorio-portal-cache");
        let path = tmp.path().join("portal-mods.json");
        let portal = FakePortal::default();
        assert_eq!(
            portal_list(&portal, &path, 1000, false).map(|m| m.len()),
            Ok(4)
        );
        assert_eq!(read_cache(&path).map(|c| c.fetched_at), Some(1000));
        let later = 1000 + CACHE_MAX_AGE_SECS - 1;
        portal_list(&portal, &path, later, false).expect("cached");
        assert_eq!(portal.requests.borrow().len(), 1);
        portal_list(&portal, &path, later, true).expect("refreshed");
        portal_list(&portal, &path, later + CACHE_MAX_AGE_SECS, false).expect("stale");
        assert_eq!(portal.requests.borrow().len(), 3);
    }

    #[test]
    fn an_old_cache_serves_when_offline() {
        let tmp = TempDir::new("factorio-portal-offline");
        let path = tmp.path().join("portal-mods.json");
        let offline = FakePortal {
            offline: true,
            ..FakePortal::default()
        };
        assert!(portal_list(&offline, &path, 0, false).is_err());
        let old = PortalCache {
            fetched_at: 0,
            mods: listed(),
        };
        write_cache(&path, &old).expect("cache written");
        assert_eq!(portal_list(&offline, &path, 1_000_000, true), Ok(old.mods));
    }

    #[test]
    fn encodes_names_for_the_url() {
        assert_eq!(encode("Test Mod C"), "Test%20Mod%20C");
        assert_eq!(encode("test-mod_a.1"), "test-mod_a.1");
    }
}
