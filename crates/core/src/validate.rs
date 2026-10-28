//! Problems with a mod list: missing or incompatible mods, duplicates,
//! unsupported game versions and order violations.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{Mod, ModId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum IssueKind {
    /// `installed` tells whether the dependency is installed but inactive.
    MissingDependency {
        installed: bool,
    },
    Incompatible,
    /// The same id is installed more than once; `related` holds the paths.
    Duplicate,
    UnsupportedVersion,
    /// The mod is placed before a mod it must load after (or vice versa).
    OrderViolation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct Issue {
    pub kind: IssueKind,
    pub severity: Severity,
    pub mod_id: ModId,
    pub related: Vec<String>,
}

/// Checks `active` (in load order) against everything `installed`. With
/// `use_alternatives`, an active alternative satisfies a requirement.
pub fn validate(
    active: &[Mod],
    installed: &[Mod],
    game_version: Option<&str>,
    use_alternatives: bool,
) -> Vec<Issue> {
    let position: HashMap<&str, usize> = active
        .iter()
        .enumerate()
        .map(|(i, m)| (m.id.id.as_str(), i))
        .rev()
        .collect();
    let installed_ids: HashSet<&str> = installed.iter().map(|m| m.id.id.as_str()).collect();

    let mut issues = missing_dependencies(active, &position, &installed_ids, use_alternatives);
    issues.extend(incompatibilities(active, &position));
    issues.extend(duplicates(installed));
    issues.extend(
        game_version
            .map(|v| unsupported_versions(active, v))
            .unwrap_or_default(),
    );
    issues.extend(order_violations(active, &position));
    issues
}

fn issue(kind: IssueKind, found: &Mod, related: Vec<String>) -> Issue {
    let severity = match kind {
        IssueKind::MissingDependency { .. } | IssueKind::Incompatible => Severity::Error,
        _ => Severity::Warning,
    };
    Issue {
        kind,
        severity,
        mod_id: found.id.clone(),
        related,
    }
}

fn missing_dependencies(
    active: &[Mod],
    position: &HashMap<&str, usize>,
    installed: &HashSet<&str>,
    use_alternatives: bool,
) -> Vec<Issue> {
    let mut issues = Vec::new();
    for found in active {
        for dep in &found.requires {
            let mut satisfiers = found.satisfiers(dep, use_alternatives);
            if satisfiers.any(|id| position.contains_key(id)) {
                continue;
            }
            let kind = IssueKind::MissingDependency {
                installed: found
                    .satisfiers(dep, use_alternatives)
                    .any(|id| installed.contains(id)),
            };
            issues.push(issue(kind, found, vec![dep.clone()]));
        }
    }
    issues
}

/// Reported once per pair, whichever side declares it.
fn incompatibilities(active: &[Mod], position: &HashMap<&str, usize>) -> Vec<Issue> {
    let mut seen: HashSet<(&str, &str)> = HashSet::new();
    let mut issues = Vec::new();
    for found in active {
        let me = found.id.id.as_str();
        for other in found
            .incompatible_with
            .iter()
            .filter(|o| position.contains_key(o.as_str()))
        {
            let pair = if me < other.as_str() {
                (me, other.as_str())
            } else {
                (other.as_str(), me)
            };
            if seen.insert(pair) {
                issues.push(issue(IssueKind::Incompatible, found, vec![other.clone()]));
            }
        }
    }
    issues
}

fn duplicates(installed: &[Mod]) -> Vec<Issue> {
    let mut by_id: HashMap<&str, Vec<&Mod>> = HashMap::new();
    for found in installed {
        by_id.entry(found.id.id.as_str()).or_default().push(found);
    }
    let mut issues: Vec<Issue> = by_id
        .into_values()
        .filter(|copies| copies.len() > 1)
        .map(|copies| {
            let paths = copies
                .iter()
                .map(|m| m.path.display().to_string())
                .collect();
            issue(IssueKind::Duplicate, copies[0], paths)
        })
        .collect();
    issues.sort_by(|a, b| a.mod_id.id.cmp(&b.mod_id.id));
    issues
}

/// Mods that declare supported versions without the game's. A declared
/// `1.7` matches game versions `1.7` and `1.7.<build>`.
fn unsupported_versions(active: &[Mod], game_version: &str) -> Vec<Issue> {
    let supports = |v: &String| v == game_version || game_version.starts_with(&format!("{v}."));
    active
        .iter()
        .filter(|m| !m.supported_versions.is_empty() && !m.supported_versions.iter().any(supports))
        .map(|m| {
            issue(
                IssueKind::UnsupportedVersion,
                m,
                vec![game_version.to_string()],
            )
        })
        .collect()
}

fn order_violations(active: &[Mod], position: &HashMap<&str, usize>) -> Vec<Issue> {
    let mut issues = Vec::new();
    for (index, found) in active.iter().enumerate() {
        let pos = |id: &String| position.get(id.as_str()).copied();
        let late_deps = found
            .requires
            .iter()
            .chain(&found.load_after)
            .filter(|id| pos(id).is_some_and(|p| p > index));
        let early_after = found
            .load_before
            .iter()
            .filter(|id| pos(id).is_some_and(|p| p < index));
        let mut related: Vec<String> = late_deps.chain(early_after).cloned().collect();
        related.dedup();
        if !related.is_empty() {
            issues.push(issue(IssueKind::OrderViolation, found, related));
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ModBuilder, test_mod};

    fn kinds(issues: &[Issue]) -> Vec<IssueKind> {
        issues.iter().map(|i| i.kind).collect()
    }

    #[test]
    fn clean_list_has_no_issues() {
        let mods = [test_mod("b"), test_mod("a").requires("b").supports("1.7")];
        assert!(validate(&mods, &mods, Some("1.7"), false).is_empty());
    }

    #[test]
    fn missing_dependency_tells_if_it_is_installed() {
        let inactive = test_mod("installed-dep");
        let active = [test_mod("a").requires("installed-dep").requires("absent")];
        let installed = [active[0].clone(), inactive];
        let issues = validate(&active, &installed, None, false);
        assert_eq!(
            kinds(&issues),
            [
                IssueKind::MissingDependency { installed: true },
                IssueKind::MissingDependency { installed: false }
            ]
        );
        assert_eq!(issues[0].severity, Severity::Error);
    }

    #[test]
    fn incompatible_pair_is_reported_once() {
        let mods = [
            test_mod("a").incompatible_with("b"),
            test_mod("b").incompatible_with("a"),
        ];
        assert_eq!(
            kinds(&validate(&mods, &mods, None, false)),
            [IssueKind::Incompatible]
        );
    }

    #[test]
    fn duplicates_list_every_path() {
        let installed = [test_mod("a").at("local/a"), test_mod("a").at("workshop/1")];
        let issues = validate(&[], &installed, None, false);
        assert_eq!(kinds(&issues), [IssueKind::Duplicate]);
        assert_eq!(issues[0].related.len(), 2);
    }

    #[test]
    fn unsupported_version_skips_mods_without_versions() {
        let mods = [
            test_mod("old").supports("1.6"),
            test_mod("any"),
            test_mod("new").supports("1.7"),
        ];
        let issues = validate(&mods, &mods, Some("1.7"), false);
        assert_eq!(kinds(&issues), [IssueKind::UnsupportedVersion]);
        assert_eq!(issues[0].mod_id.id, "old");
    }

    #[test]
    fn order_violations_catch_both_directions() {
        let mods = [
            test_mod("a").load_after("b"),
            test_mod("b"),
            test_mod("c"),
            test_mod("d").load_before("c"),
        ];
        let issues = validate(&mods, &mods, None, false);
        let violators: Vec<&str> = issues.iter().map(|i| i.mod_id.id.as_str()).collect();
        assert_eq!(violators, ["a", "d"]);
    }

    #[test]
    fn an_active_alternative_satisfies_the_requirement_only_when_enabled() {
        let active = [
            test_mod("a").requires("b").alternative("b", "b-dev"),
            test_mod("b-dev"),
        ];
        assert!(validate(&active, &active, None, true).is_empty());
        let issues = validate(&active, &active, None, false);
        assert_eq!(
            kinds(&issues),
            [IssueKind::MissingDependency { installed: false }]
        );
        assert_eq!(issues[0].related, ["b"]);
    }

    #[test]
    fn an_inactive_alternative_counts_as_installed() {
        let active = [test_mod("a").requires("b").alternative("b", "b-dev")];
        let installed = [active[0].clone(), test_mod("b-dev")];
        let on = validate(&active, &installed, None, true);
        let off = validate(&active, &installed, None, false);
        let expected = |installed| [IssueKind::MissingDependency { installed }];
        assert_eq!(kinds(&on), expected(true));
        assert_eq!(kinds(&off), expected(false));
    }
}
