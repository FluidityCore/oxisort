//! Updating the installed mods from the portal: which ones have a newer
//! release that fits the game (`GET /api/mods?namelist=…`, no account), and
//! the plan that installs those releases with the dependencies they add.
//! The zips are installed like any portal install (see `install`).

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::api::ModList;
use super::search::{encode, fetch_full, has_update};
use super::{InstallPlan, LocalMods, PortalError, PortalHttp, page_url, resolve_plan};
use crate::scanner::BASE;
use crate::version::compare;

/// Names per request, to keep the address short.
const NAMES_PER_REQUEST: usize = 50;

/// An installed mod the portal has a newer, compatible release of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortalUpdate {
    pub name: String,
    pub title: String,
    pub installed_version: String,
    pub latest_version: String,
    pub page_url: String,
}

/// The installed mods that can be updated: the game's own are never touched.
fn updatable(local: &LocalMods) -> Vec<&String> {
    let mut names: Vec<&String> = local
        .installed
        .keys()
        .filter(|name| !local.official.contains(*name) && name.as_str() != BASE)
        .collect();
    names.sort();
    names
}

/// The installed mods (not the game's own) with a newer release that fits
/// `game_version`, by name. Only the installed mods are asked about.
pub fn find_updates(
    http: &dyn PortalHttp,
    local: &LocalMods,
    game_version: Option<&str>,
) -> Result<Vec<PortalUpdate>, PortalError> {
    let mut found = Vec::new();
    for names in updatable(local).chunks(NAMES_PER_REQUEST) {
        let query: Vec<String> = names.iter().map(|name| encode(name)).collect();
        let path = format!(
            "/api/mods?page_size=max&namelist={}",
            query.join("&namelist=")
        );
        let list: ModList = serde_json::from_str(&http.get_json(&path)?)
            .map_err(|e| PortalError::Malformed(e.to_string()))?;
        for listed in list.results {
            let Some(installed) = local.installed.get(&listed.name) else {
                continue;
            };
            if !names.contains(&&listed.name) || !has_update(Some(installed), &listed, game_version)
            {
                continue;
            }
            found.push(update_of(&listed, installed));
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

fn update_of(listed: &super::PortalMod, installed: &str) -> PortalUpdate {
    let title = Some(listed.title.clone()).filter(|title| !title.is_empty());
    PortalUpdate {
        title: title.unwrap_or_else(|| listed.name.clone()),
        page_url: page_url(&listed.name),
        installed_version: installed.to_string(),
        latest_version: listed
            .latest_release
            .as_ref()
            .map(|release| release.version.clone())
            .unwrap_or_default(),
        name: listed.name.clone(),
    }
}

/// One plan for updating `names`: each mod's release plus the dependencies it
/// newly needs, every zip once. Names that aren't installed, or are the
/// game's own, are left out.
pub fn plan_updates(
    http: &dyn PortalHttp,
    names: &[String],
    game_version: Option<&str>,
    local: &LocalMods,
) -> Result<InstallPlan, PortalError> {
    let allowed = updatable(local);
    let mut merged = InstallPlan::default();
    for name in names.iter().filter(|name| allowed.contains(name)) {
        let full = fetch_full(http, name)?;
        merge(&mut merged, resolve_plan(http, &full, game_version, local)?);
    }
    Ok(merged)
}

/// Adds `plan` to `into`; a mod planned twice keeps its newest release.
fn merge(into: &mut InstallPlan, plan: InstallPlan) {
    for planned in plan.mods {
        match into.mods.iter_mut().find(|have| have.name == planned.name) {
            Some(have) if compare(&planned.version, &have.version) == Some(Ordering::Greater) => {
                *have = planned;
            }
            Some(_) => {}
            None => into.mods.push(planned),
        }
    }
    for missing in plan.missing {
        if !into.missing.contains(&missing) {
            into.missing.push(missing);
        }
    }
    for conflict in plan.conflicts {
        if !into.conflicts.contains(&conflict) {
            into.conflicts.push(conflict);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;
    use crate::portal::fixtures::FakePortal;

    fn local(installed: &[(&str, &str)]) -> LocalMods {
        LocalMods {
            installed: installed
                .iter()
                .map(|(name, version)| (name.to_string(), version.to_string()))
                .collect::<HashMap<_, _>>(),
            official: HashSet::from(["space-age".to_string()]),
            ..LocalMods::default()
        }
    }

    fn names(updates: &[PortalUpdate]) -> Vec<&str> {
        updates.iter().map(|u| u.name.as_str()).collect()
    }

    #[test]
    fn asks_only_about_the_installed_mods_and_finds_the_newer_ones() {
        let portal = FakePortal::default();
        let local = local(&[
            ("base", "2.0.0"),
            ("space-age", "2.0.0"),
            ("test-mod-a", "1.0.0"),
            ("rails", "1.0.0"),
        ]);
        let found = find_updates(&portal, &local, Some("2.0.28")).expect("updates");
        assert_eq!(names(&found), ["test-mod-a"]);
        assert_eq!(found[0].installed_version, "1.0.0");
        assert_eq!(found[0].latest_version, "2.0.0");
        assert_eq!(
            portal.requests.borrow().as_slice(),
            ["/api/mods?page_size=max&namelist=rails&namelist=test-mod-a"]
        );
    }

    #[test]
    fn an_up_to_date_or_incompatible_mod_has_no_update() {
        let portal = FakePortal::default();
        let current = local(&[("test-mod-a", "2.0.0")]);
        let found = find_updates(&portal, &current, Some("2.0.28")).expect("ok");
        assert!(found.is_empty());
        let old_game = local(&[("test-mod-a", "1.0.0")]);
        let found = find_updates(&portal, &old_game, Some("1.1.110")).expect("ok");
        assert!(found.is_empty());
    }

    #[test]
    fn plans_the_update_with_the_dependencies_it_adds() {
        let local = local(&[("test-mod-a", "1.0.0"), ("test-core-g", "1.0.0")]);
        let names = ["test-mod-a".to_string(), "space-age".to_string()];
        let plan =
            plan_updates(&FakePortal::default(), &names, Some("2.0.28"), &local).expect("a plan");
        let planned: Vec<(&str, &str)> = plan
            .mods
            .iter()
            .map(|m| (m.name.as_str(), m.version.as_str()))
            .collect();
        assert_eq!(
            planned,
            [
                ("test-mod-a", "2.0.0"),
                ("test-lib-b", "1.3.0"),
                ("test-unordered-f", "0.5.0"),
            ]
        );
        assert_eq!(plan.mods[0].installed_version.as_deref(), Some("1.0.0"));
        assert_eq!(plan.mods[1].installed_version, None);
    }

    #[test]
    fn a_dependency_shared_by_several_updates_is_planned_once() {
        let local = local(&[("test-mod-a", "1.0.0")]);
        let names = ["test-mod-a".to_string()];
        let one =
            plan_updates(&FakePortal::default(), &names, Some("2.0.28"), &local).expect("a plan");
        let mut merged = InstallPlan::default();
        merge(&mut merged, one.clone());
        merge(&mut merged, one.clone());
        assert_eq!(merged, one);
    }
}
