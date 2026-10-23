//! Extra load-order rules from an outside source (e.g. a community database),
//! merged on top of what each mod declares about itself.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{Mod, SortRules};

/// Relations a rule source adds to one mod.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ExtraRelations {
    pub load_after: Vec<String>,
    pub load_before: Vec<String>,
    pub incompatible_with: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct RuleSet {
    /// Extra relations by mod id.
    pub relations: BTreeMap<String, ExtraRelations>,
    /// Extra tier members by tier name (see [`crate::Tier::name`]).
    pub tier_members: BTreeMap<String, Vec<String>>,
}

impl RuleSet {
    /// `mods` with these relations added, without duplicating existing ones.
    pub fn apply_to_mods(&self, mods: &[Mod]) -> Vec<Mod> {
        mods.iter()
            .map(|found| match self.relations.get(&found.id.id) {
                Some(extra) => with_relations(found, extra),
                None => found.clone(),
            })
            .collect()
    }

    /// `rules` with the extra members added to the tiers they name. Names
    /// that match no tier are ignored.
    pub fn apply_to_sort_rules(&self, rules: &SortRules) -> SortRules {
        let mut merged = rules.clone();
        for tier in &mut merged.tiers {
            if let Some(extra) = self.tier_members.get(&tier.name) {
                merge(&mut tier.members, extra);
            }
        }
        merged
    }

    /// Only the rules for `ids`, e.g. the installed mods.
    pub fn restricted_to<'a>(&self, ids: impl IntoIterator<Item = &'a str>) -> RuleSet {
        let wanted: HashSet<&str> = ids.into_iter().collect();
        RuleSet {
            relations: self
                .relations
                .iter()
                .filter(|(id, _)| wanted.contains(id.as_str()))
                .map(|(id, extra)| (id.clone(), extra.clone()))
                .collect(),
            tier_members: self
                .tier_members
                .iter()
                .map(|(tier, ids)| {
                    let kept = ids.iter().filter(|id| wanted.contains(id.as_str()));
                    (tier.clone(), kept.cloned().collect::<Vec<_>>())
                })
                .filter(|(_, ids)| !ids.is_empty())
                .collect(),
        }
    }
}

fn with_relations(found: &Mod, extra: &ExtraRelations) -> Mod {
    let mut updated = found.clone();
    merge(&mut updated.load_after, &extra.load_after);
    merge(&mut updated.load_before, &extra.load_before);
    merge(&mut updated.incompatible_with, &extra.incompatible_with);
    updated
}

/// Appends the ids of `extra` that `target` doesn't have yet, in order.
fn merge(target: &mut Vec<String>, extra: &[String]) {
    for id in extra {
        if !target.contains(id) {
            target.push(id.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ModBuilder, test_mod};
    use crate::{Pull, Tier};

    fn rules() -> RuleSet {
        let extra = ExtraRelations {
            load_after: vec!["b".into(), "c".into()],
            load_before: vec![],
            incompatible_with: vec!["d".into()],
        };
        RuleSet {
            relations: BTreeMap::from([("a".to_string(), extra)]),
            tier_members: BTreeMap::from([
                ("early".to_string(), vec!["top".to_string()]),
                ("late".to_string(), vec!["bottom".to_string()]),
                ("missing".to_string(), vec!["ghost".to_string()]),
            ]),
        }
    }

    #[test]
    fn relations_are_added_without_duplicates() {
        let mods = [test_mod("a").load_after("b"), test_mod("x")];
        let applied = rules().apply_to_mods(&mods);
        assert_eq!(applied[0].load_after, ["b", "c"]);
        assert_eq!(applied[0].incompatible_with, ["d"]);
        assert_eq!(applied[1], mods[1]);
    }

    #[test]
    fn tier_members_join_the_tier_with_that_name() {
        let tier = |name: &str, members: &[&str]| Tier {
            name: name.into(),
            members: members.iter().map(|m| m.to_string()).collect(),
            pull: Pull::None,
        };
        let base = SortRules {
            tiers: vec![
                tier("early", &["core"]),
                tier("default", &[]),
                tier("late", &[]),
            ],
            default_tier: 1,
        };
        let merged = rules().apply_to_sort_rules(&base);
        assert_eq!(merged.tiers[0].members, ["core", "top"]);
        assert!(merged.tiers[1].members.is_empty());
        assert_eq!(merged.tiers[2].members, ["bottom"]);
    }

    #[test]
    fn restricting_keeps_only_matching_ids() {
        let restricted = rules().restricted_to(["a", "bottom"]);
        assert_eq!(restricted.relations.keys().collect::<Vec<_>>(), ["a"]);
        assert_eq!(
            restricted.tier_members,
            BTreeMap::from([("late".to_string(), vec!["bottom".to_string()])])
        );
    }
}
