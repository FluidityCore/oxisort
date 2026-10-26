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
    /// These (community) rules combined with the `user`'s, where the user wins:
    ///
    /// - Relations are the union of both, except a community relation that
    ///   contradicts a user relation about the same two mods is dropped
    ///   ("A after B" and "B before A" say the same thing, so either wording
    ///   of the user's rule overrides either wording of the community's).
    /// - A mod the user places in a tier leaves every other tier the community
    ///   put it in.
    /// - Incompatibilities only add up: there is no way to say "these two are
    ///   not incompatible", so an unwanted warning is hidden with the ignore
    ///   list instead.
    pub fn overridden_by(&self, user: &RuleSet) -> RuleSet {
        let before = user_orderings(user);
        let mut combined = RuleSet {
            relations: BTreeMap::new(),
            tier_members: self.tier_members.clone(),
        };
        for (id, extra) in &self.relations {
            let kept = without_contradictions(id, extra, &before);
            if kept != ExtraRelations::default() {
                combined.relations.insert(id.clone(), kept);
            }
        }
        for (id, extra) in &user.relations {
            let entry = combined.relations.entry(id.clone()).or_default();
            merge(&mut entry.load_after, &extra.load_after);
            merge(&mut entry.load_before, &extra.load_before);
            merge(&mut entry.incompatible_with, &extra.incompatible_with);
        }
        combined.merge_user_tiers(user);
        combined
    }

    fn merge_user_tiers(&mut self, user: &RuleSet) {
        let moved: HashSet<&str> = user
            .tier_members
            .values()
            .flatten()
            .map(String::as_str)
            .collect();
        for members in self.tier_members.values_mut() {
            members.retain(|id| !moved.contains(id.as_str()));
        }
        for (tier, members) in &user.tier_members {
            merge(self.tier_members.entry(tier.clone()).or_default(), members);
        }
        self.tier_members.retain(|_, members| !members.is_empty());
    }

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

/// Pairs `(first, second)` the user wants loaded in that order.
fn user_orderings(user: &RuleSet) -> HashSet<(&str, &str)> {
    let mut pairs = HashSet::new();
    for (id, extra) in &user.relations {
        pairs.extend(
            extra
                .load_after
                .iter()
                .map(|other| (other.as_str(), id.as_str())),
        );
        pairs.extend(
            extra
                .load_before
                .iter()
                .map(|other| (id.as_str(), other.as_str())),
        );
    }
    pairs
}

/// `extra` (the community's relations of `id`) minus the orderings the user
/// reversed.
fn without_contradictions(
    id: &str,
    extra: &ExtraRelations,
    user_before: &HashSet<(&str, &str)>,
) -> ExtraRelations {
    ExtraRelations {
        load_after: extra
            .load_after
            .iter()
            .filter(|other| !user_before.contains(&(id, other.as_str())))
            .cloned()
            .collect(),
        load_before: extra
            .load_before
            .iter()
            .filter(|other| !user_before.contains(&(other.as_str(), id)))
            .cloned()
            .collect(),
        incompatible_with: extra.incompatible_with.clone(),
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

    fn relations(after: &[&str], before: &[&str], incompatible: &[&str]) -> ExtraRelations {
        let owned = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect();
        ExtraRelations {
            load_after: owned(after),
            load_before: owned(before),
            incompatible_with: owned(incompatible),
        }
    }

    fn with_relations_of(entries: &[(&str, ExtraRelations)]) -> RuleSet {
        RuleSet {
            relations: entries
                .iter()
                .map(|(id, extra)| (id.to_string(), extra.clone()))
                .collect(),
            tier_members: BTreeMap::new(),
        }
    }

    fn with_tiers(entries: &[(&str, &[&str])]) -> RuleSet {
        RuleSet {
            relations: BTreeMap::new(),
            tier_members: entries
                .iter()
                .map(|(tier, ids)| {
                    (
                        tier.to_string(),
                        ids.iter().map(|id| id.to_string()).collect(),
                    )
                })
                .collect(),
        }
    }

    #[test]
    fn overriding_with_no_user_rules_changes_nothing() {
        let community = rules();
        assert_eq!(community.overridden_by(&RuleSet::default()), community);
    }

    #[test]
    fn user_relations_join_the_community_ones() {
        let community = with_relations_of(&[("a", relations(&["b"], &[], &["d"]))]);
        let user = with_relations_of(&[
            ("a", relations(&["c"], &["e"], &[])),
            ("x", relations(&[], &["y"], &[])),
        ]);
        let combined = community.overridden_by(&user);
        assert_eq!(
            combined.relations["a"],
            relations(&["b", "c"], &["e"], &["d"])
        );
        assert_eq!(combined.relations["x"], relations(&[], &["y"], &[]));
    }

    #[test]
    fn user_load_before_beats_community_load_after_of_the_same_mod() {
        let community = with_relations_of(&[("a", relations(&["b", "c"], &[], &[]))]);
        let user = with_relations_of(&[("a", relations(&[], &["b"], &[]))]);
        let combined = community.overridden_by(&user);
        assert_eq!(combined.relations["a"], relations(&["c"], &["b"], &[]));
    }

    #[test]
    fn user_load_after_beats_community_load_before_of_the_same_mod() {
        let community = with_relations_of(&[("a", relations(&[], &["b"], &[]))]);
        let user = with_relations_of(&[("a", relations(&["b"], &[], &[]))]);
        let combined = community.overridden_by(&user);
        assert_eq!(combined.relations["a"], relations(&["b"], &[], &[]));
    }

    #[test]
    fn user_relation_on_one_mod_beats_the_community_wording_on_the_other() {
        // User: "b loads after a". Community: "a loads after b" and "b loads before a".
        let community = with_relations_of(&[
            ("a", relations(&["b"], &[], &[])),
            ("b", relations(&[], &["a"], &[])),
        ]);
        let user = with_relations_of(&[("b", relations(&["a"], &[], &[]))]);
        let combined = community.overridden_by(&user);
        assert!(!combined.relations.contains_key("a"));
        assert_eq!(combined.relations["b"], relations(&["a"], &[], &[]));
    }

    #[test]
    fn community_relations_that_agree_with_the_user_are_kept() {
        let community = with_relations_of(&[("a", relations(&["b"], &[], &[]))]);
        let user = with_relations_of(&[("b", relations(&[], &["a"], &[]))]);
        let combined = community.overridden_by(&user);
        assert_eq!(combined.relations["a"], relations(&["b"], &[], &[]));
        assert_eq!(combined.relations["b"], relations(&[], &["a"], &[]));
    }

    #[test]
    fn incompatibilities_only_add_up() {
        let community = with_relations_of(&[("a", relations(&[], &[], &["b"]))]);
        let user = with_relations_of(&[("a", relations(&[], &[], &["c"]))]);
        let combined = community.overridden_by(&user);
        assert_eq!(combined.relations["a"], relations(&[], &[], &["b", "c"]));
    }

    #[test]
    fn a_tier_the_user_picks_replaces_the_community_tier() {
        let community = with_tiers(&[("early", &["a", "b"]), ("late", &["c"])]);
        let user = with_tiers(&[("late", &["a"])]);
        let combined = community.overridden_by(&user);
        assert_eq!(combined.tier_members["early"], ["b"]);
        assert_eq!(combined.tier_members["late"], ["c", "a"]);
    }

    #[test]
    fn emptied_community_tiers_disappear() {
        let community = with_tiers(&[("early", &["a"])]);
        let user = with_tiers(&[("default", &["a"])]);
        let combined = community.overridden_by(&user);
        assert!(!combined.tier_members.contains_key("early"));
        assert_eq!(combined.tier_members["default"], ["a"]);
    }

    #[test]
    fn the_same_tier_from_both_sources_has_no_duplicates() {
        let community = with_tiers(&[("early", &["a"])]);
        let user = with_tiers(&[("early", &["a", "b"])]);
        let combined = community.overridden_by(&user);
        assert_eq!(combined.tier_members["early"], ["a", "b"]);
    }
}
