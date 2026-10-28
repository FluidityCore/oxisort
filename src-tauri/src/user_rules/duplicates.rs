//! Rules that say what another rule already says.

use std::collections::HashSet;

use oxisort_core::RuleSet;
use serde::Serialize;

use super::{rule_key, rule_keys};

/// Where the rule a duplicate repeats comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
pub enum DuplicateSource {
    /// Another user rule (the same ordering worded the other way round).
    User,
    /// A community rule.
    Community,
}

/// A user rule that repeats another one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct DuplicateRule {
    pub mod_id: String,
    /// The rule's key, e.g. `load_after:other.mod` or `tier:load last`.
    pub key: String,
    pub source: DuplicateSource,
}

type Key = (String, String);

/// The rule that says the same from the other mod's side: "A after B" and
/// "B before A", or "A incompatible with B" and "B incompatible with A".
fn mirror((mod_id, key): &Key) -> Option<Key> {
    let (kind, other) = key.split_once(':')?;
    let mirrored = match kind {
        "load_after" => "load_before",
        "load_before" => "load_after",
        "incompatible_with" => "incompatible_with",
        _ => return None,
    };
    Some((other.to_string(), rule_key(mirrored, mod_id)))
}

fn says_already(rule: &Key, rules: &HashSet<Key>) -> bool {
    rules.contains(rule) || mirror(rule).is_some_and(|other| rules.contains(&other))
}

/// The `user` rules that repeat one of their own or one of the `community`'s.
pub fn find_duplicates(user: &RuleSet, community: Option<&RuleSet>) -> Vec<DuplicateRule> {
    let own: HashSet<Key> = rule_keys(user).into_iter().collect();
    let shared: HashSet<Key> = community
        .map(rule_keys)
        .unwrap_or_default()
        .into_iter()
        .collect();
    let mut found = Vec::new();
    for rule in rule_keys(user) {
        let source = if mirror(&rule).is_some_and(|other| own.contains(&other)) {
            DuplicateSource::User
        } else if says_already(&rule, &shared) {
            DuplicateSource::Community
        } else {
            continue;
        };
        found.push(DuplicateRule {
            mod_id: rule.0,
            key: rule.1,
            source,
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::super::tests::rules_for;
    use super::*;
    use oxisort_core::ExtraRelations;

    fn before(id: &str, other: &str) -> RuleSet {
        let mut rules = RuleSet::default();
        rules.relations.insert(
            id.into(),
            ExtraRelations {
                load_before: vec![other.into()],
                ..ExtraRelations::default()
            },
        );
        rules
    }

    fn tier(name: &str, id: &str) -> RuleSet {
        let mut rules = RuleSet::default();
        rules.tier_members.insert(name.into(), vec![id.into()]);
        rules
    }

    #[test]
    fn distinct_rules_are_not_duplicates() {
        let mut user = rules_for("a", "b");
        user.relations.extend(rules_for("c", "d").relations);
        assert!(find_duplicates(&user, None).is_empty());
    }

    #[test]
    fn the_same_ordering_worded_both_ways_flags_both_rules() {
        // "a after b" and "b before a".
        let mut user = rules_for("a", "b");
        user.relations.extend(before("b", "a").relations);
        let found = find_duplicates(&user, None);
        let keys: Vec<_> = found
            .iter()
            .map(|d| (d.mod_id.as_str(), d.key.as_str()))
            .collect();
        assert_eq!(keys, [("a", "load_after:b"), ("b", "load_before:a")]);
        assert!(found.iter().all(|d| d.source == DuplicateSource::User));
    }

    #[test]
    fn a_rule_the_community_already_has_is_a_duplicate_in_either_wording() {
        let user = rules_for("a", "b");
        let same = find_duplicates(&user, Some(&rules_for("a", "b")));
        assert_eq!(same[0].source, DuplicateSource::Community);
        let mirrored = find_duplicates(&user, Some(&before("b", "a")));
        assert_eq!(mirrored[0].source, DuplicateSource::Community);
        assert!(find_duplicates(&user, Some(&rules_for("a", "c"))).is_empty());
    }

    #[test]
    fn a_tier_the_community_already_chose_is_a_duplicate() {
        let user = tier("late", "a");
        assert_eq!(find_duplicates(&user, Some(&tier("late", "a"))).len(), 1);
        assert!(find_duplicates(&user, Some(&tier("early", "a"))).is_empty());
    }
}
