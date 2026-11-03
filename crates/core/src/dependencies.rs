//! Dependencies of the active list that are installed but not active.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::Mod;

/// Ids of the installed, inactive mods that `active` requires, directly or
/// through other such mods. Breadth-first from the active list in first-seen
/// order, without duplicates. Requirements that aren't installed are skipped:
/// the validator reports those as missing. With `use_alternatives`, a
/// requirement is met by any active alternative, and otherwise falls back on
/// the first installed alternative when the required mod itself isn't installed.
pub fn inactive_dependencies(
    active: &[Mod],
    installed: &[Mod],
    use_alternatives: bool,
) -> Vec<String> {
    let mut by_id: HashMap<&str, &Mod> = HashMap::with_capacity(installed.len());
    for found in installed {
        by_id.entry(found.id.id.as_str()).or_insert(found);
    }
    let mut seen: HashSet<&str> = active.iter().map(|m| m.id.id.as_str()).collect();
    let mut queue: VecDeque<&Mod> = active.iter().collect();
    let mut found = Vec::new();
    while let Some(current) = queue.pop_front() {
        for dep in current.requires.iter().filter(|dep| !dep.optional) {
            if current
                .satisfiers(&dep.id, use_alternatives)
                .any(|id| seen.contains(id))
            {
                continue;
            }
            let installed_satisfier = current
                .satisfiers(&dep.id, use_alternatives)
                .find_map(|id| by_id.get(id).map(|&m| (id, m)));
            if let Some((id, dependency)) = installed_satisfier {
                seen.insert(id);
                found.push(id.to_string());
                queue.push_back(dependency);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ModBuilder, test_mod};

    #[test]
    fn follows_a_chain_of_inactive_mods() {
        let active = [test_mod("a").requires("b")];
        let installed = [
            active[0].clone(),
            test_mod("b").requires("c"),
            test_mod("c"),
        ];
        assert_eq!(
            inactive_dependencies(&active, &installed, false),
            ["b", "c"]
        );
    }

    #[test]
    fn skips_dependencies_that_are_already_active() {
        let active = [test_mod("a").requires("b").requires("c"), test_mod("b")];
        let installed = [active[0].clone(), active[1].clone(), test_mod("c")];
        assert_eq!(inactive_dependencies(&active, &installed, false), ["c"]);
    }

    #[test]
    fn skips_dependencies_that_are_not_installed() {
        let active = [test_mod("a").requires("absent").requires("b")];
        let installed = [active[0].clone(), test_mod("b").requires("also-absent")];
        assert_eq!(inactive_dependencies(&active, &installed, false), ["b"]);
    }

    #[test]
    fn goes_breadth_first_without_duplicates() {
        let active = [test_mod("a").requires("b").requires("c")];
        let installed = [
            active[0].clone(),
            test_mod("b").requires("d"),
            test_mod("c").requires("d"),
            test_mod("d"),
        ];
        assert_eq!(
            inactive_dependencies(&active, &installed, false),
            ["b", "c", "d"]
        );
    }

    #[test]
    fn terminates_on_a_cycle() {
        let active = [test_mod("a").requires("b")];
        let installed = [
            active[0].clone(),
            test_mod("b").requires("c"),
            test_mod("c").requires("b").requires("a"),
        ];
        assert_eq!(
            inactive_dependencies(&active, &installed, false),
            ["b", "c"]
        );
    }

    #[test]
    fn nothing_to_activate_without_requirements() {
        let active = [test_mod("a")];
        assert!(inactive_dependencies(&active, &active, false).is_empty());
    }

    #[test]
    fn optional_dependencies_are_not_activated_even_through_required_chains() {
        let optional = crate::Dependency {
            optional: true,
            ..crate::Dependency::required("c")
        };
        let active = [test_mod("a").requires("b").dependency(optional.clone())];
        let installed = [
            active[0].clone(),
            test_mod("b").dependency(optional).alternative("c", "c-dev"),
            test_mod("c"),
            test_mod("c-dev"),
        ];
        assert_eq!(inactive_dependencies(&active, &installed, true), ["b"]);
    }

    #[test]
    fn an_active_alternative_satisfies_the_requirement() {
        let active = [
            test_mod("a").requires("b").alternative("b", "b-dev"),
            test_mod("b-dev"),
        ];
        let installed = [active[0].clone(), active[1].clone(), test_mod("b")];
        assert!(inactive_dependencies(&active, &installed, true).is_empty());
        assert_eq!(inactive_dependencies(&active, &installed, false), ["b"]);
    }

    #[test]
    fn an_installed_alternative_stands_in_for_a_missing_mod() {
        let active = [test_mod("a").requires("b").alternative("b", "b-dev")];
        let installed = [
            active[0].clone(),
            test_mod("b-dev").requires("c"),
            test_mod("c"),
        ];
        assert_eq!(
            inactive_dependencies(&active, &installed, true),
            ["b-dev", "c"]
        );
        assert!(inactive_dependencies(&active, &installed, false).is_empty());
    }

    #[test]
    fn the_required_mod_is_preferred_over_its_alternatives() {
        let active = [test_mod("a").requires("b").alternative("b", "b-dev")];
        let installed = [active[0].clone(), test_mod("b-dev"), test_mod("b")];
        assert_eq!(inactive_dependencies(&active, &installed, true), ["b"]);
    }
}
