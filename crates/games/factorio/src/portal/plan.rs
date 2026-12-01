//! What installing a mod from the portal takes: the mod plus its required
//! dependencies, resolved in chain, without what the game ships or the user
//! already has in a fitting version.

use std::collections::{HashMap, HashSet, VecDeque};

use oxisort_core::Mod;
use serde::{Deserialize, Serialize};

use super::search::fetch_full;
use super::{PortalError, PortalHttp, PortalModFull, PortalRelease, newest_release, page_url};
use crate::dependency::{DependencyKind, VersionConstraint, parse_dependency};
use crate::scanner::BASE;
use crate::version::compare;

/// The user's side: what is installed and active.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocalMods {
    /// Mod name → installed version, official mods included.
    pub installed: HashMap<String, String>,
    /// Mods shipped in `<game>/data`; never downloaded.
    pub official: HashSet<String>,
    pub active: HashSet<String>,
    /// `(active mod, mod it can't run with)`, from the active mods' `!`.
    pub incompatible: Vec<(String, String)>,
}

impl LocalMods {
    /// From the scanned mods and the active list.
    pub fn from_mods(mods: &[Mod], active: &[String]) -> Self {
        let active: HashSet<String> = active.iter().cloned().collect();
        let incompatible = mods
            .iter()
            .filter(|found| active.contains(&found.id.id))
            .flat_map(|found| {
                let owner = found.id.id.clone();
                found
                    .incompatible_with
                    .iter()
                    .map(move |other| (owner.clone(), other.clone()))
            })
            .collect();
        Self {
            installed: mods
                .iter()
                .filter_map(|m| Some((m.id.id.clone(), m.version.clone()?)))
                .collect(),
            official: mods
                .iter()
                .filter(|m| m.extra["official"] == true)
                .map(|m| m.id.id.clone())
                .collect(),
            active,
            incompatible,
        }
    }
}

/// A zip the plan needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PlannedMod {
    pub name: String,
    pub title: String,
    pub version: String,
    /// `{name}_{version}.zip`, the name the file gets in `mods`.
    pub file_name: String,
    pub download_url: String,
    pub sha1: String,
    /// The mod's portal page, to download it by hand.
    pub page_url: String,
    pub installed_version: Option<String>,
    /// The mod that needs it; `None` for the mod asked for.
    pub required_by: Option<String>,
    /// Mods this release can't run with (`!` dependencies).
    pub incompatible_with: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum MissingReason {
    NotOnPortal,
    /// No release fits the game version or the dependency's constraint.
    NoCompatibleRelease,
}

/// A required dependency the plan can't provide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct MissingDependency {
    pub name: String,
    pub required_by: Option<String>,
    /// E.g. `>= 1.2.0`.
    pub constraint: Option<String>,
    pub reason: MissingReason,
}

/// `name` can't run together with `conflicts_with`; one of them is in the
/// plan, the other planned or active.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PlanConflict {
    pub name: String,
    pub conflicts_with: String,
}

/// Mods to install, in the order found (the asked-for mod first). Optional
/// dependencies (`?`, `(?)`) are left out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct InstallPlan {
    pub mods: Vec<PlannedMod>,
    pub missing: Vec<MissingDependency>,
    pub conflicts: Vec<PlanConflict>,
}

struct Request {
    name: String,
    constraint: Option<VersionConstraint>,
    required_by: Option<String>,
}

/// The plan for installing `root` on `game_version`. Dependencies are
/// fetched from the portal as needed; `root` is already fetched.
pub fn resolve_plan(
    http: &dyn PortalHttp,
    root: &PortalModFull,
    game_version: Option<&str>,
    local: &LocalMods,
) -> Result<InstallPlan, PortalError> {
    let mut plan = InstallPlan::default();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([Request {
        name: root.summary.name.clone(),
        constraint: None,
        required_by: None,
    }]);
    while let Some(request) = queue.pop_front() {
        if !seen.insert(request.name.clone()) || already_there(&request, local) {
            continue;
        }
        let full = match request.required_by {
            None => root.clone(),
            Some(_) => match fetch_full(http, &request.name) {
                Err(PortalError::NotFound(_)) => {
                    plan.missing
                        .push(missing(&request, MissingReason::NotOnPortal));
                    continue;
                }
                other => other?,
            },
        };
        plan_one(&request, &full, game_version, local, &mut plan, &mut queue);
    }
    plan.conflicts = conflicts(&plan.mods, local);
    Ok(plan)
}

/// Adds the release `request` needs to the plan and queues its required
/// dependencies.
fn plan_one(
    request: &Request,
    full: &PortalModFull,
    game_version: Option<&str>,
    local: &LocalMods,
    plan: &mut InstallPlan,
    queue: &mut VecDeque<Request>,
) {
    let Some(release) = newest_release(&full.releases, game_version, request.constraint.as_ref())
    else {
        plan.missing
            .push(missing(request, MissingReason::NoCompatibleRelease));
        return;
    };
    let installed = local.installed.get(&request.name);
    let up_to_date =
        installed.is_some_and(|v| compare(v, &release.version).is_some_and(|o| o.is_ge()));
    if request.required_by.is_none() && up_to_date {
        return;
    }
    queue.extend(required(release, &request.name));
    plan.mods
        .push(planned(full, release, request, installed.cloned()));
}

/// Official mods, and dependencies installed in a version that fits.
fn already_there(request: &Request, local: &LocalMods) -> bool {
    if request.name == BASE || local.official.contains(&request.name) {
        return true;
    }
    let installed = local.installed.get(&request.name);
    request.required_by.is_some()
        && installed.is_some_and(|version| {
            request
                .constraint
                .as_ref()
                .is_none_or(|c| c.accepts(version) == Some(true))
        })
}

/// The release's required dependencies, `~` ones included.
fn required(release: &PortalRelease, owner: &str) -> Vec<Request> {
    release
        .info_json
        .dependencies
        .iter()
        .filter_map(|entry| parse_dependency(entry))
        .filter(|dep| {
            matches!(
                dep.kind,
                DependencyKind::Required | DependencyKind::Unordered
            )
        })
        .map(|dep| Request {
            name: dep.name,
            constraint: dep.constraint,
            required_by: Some(owner.to_string()),
        })
        .collect()
}

fn planned(
    full: &PortalModFull,
    release: &PortalRelease,
    request: &Request,
    installed_version: Option<String>,
) -> PlannedMod {
    let incompatible_with = release
        .info_json
        .dependencies
        .iter()
        .filter_map(|entry| parse_dependency(entry))
        .filter(|dep| dep.kind == DependencyKind::Incompatible)
        .map(|dep| dep.name)
        .collect();
    let name = full.summary.name.clone();
    PlannedMod {
        title: Some(full.summary.title.clone())
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| name.clone()),
        page_url: page_url(&name),
        name,
        version: release.version.clone(),
        file_name: release.file_name.clone(),
        download_url: release.download_url.clone(),
        sha1: release.sha1.clone(),
        installed_version,
        required_by: request.required_by.clone(),
        incompatible_with,
    }
}

fn missing(request: &Request, reason: MissingReason) -> MissingDependency {
    MissingDependency {
        name: request.name.clone(),
        required_by: request.required_by.clone(),
        constraint: request.constraint.as_ref().map(VersionConstraint::display),
        reason,
    }
}

/// Planned mods that exclude a planned or active mod, and active mods that
/// exclude a planned one.
fn conflicts(planned: &[PlannedMod], local: &LocalMods) -> Vec<PlanConflict> {
    let names: HashSet<&str> = planned.iter().map(|m| m.name.as_str()).collect();
    let present = |name: &str| names.contains(name) || local.active.contains(name);
    let from_plan = planned.iter().flat_map(|m| {
        m.incompatible_with
            .iter()
            .filter(|other| present(other))
            .map(|other| (m.name.clone(), other.clone()))
    });
    let from_active = local
        .incompatible
        .iter()
        .filter(|(_, other)| names.contains(other.as_str()))
        .cloned();
    from_plan
        .chain(from_active)
        .map(|(name, conflicts_with)| PlanConflict {
            name,
            conflicts_with,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::fixtures::{self, FakePortal};

    fn root() -> PortalModFull {
        serde_json::from_str(fixtures::FULL_A).expect("fixture")
    }

    fn local() -> LocalMods {
        LocalMods {
            installed: HashMap::from([
                ("base".into(), "2.1.25".into()),
                ("space-age".into(), "2.1.25".into()),
                ("test-core-g".into(), "1.0.0".into()),
                ("test-enemy-e".into(), "1.0.0".into()),
            ]),
            official: HashSet::from(["base".into(), "space-age".into()]),
            active: HashSet::from(["test-enemy-e".into()]),
            incompatible: vec![("test-enemy-e".into(), "test-lib-b".into())],
        }
    }

    fn plan(local: &LocalMods) -> InstallPlan {
        resolve_plan(&FakePortal::default(), &root(), Some("2.1.25"), local).expect("a plan")
    }

    #[test]
    fn plans_required_dependencies_in_chain() {
        let plan = plan(&local());
        let mods: Vec<(&str, &str)> = plan
            .mods
            .iter()
            .map(|m| (m.name.as_str(), m.version.as_str()))
            .collect();
        assert_eq!(
            mods,
            [
                ("test-mod-a", "2.0.0"),
                ("test-lib-b", "1.3.0"),
                ("test-unordered-f", "0.5.0"),
            ]
        );
        assert_eq!(plan.mods[1].required_by.as_deref(), Some("test-mod-a"));
        assert_eq!(
            plan.mods[0].page_url,
            "https://mods.factorio.com/mod/test-mod-a"
        );
        assert_eq!(plan.mods[0].file_name, "test-mod-a_2.0.0.zip");
    }

    #[test]
    fn reports_dependencies_the_portal_lacks() {
        let missing = plan(&local()).missing;
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].name, "test-missing-h");
        assert_eq!(missing[0].required_by.as_deref(), Some("test-lib-b"));
        assert_eq!(missing[0].reason, MissingReason::NotOnPortal);
    }

    #[test]
    fn reports_incompatible_mods_both_ways() {
        let conflicts = plan(&local()).conflicts;
        let pairs: Vec<(&str, &str)> = conflicts
            .iter()
            .map(|c| (c.name.as_str(), c.conflicts_with.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [
                ("test-mod-a", "test-enemy-e"),
                ("test-enemy-e", "test-lib-b")
            ]
        );
    }

    #[test]
    fn skips_dependencies_installed_in_a_fitting_version() {
        let mut local = local();
        local.installed.insert("test-lib-b".into(), "1.2.5".into());
        let names: Vec<String> = plan(&local).mods.into_iter().map(|m| m.name).collect();
        assert_eq!(names, ["test-mod-a", "test-unordered-f"]);
        local.installed.insert("test-lib-b".into(), "1.0.0".into());
        let too_old = plan(&local);
        assert_eq!(too_old.mods[1].name, "test-lib-b");
        assert_eq!(too_old.mods[1].installed_version.as_deref(), Some("1.0.0"));
    }

    #[test]
    fn an_up_to_date_mod_needs_nothing() {
        let mut local = local();
        local.installed.insert("test-mod-a".into(), "2.0.0".into());
        assert_eq!(plan(&local), InstallPlan::default());
    }

    #[test]
    fn no_fitting_release_is_missing() {
        let plan = resolve_plan(&FakePortal::default(), &root(), Some("0.18.0"), &local())
            .expect("a plan");
        assert!(plan.mods.is_empty());
        assert_eq!(plan.missing[0].reason, MissingReason::NoCompatibleRelease);
    }

    #[test]
    fn network_errors_stop_the_plan() {
        let offline = FakePortal {
            offline: true,
            ..FakePortal::default()
        };
        assert!(matches!(
            resolve_plan(&offline, &root(), Some("2.1.25"), &local()),
            Err(PortalError::Network(_))
        ));
    }
}
