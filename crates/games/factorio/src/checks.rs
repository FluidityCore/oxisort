//! Dependency checks core doesn't make for Factorio: `~` dependencies, which
//! stay out of `Mod::requires` so they don't change the order, and version
//! constraints other than `>=`.

use std::collections::{HashMap, HashSet};

use oxisort_core::{Issue, IssueKind, Mod, Severity};

use crate::dependency::parse_dependency;

/// Active mods missing one of their `~` dependencies.
pub fn missing_unordered(active: &[Mod], installed: &HashSet<String>) -> Vec<Issue> {
    let ids: HashSet<&str> = active.iter().map(|m| m.id.id.as_str()).collect();
    active
        .iter()
        .flat_map(|found| {
            strings(found, "unordered_requires")
                .filter(|dep| !ids.contains(dep))
                .map(|dep| Issue {
                    kind: IssueKind::MissingDependency {
                        installed: installed.contains(dep),
                    },
                    severity: Severity::Error,
                    mod_id: found.id.clone(),
                    related: vec![dep.to_string()],
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Code of the issue for a constraint other than `>=` that the active
/// dependency doesn't meet (core words `>=` itself, as "or newer").
const BROKEN_CONSTRAINT: &str = "factorio_version_constraint";

/// Active dependencies whose version breaks a constraint. `related` holds
/// the dependency and its constraint, e.g. `test-mod-b < 2.0.0`.
pub fn broken_constraints(active: &[Mod]) -> Vec<Issue> {
    let by_id: HashMap<&str, &Mod> = active.iter().map(|m| (m.id.id.as_str(), m)).collect();
    let mut issues = Vec::new();
    for found in active {
        for entry in strings(found, "version_checks") {
            let Some(dep) = parse_dependency(entry) else {
                continue;
            };
            let Some((constraint, target)) = dep.constraint.zip(by_id.get(dep.name.as_str()))
            else {
                continue;
            };
            let Some(version) = target.version.as_deref() else {
                continue;
            };
            if constraint.accepts(version) == Some(false) {
                issues.push(Issue {
                    kind: IssueKind::GameSpecific {
                        code: BROKEN_CONSTRAINT.into(),
                    },
                    severity: Severity::Warning,
                    mod_id: found.id.clone(),
                    related: vec![format!("{} {}", dep.name, constraint.display())],
                });
            }
        }
    }
    issues
}

fn strings<'a>(found: &'a Mod, key: &str) -> impl Iterator<Item = &'a str> {
    found.extra[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_str())
}
