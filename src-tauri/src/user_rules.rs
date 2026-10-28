//! The user's own load-order rules, kept per game in
//! `<config dir>/<game_id>/user-rules.json`. They win over the community's.

use std::path::{Path, PathBuf};

use oxisort_core::{ExtraRelations, RuleSet, SortRules};

use crate::error::CommandError;
use crate::settings::{read_json, write_json};

pub mod bundle;
pub mod comments;
pub mod duplicates;

/// Kind of the rule that puts a mod in a tier; its value is the tier's name.
pub const TIER_KIND: &str = "tier";

fn path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("user-rules.json")
}

/// Missing or unreadable rules mean the user has none.
pub fn load(base: &Path, game_id: &str) -> RuleSet {
    read_json(&path(base, game_id))
}

pub fn save(base: &Path, game_id: &str, rules: &RuleSet) -> Result<(), CommandError> {
    write_json(&path(base, game_id), rules)
}

/// Identifies one rule of a mod, e.g. `load_after:other.mod` or `tier:load last`.
pub fn rule_key(kind: &str, value: &str) -> String {
    format!("{kind}:{value}")
}

fn relation_kinds(extra: &ExtraRelations) -> [(&'static str, &[String]); 3] {
    [
        ("load_after", &extra.load_after),
        ("load_before", &extra.load_before),
        ("incompatible_with", &extra.incompatible_with),
    ]
}

/// Every rule of `rules` as `(mod id, rule key)`.
pub fn rule_keys(rules: &RuleSet) -> Vec<(String, String)> {
    let relations = rules.relations.iter().flat_map(|(id, extra)| {
        relation_kinds(extra)
            .into_iter()
            .flat_map(move |(kind, others)| {
                others
                    .iter()
                    .map(move |other| (id.clone(), rule_key(kind, other)))
            })
    });
    let tiers = rules.tier_members.iter().flat_map(|(tier, members)| {
        members
            .iter()
            .map(move |id| (id.clone(), rule_key(TIER_KIND, tier)))
    });
    relations.chain(tiers).collect()
}

/// The tiers a user can force a mod into: the one right before the default
/// tier ("top", where the community puts load-top mods) and the one right
/// after it ("bottom").
pub fn forced_tiers(rules: &SortRules) -> (Option<String>, Option<String>) {
    let name = |index: Option<usize>| {
        index
            .and_then(|i| rules.tiers.get(i))
            .map(|tier| tier.name.clone())
    };
    let top = rules.default_tier.checked_sub(1);
    (name(top), name(Some(rules.default_tier + 1)))
}

/// What sorting and validating apply: the community rules overridden by the
/// user's. `None` when neither source has any rules.
pub fn effective(community: Option<RuleSet>, user: &RuleSet) -> Option<RuleSet> {
    if user == &RuleSet::default() {
        return community;
    }
    Some(community.unwrap_or_default().overridden_by(user))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_core::{Pull, Tier};
    use std::collections::BTreeMap;

    fn temp_base(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("oxisort-user-rules-{name}"));
        let _ = std::fs::remove_dir_all(&base);
        base
    }

    pub(super) fn rules_for(id: &str, after: &str) -> RuleSet {
        let extra = ExtraRelations {
            load_after: vec![after.into()],
            ..ExtraRelations::default()
        };
        RuleSet {
            relations: BTreeMap::from([(id.to_string(), extra)]),
            tier_members: BTreeMap::new(),
        }
    }

    #[test]
    fn missing_file_means_no_rules() {
        assert_eq!(load(&temp_base("missing"), "game"), RuleSet::default());
    }

    #[test]
    fn rules_round_trip_per_game() {
        let base = temp_base("round-trip");
        let rules = rules_for("a", "b");
        save(&base, "game", &rules).unwrap();
        assert_eq!(load(&base, "game"), rules);
        assert_eq!(load(&base, "other"), RuleSet::default());
    }

    #[test]
    fn without_user_rules_the_community_ones_are_used_as_they_are() {
        let community = rules_for("a", "b");
        assert_eq!(
            effective(Some(community.clone()), &RuleSet::default()),
            Some(community)
        );
        assert_eq!(effective(None, &RuleSet::default()), None);
    }

    #[test]
    fn user_rules_alone_are_enough() {
        let user = rules_for("a", "b");
        assert_eq!(effective(None, &user), Some(user));
    }

    #[test]
    fn user_rules_override_the_community_ones() {
        let community = rules_for("a", "b");
        let mut user = RuleSet::default();
        user.relations.insert(
            "a".into(),
            ExtraRelations {
                load_before: vec!["b".into()],
                ..ExtraRelations::default()
            },
        );
        let combined = effective(Some(community), &user).unwrap();
        assert!(combined.relations["a"].load_after.is_empty());
        assert_eq!(combined.relations["a"].load_before, ["b"]);
    }

    #[test]
    fn every_rule_has_a_key() {
        let mut rules = rules_for("a", "b");
        rules
            .tier_members
            .insert("late".into(), vec!["a".into(), "c".into()]);
        assert_eq!(
            rule_keys(&rules),
            [
                ("a".to_string(), "load_after:b".to_string()),
                ("a".to_string(), "tier:late".to_string()),
                ("c".to_string(), "tier:late".to_string()),
            ]
        );
    }

    fn tier(name: &str) -> Tier {
        Tier {
            name: name.into(),
            members: vec![],
            pull: Pull::None,
        }
    }

    #[test]
    fn forced_tiers_sit_next_to_the_default_one() {
        let rules = SortRules {
            tiers: vec![tier("first"), tier("top"), tier("mid"), tier("bottom")],
            default_tier: 2,
        };
        assert_eq!(
            forced_tiers(&rules),
            (Some("top".into()), Some("bottom".into()))
        );
        let only_default = SortRules {
            tiers: vec![tier("mid")],
            default_tier: 0,
        };
        assert_eq!(forced_tiers(&only_default), (None, None));
    }
}
