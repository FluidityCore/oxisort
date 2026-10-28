//! A short note per user rule, kept per game in
//! `<config dir>/<game_id>/user-rule-comments.json`.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use oxisort_core::RuleSet;

use super::rule_keys;
use crate::error::CommandError;
use crate::settings::{read_json, write_json};

/// Notes by mod id, then by rule key (see [`super::rule_key`]).
pub type RuleComments = BTreeMap<String, BTreeMap<String, String>>;

fn path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("user-rule-comments.json")
}

/// Missing or unreadable notes mean there are none.
pub fn load(base: &Path, game_id: &str) -> RuleComments {
    read_json(&path(base, game_id))
}

pub fn save(base: &Path, game_id: &str, comments: &RuleComments) -> Result<(), CommandError> {
    write_json(&path(base, game_id), comments)
}

/// `comments` without blank notes and without notes of rules that no longer
/// exist in `rules`.
pub fn pruned(comments: RuleComments, rules: &RuleSet) -> RuleComments {
    let existing: HashSet<(String, String)> = rule_keys(rules).into_iter().collect();
    comments
        .into_iter()
        .filter_map(|(mod_id, notes)| {
            let kept: BTreeMap<String, String> = notes
                .into_iter()
                .filter(|(key, text)| {
                    !text.trim().is_empty() && existing.contains(&(mod_id.clone(), key.clone()))
                })
                .collect();
            (!kept.is_empty()).then_some((mod_id, kept))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests::rules_for;
    use super::*;

    fn notes(mod_id: &str, key: &str, text: &str) -> RuleComments {
        BTreeMap::from([(
            mod_id.to_string(),
            BTreeMap::from([(key.to_string(), text.to_string())]),
        )])
    }

    #[test]
    fn comments_round_trip_per_game() {
        let base = std::env::temp_dir().join("oxisort-rule-comments-round-trip");
        let _ = std::fs::remove_dir_all(&base);
        assert!(load(&base, "game").is_empty());
        let comments = notes("a", "load_after:b", "needs the patch");
        save(&base, "game", &comments).unwrap();
        assert_eq!(load(&base, "game"), comments);
        assert!(load(&base, "other").is_empty());
    }

    #[test]
    fn notes_of_removed_rules_and_blank_notes_are_dropped() {
        let rules = rules_for("a", "b");
        let kept = notes("a", "load_after:b", "why");
        assert_eq!(pruned(kept.clone(), &rules), kept);
        assert!(pruned(notes("a", "load_after:c", "why"), &rules).is_empty());
        assert!(pruned(notes("z", "load_after:b", "why"), &rules).is_empty());
        assert!(pruned(notes("a", "load_after:b", "  "), &rules).is_empty());
    }
}
