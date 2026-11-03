//! Load-order graph shared by the sorter and the validator.
//!
//! An edge `a → b` means "`a` must load before `b`".

use std::collections::{HashMap, HashSet, VecDeque};

use petgraph::Direction;
use petgraph::algo::tarjan_scc;
use petgraph::graph::{DiGraph, NodeIndex};

use crate::Mod;

pub(crate) struct LoadGraph<'a> {
    /// Active mods without duplicate ids, in their current order.
    pub mods: Vec<&'a Mod>,
    index: HashMap<&'a str, usize>,
    graph: DiGraph<(), ()>,
}

impl<'a> LoadGraph<'a> {
    pub fn build(active: &'a [Mod]) -> Self {
        let mut mods = Vec::with_capacity(active.len());
        let mut index = HashMap::with_capacity(active.len());
        for found in active {
            if !index.contains_key(found.id.id.as_str()) {
                index.insert(found.id.id.as_str(), mods.len());
                mods.push(found);
            }
        }
        let mut graph = DiGraph::with_capacity(mods.len(), mods.len());
        for _ in &mods {
            graph.add_node(());
        }
        let mut load_graph = Self { mods, index, graph };
        load_graph.add_edges();
        load_graph
    }

    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.index.get(id).copied()
    }

    pub fn len(&self) -> usize {
        self.mods.len()
    }

    fn add_edges(&mut self) {
        let mut edges = Vec::new();
        for (i, found) in self.mods.iter().enumerate() {
            let after = found
                .requires
                .iter()
                .map(|dep| &dep.id)
                .chain(&found.load_after);
            edges.extend(after.filter_map(|id| self.index_of(id)).map(|j| (j, i)));
            edges.extend(
                found
                    .load_before
                    .iter()
                    .filter_map(|id| self.index_of(id))
                    .map(|j| (i, j)),
            );
        }
        for (from, to) in edges.into_iter().filter(|(from, to)| from != to) {
            self.graph
                .update_edge(NodeIndex::new(from), NodeIndex::new(to), ());
        }
    }

    /// Mods that must load before (`Incoming`) or after (`Outgoing`) `node`.
    pub fn neighbors(&self, node: usize, direction: Direction) -> impl Iterator<Item = usize> + '_ {
        self.graph
            .neighbors_directed(NodeIndex::new(node), direction)
            .map(|n| n.index())
    }

    /// `seeds` plus everything reachable from them in `direction`.
    pub fn reachable(
        &self,
        seeds: impl IntoIterator<Item = usize>,
        direction: Direction,
    ) -> Vec<usize> {
        let mut seen: HashSet<usize> = HashSet::new();
        let mut queue: VecDeque<usize> = seeds.into_iter().collect();
        while let Some(node) = queue.pop_front() {
            if seen.insert(node) {
                queue.extend(self.neighbors(node, direction));
            }
        }
        let mut found: Vec<usize> = seen.into_iter().collect();
        found.sort_unstable();
        found
    }

    /// Groups of mods (subset of `nodes`) that form dependency cycles.
    pub fn cycles(&self, nodes: &[usize]) -> Vec<Vec<usize>> {
        let keep: HashSet<usize> = nodes.iter().copied().collect();
        let sub = self.graph.filter_map(
            |n, _| keep.contains(&n.index()).then_some(n.index()),
            |_, _| Some(()),
        );
        let mut cycles: Vec<Vec<usize>> = tarjan_scc(&sub)
            .into_iter()
            .filter(|scc| scc.len() > 1)
            .map(|scc| {
                let mut members: Vec<usize> = scc.iter().map(|n| sub[*n]).collect();
                members.sort_unstable();
                members
            })
            .collect();
        cycles.sort();
        cycles
    }
}
