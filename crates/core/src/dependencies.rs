//! Dependencies of the active list that are installed but not active.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::Mod;

/// Ids of the installed, inactive mods that `active` requires, directly or
/// through other such mods. Breadth-first from the active list in first-seen
/// order, without duplicates. Requirements that aren't installed are skipped:
/// the validator reports those as missing.
pub fn inactive_dependencies(active: &[Mod], installed: &[Mod]) -> Vec<String> {
    let mut by_id: HashMap<&str, &Mod> = HashMap::with_capacity(installed.len());
    for found in installed {
        by_id.entry(found.id.id.as_str()).or_insert(found);
    }
    let mut seen: HashSet<&str> = active.iter().map(|m| m.id.id.as_str()).collect();
    let mut queue: VecDeque<&str> = active.iter().flat_map(requires).collect();
    let mut found = Vec::new();
    while let Some(id) = queue.pop_front() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(dependency) = by_id.get(id) {
            found.push(id.to_string());
            queue.extend(requires(dependency));
        }
    }
    found
}

fn requires(found: &Mod) -> impl Iterator<Item = &str> {
    found.requires.iter().map(String::as_str)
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
        assert_eq!(inactive_dependencies(&active, &installed), ["b", "c"]);
    }

    #[test]
    fn skips_dependencies_that_are_already_active() {
        let active = [test_mod("a").requires("b").requires("c"), test_mod("b")];
        let installed = [active[0].clone(), active[1].clone(), test_mod("c")];
        assert_eq!(inactive_dependencies(&active, &installed), ["c"]);
    }

    #[test]
    fn skips_dependencies_that_are_not_installed() {
        let active = [test_mod("a").requires("absent").requires("b")];
        let installed = [active[0].clone(), test_mod("b").requires("also-absent")];
        assert_eq!(inactive_dependencies(&active, &installed), ["b"]);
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
        assert_eq!(inactive_dependencies(&active, &installed), ["b", "c", "d"]);
    }

    #[test]
    fn terminates_on_a_cycle() {
        let active = [test_mod("a").requires("b")];
        let installed = [
            active[0].clone(),
            test_mod("b").requires("c"),
            test_mod("c").requires("b").requires("a"),
        ];
        assert_eq!(inactive_dependencies(&active, &installed), ["b", "c"]);
    }

    #[test]
    fn nothing_to_activate_without_requirements() {
        let active = [test_mod("a")];
        assert!(inactive_dependencies(&active, &active).is_empty());
    }
}
