//! Load-order sorting by tiers and dependencies.
//!
//! Tiering adapted from RimSort app/controllers/sort_controller.py (GPL-3.0).
//! Unlike RimSort, ties keep the current order instead of sorting by name.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use petgraph::Direction;
use serde::{Deserialize, Serialize};

use crate::graph::LoadGraph;
use crate::{Mod, ModId};

/// Which related mods a tier pulls in along with its members.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum Pull {
    None,
    /// Everything the members need to load after (for "load first" tiers).
    Dependencies,
    /// Everything that loads after the members (for "load last" tiers).
    Dependents,
}

/// A group of mods sorted together. Tiers load in the order they are listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct Tier {
    pub name: String,
    /// Member ids, in preferred order when no rule decides between them.
    pub members: Vec<String>,
    pub pull: Pull,
}

/// Game-provided sorting data (e.g. "Harmony and Core first").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SortRules {
    pub tiers: Vec<Tier>,
    /// Tier for mods not claimed by any other tier.
    pub default_tier: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize, specta::Type)]
pub enum SortError {
    #[error("dependency cycles found: {0:?}")]
    Cycle(Vec<Vec<ModId>>),
}

/// Sorts `active` (in its current order) into a valid load order.
///
/// Relations to mods that aren't active, or that cross tiers, are ignored.
pub fn sort(active: &[Mod], rules: &SortRules) -> Result<Vec<ModId>, SortError> {
    let graph = LoadGraph::build(active);
    let tier_of = assign_tiers(&graph, rules);
    let tier_count = rules.tiers.len().max(rules.default_tier + 1);

    let mut order = Vec::with_capacity(graph.len());
    let mut cycles = Vec::new();
    for tier in 0..tier_count {
        let nodes: Vec<usize> = (0..graph.len()).filter(|&i| tier_of[i] == tier).collect();
        let ranks = member_ranks(&graph, rules.tiers.get(tier));
        match topo_order(&graph, &nodes, &ranks) {
            Ok(sorted) => order.extend(sorted),
            Err(stuck) => cycles.extend(graph.cycles(&stuck)),
        }
    }
    if !cycles.is_empty() {
        let ids = |cycle: Vec<usize>| {
            cycle
                .into_iter()
                .map(|i| graph.mods[i].id.clone())
                .collect()
        };
        return Err(SortError::Cycle(cycles.into_iter().map(ids).collect()));
    }
    Ok(order
        .into_iter()
        .map(|i| graph.mods[i].id.clone())
        .collect())
}

/// The first tier that claims a mod wins; the rest go to the default tier.
fn assign_tiers(graph: &LoadGraph, rules: &SortRules) -> Vec<usize> {
    let mut tier_of: Vec<Option<usize>> = vec![None; graph.len()];
    for (index, tier) in rules.tiers.iter().enumerate() {
        if index == rules.default_tier {
            continue;
        }
        let seeds = tier.members.iter().filter_map(|id| graph.index_of(id));
        let claimed = match tier.pull {
            Pull::None => seeds.collect(),
            Pull::Dependencies => graph.reachable(seeds, Direction::Incoming),
            Pull::Dependents => graph.reachable(seeds, Direction::Outgoing),
        };
        for node in claimed {
            tier_of[node].get_or_insert(index);
        }
    }
    tier_of
        .into_iter()
        .map(|t| t.unwrap_or(rules.default_tier))
        .collect()
}

/// Position of each tier member in the tier's preferred order.
fn member_ranks(graph: &LoadGraph, tier: Option<&Tier>) -> HashMap<usize, usize> {
    let members = tier.map(|t| t.members.as_slice()).unwrap_or_default();
    members
        .iter()
        .enumerate()
        .filter_map(|(rank, id)| graph.index_of(id).map(|node| (node, rank)))
        .collect()
}

/// Kahn's algorithm over `nodes`. Ties go to the preferred member order, then
/// to the current order. Returns the stuck nodes if a cycle blocks progress.
fn topo_order(
    graph: &LoadGraph,
    nodes: &[usize],
    ranks: &HashMap<usize, usize>,
) -> Result<Vec<usize>, Vec<usize>> {
    let in_tier: HashSet<usize> = nodes.iter().copied().collect();
    let mut pending: HashMap<usize, usize> = nodes
        .iter()
        .map(|&node| {
            let before = graph
                .neighbors(node, Direction::Incoming)
                .filter(|p| in_tier.contains(p));
            (node, before.count())
        })
        .collect();
    let priority = |node: usize| Reverse((ranks.get(&node).copied().unwrap_or(usize::MAX), node));
    let mut ready: BinaryHeap<_> = nodes
        .iter()
        .filter(|n| pending[n] == 0)
        .map(|&n| priority(n))
        .collect();

    let mut sorted = Vec::with_capacity(nodes.len());
    while let Some(Reverse((_, node))) = ready.pop() {
        sorted.push(node);
        for next in graph.neighbors(node, Direction::Outgoing) {
            if let Some(count) = pending.get_mut(&next) {
                *count -= 1;
                if *count == 0 {
                    ready.push(priority(next));
                }
            }
        }
    }
    if sorted.len() == nodes.len() {
        return Ok(sorted);
    }
    let done: HashSet<usize> = sorted.into_iter().collect();
    Err(nodes
        .iter()
        .copied()
        .filter(|n| !done.contains(n))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ModBuilder, ids, test_mod};

    fn rules(tiers: Vec<Tier>, default_tier: usize) -> SortRules {
        SortRules {
            tiers,
            default_tier,
        }
    }

    fn tier(members: &[&str], pull: Pull) -> Tier {
        Tier {
            name: "test".into(),
            members: members.iter().map(|m| m.to_string()).collect(),
            pull,
        }
    }

    fn single_tier() -> SortRules {
        rules(vec![tier(&[], Pull::None)], 0)
    }

    #[test]
    fn unrelated_mods_keep_their_current_order() {
        let mods = [test_mod("c"), test_mod("a"), test_mod("b")];
        assert_eq!(
            ids(&sort(&mods, &single_tier()).expect("no cycle")),
            ["c", "a", "b"]
        );
    }

    #[test]
    fn dependency_chain_is_reordered() {
        let mods = [
            test_mod("a").requires("b"),
            test_mod("b").load_after("c"),
            test_mod("c"),
        ];
        assert_eq!(
            ids(&sort(&mods, &single_tier()).expect("no cycle")),
            ["c", "b", "a"]
        );
    }

    #[test]
    fn optional_dependencies_only_order_mods_that_are_present() {
        let optional = crate::Dependency {
            optional: true,
            ..crate::Dependency::required("b")
        };
        let mods = [test_mod("a").dependency(optional), test_mod("b")];
        assert_eq!(ids(&sort(&mods, &single_tier()).unwrap()), ["b", "a"]);
        assert_eq!(ids(&sort(&mods[..1], &single_tier()).unwrap()), ["a"]);
    }

    #[test]
    fn load_before_moves_a_mod_up() {
        let mods = [test_mod("a"), test_mod("b").load_before("a")];
        assert_eq!(
            ids(&sort(&mods, &single_tier()).expect("no cycle")),
            ["b", "a"]
        );
    }

    #[test]
    fn relations_to_inactive_mods_are_ignored() {
        let mods = [test_mod("a").requires("missing"), test_mod("b")];
        assert_eq!(
            ids(&sort(&mods, &single_tier()).expect("no cycle")),
            ["a", "b"]
        );
    }

    #[test]
    fn first_tier_loads_first_in_member_order_and_pulls_dependencies() {
        let rules = rules(
            vec![
                tier(&["core", "harmony"], Pull::Dependencies),
                tier(&[], Pull::None),
            ],
            1,
        );
        let mods = [
            test_mod("x"),
            test_mod("harmony").requires("lib"),
            test_mod("lib"),
            test_mod("core"),
        ];
        assert_eq!(
            ids(&sort(&mods, &rules).expect("no cycle")),
            ["core", "lib", "harmony", "x"]
        );
    }

    #[test]
    fn last_tier_pulls_dependents() {
        let rules = rules(
            vec![tier(&[], Pull::None), tier(&["late"], Pull::Dependents)],
            0,
        );
        let mods = [
            test_mod("late"),
            test_mod("after-late").load_after("late"),
            test_mod("x"),
        ];
        assert_eq!(
            ids(&sort(&mods, &rules).expect("no cycle")),
            ["x", "late", "after-late"]
        );
    }

    #[test]
    fn cycles_are_reported_with_their_members() {
        let mods = [
            test_mod("a").load_after("b"),
            test_mod("b").load_after("a"),
            test_mod("c").load_after("a"),
        ];
        let Err(SortError::Cycle(cycles)) = sort(&mods, &single_tier()) else {
            panic!("expected a cycle");
        };
        assert_eq!(cycles.len(), 1);
        assert_eq!(ids(&cycles[0]), ["a", "b"]);
    }
}
