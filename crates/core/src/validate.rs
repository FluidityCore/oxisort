//! Problems with a mod list: missing or incompatible mods, duplicates,
//! unsupported game versions and order violations.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{Dependency, Mod, ModId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum IssueKind {
    /// `installed` tells whether the dependency is installed but inactive.
    MissingDependency {
        installed: bool,
    },
    Incompatible,
    /// The same id is installed more than once; `related` holds the paths.
    Duplicate,
    UnsupportedVersion,
    /// `related` holds the dependency id, required version and active version.
    DependencyVersion,
    /// The mod is placed before mods in `related` it must load after, or with
    /// `before`, after mods it must load before.
    OrderViolation {
        before: bool,
    },
    /// A problem only one game has, found by its adapter. `code` names it
    /// and the UI words it in its own language (like [`crate::KnownIssue`]);
    /// `related` holds its details.
    GameSpecific {
        code: String,
    },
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
/// Use [`validate_with_versions`] to also check minimum dependency versions.
pub fn validate(
    active: &[Mod],
    installed: &[Mod],
    game_version: Option<&str>,
    use_alternatives: bool,
) -> Vec<Issue> {
    validate_with_versions(
        active,
        installed,
        game_version,
        use_alternatives,
        &|_, _| None,
    )
}

/// Like [`validate`], also checking minimum mod versions with a game-provided
/// pure comparator. Unknown or missing versions do not produce warnings.
pub fn validate_with_versions(
    active: &[Mod],
    installed: &[Mod],
    game_version: Option<&str>,
    use_alternatives: bool,
    compare: &dyn Fn(&str, &str) -> Option<Ordering>,
) -> Vec<Issue> {
    let position: HashMap<&str, usize> = active
        .iter()
        .enumerate()
        .map(|(i, m)| (m.id.id.as_str(), i))
        .rev()
        .collect();
    let installed_ids: HashSet<&str> = installed.iter().map(|m| m.id.id.as_str()).collect();

    let mut issues = missing_dependencies(active, &position, &installed_ids, use_alternatives);
    issues.extend(dependency_versions(active, use_alternatives, compare));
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
        for dep in found.requires.iter().filter(|dep| !dep.optional) {
            let mut satisfiers = found.satisfiers(&dep.id, use_alternatives);
            if satisfiers.any(|id| position.contains_key(id)) {
                continue;
            }
            let kind = IssueKind::MissingDependency {
                installed: found
                    .satisfiers(&dep.id, use_alternatives)
                    .any(|id| installed.contains(id)),
            };
            issues.push(issue(kind, found, vec![dep.id.clone()]));
        }
    }
    issues
}

fn dependency_versions(
    active: &[Mod],
    use_alternatives: bool,
    compare: &dyn Fn(&str, &str) -> Option<Ordering>,
) -> Vec<Issue> {
    let by_id: HashMap<&str, &Mod> = active.iter().rev().map(|m| (m.id.id.as_str(), m)).collect();
    active
        .iter()
        .flat_map(|found| {
            found.requires.iter().filter_map(|dep| {
                insufficient_version(found, dep, &by_id, use_alternatives, compare)
            })
        })
        .collect()
}

fn insufficient_version(
    found: &Mod,
    dep: &Dependency,
    active: &HashMap<&str, &Mod>,
    use_alternatives: bool,
    compare: &dyn Fn(&str, &str) -> Option<Ordering>,
) -> Option<Issue> {
    let required = dep.required_version.as_deref()?;
    let mut insufficient = None;
    for candidate in found
        .satisfiers(&dep.id, use_alternatives)
        .filter_map(|id| active.get(id))
    {
        let version = candidate.version.as_deref()?;
        if compare(version, required) != Some(Ordering::Less) {
            return None;
        }
        insufficient.get_or_insert(*candidate);
    }
    let candidate = insufficient?;
    Some(issue(
        IssueKind::DependencyVersion,
        found,
        vec![
            candidate.id.id.clone(),
            required.into(),
            candidate.version.clone()?,
        ],
    ))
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
            .map(|dep| &dep.id)
            .chain(&found.load_after)
            .filter(|id| pos(id).is_some_and(|p| p > index));
        let early_after = found
            .load_before
            .iter()
            .filter(|id| pos(id).is_some_and(|p| p < index));
        issues.extend(order_violation(found, late_deps, false));
        issues.extend(order_violation(found, early_after, true));
    }
    issues
}

/// One issue for the mods `found` is on the wrong side of, if any.
fn order_violation<'a>(
    found: &Mod,
    ids: impl Iterator<Item = &'a String>,
    before: bool,
) -> Option<Issue> {
    let mut related: Vec<String> = ids.cloned().collect();
    related.dedup();
    let kind = IssueKind::OrderViolation { before };
    (!related.is_empty()).then(|| issue(kind, found, related))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ModBuilder, test_mod};

    fn kinds(issues: &[Issue]) -> Vec<IssueKind> {
        issues.iter().map(|i| i.kind.clone()).collect()
    }

    #[test]
    fn clean_list_has_no_issues() {
        let mods = [test_mod("b"), test_mod("a").requires("b").supports("1.7")];
        assert!(validate(&mods, &mods, Some("1.7"), false).is_empty());
    }

    fn versioned(optional: bool) -> Mod {
        test_mod("a").dependency(Dependency {
            id: "b".into(),
            optional,
            required_version: Some("v10".into()),
        })
    }

    /// Test-game versions use a prefix and an integer, not lexical ordering.
    fn compare_versions(actual: &str, required: &str) -> Option<Ordering> {
        let parse = |v: &str| v.strip_prefix('v')?.parse::<u32>().ok();
        Some(parse(actual)?.cmp(&parse(required)?))
    }

    fn check_versions(mods: &[Mod], alternatives: bool) -> Vec<Issue> {
        validate_with_versions(mods, mods, None, alternatives, &compare_versions)
    }

    #[test]
    fn optional_dependencies_can_be_absent_or_installed_but_inactive() {
        let active = [versioned(true)];
        let installed = [active[0].clone(), test_mod("b").version("v2")];
        assert!(validate(&active, &active, None, false).is_empty());
        let issues = validate_with_versions(&active, &installed, None, false, &compare_versions);
        assert!(issues.is_empty());
    }

    #[test]
    fn insufficient_active_version_warns_for_required_and_optional_dependencies() {
        for optional in [false, true] {
            let mods = [test_mod("b").version("v2"), versioned(optional)];
            let issues = check_versions(&mods, false);
            assert_eq!(kinds(&issues), [IssueKind::DependencyVersion]);
            assert_eq!(issues[0].severity, Severity::Warning);
            assert_eq!(issues[0].mod_id.id, "a");
            assert_eq!(issues[0].related, ["b", "v10", "v2"]);
        }
    }

    #[test]
    fn sufficient_unknown_and_unspecified_versions_do_not_warn() {
        for version in [None, Some("v10"), Some("v11"), Some("custom")] {
            let mut dependency = test_mod("b");
            dependency.version = version.map(str::to_string);
            let mods = [dependency, versioned(false)];
            assert!(check_versions(&mods, false).is_empty());
            // The default validator does not assume a version syntax.
            assert!(validate(&mods, &mods, None, false).is_empty());
        }
        let mods = [test_mod("b").version("v2"), test_mod("a").requires("b")];
        assert!(check_versions(&mods, false).is_empty());
    }

    #[test]
    fn default_validation_does_not_guess_a_version_order() {
        let mods = [test_mod("b").version("v2"), versioned(false)];
        assert!(validate(&mods, &mods, None, false).is_empty());
    }

    #[test]
    fn active_optional_dependencies_keep_their_ordering_constraint() {
        let mods = [versioned(true), test_mod("b").version("v11")];
        assert_eq!(
            kinds(&check_versions(&mods, false)),
            [IssueKind::OrderViolation { before: false }]
        );
    }

    #[test]
    fn inactive_versioned_dependency_is_only_reported_as_missing() {
        let active = [versioned(false)];
        let installed = [active[0].clone(), test_mod("b").version("v2")];
        let issues = validate_with_versions(&active, &installed, None, false, &compare_versions);
        assert_eq!(
            kinds(&issues),
            [IssueKind::MissingDependency { installed: true }]
        );
    }

    #[test]
    fn active_alternatives_must_also_meet_the_minimum_version() {
        let mods = [
            test_mod("b-dev").version("v2"),
            versioned(false).alternative("b", "b-dev"),
        ];
        let issues = check_versions(&mods, true);
        assert_eq!(kinds(&issues), [IssueKind::DependencyVersion]);
        assert_eq!(issues[0].related, ["b-dev", "v10", "v2"]);
        assert_eq!(
            kinds(&check_versions(&mods, false)),
            [IssueKind::MissingDependency { installed: false },]
        );
    }

    #[test]
    fn any_sufficient_or_unknown_active_alternative_satisfies_the_version() {
        for version in ["v11", "custom"] {
            let mods = [
                test_mod("b").version("v2"),
                test_mod("b-dev").version(version),
                versioned(false).alternative("b", "b-dev"),
            ];
            assert!(check_versions(&mods, true).is_empty());
            assert_eq!(
                kinds(&check_versions(&mods, false)),
                [IssueKind::DependencyVersion]
            );
        }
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
        let violators: Vec<(&str, &IssueKind)> = issues
            .iter()
            .map(|i| (i.mod_id.id.as_str(), &i.kind))
            .collect();
        assert_eq!(
            violators,
            [
                ("a", &IssueKind::OrderViolation { before: false }),
                ("d", &IssueKind::OrderViolation { before: true }),
            ]
        );
    }

    #[test]
    fn a_mod_out_of_place_both_ways_gets_one_issue_per_direction() {
        let mods = [
            test_mod("b"),
            test_mod("a").load_after("c").load_before("b"),
            test_mod("c"),
        ];
        let issues: Vec<(IssueKind, Vec<String>)> = validate(&mods, &mods, None, false)
            .into_iter()
            .map(|i| (i.kind, i.related))
            .collect();
        assert_eq!(
            issues,
            [
                (
                    IssueKind::OrderViolation { before: false },
                    vec!["c".into()]
                ),
                (IssueKind::OrderViolation { before: true }, vec!["b".into()]),
            ]
        );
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
