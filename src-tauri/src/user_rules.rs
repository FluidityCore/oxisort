//! The user's own load-order rules, kept per game in
//! `<config dir>/<game_id>/user-rules.json`. They win over the community's.

use std::path::{Path, PathBuf};

use oxisort_core::RuleSet;

use crate::error::CommandError;
use crate::settings::{read_json, write_json};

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
    use oxisort_core::ExtraRelations;
    use std::collections::BTreeMap;

    fn temp_base(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("oxisort-user-rules-{name}"));
        let _ = std::fs::remove_dir_all(&base);
        base
    }

    fn rules_for(id: &str, after: &str) -> RuleSet {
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
}
