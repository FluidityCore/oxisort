//! Reads RimSort's Community Rules Database (CC0):
//! https://github.com/RimSort/Community-Rules-Database
//!
//! Format: `{ "timestamp": …, "rules": { "<packageId>": { "loadAfter":
//! { "<packageId>": { "name": [...] } }, "loadBefore": {…}, "incompatibleWith":
//! {…}, "loadTop": { "value": bool }, "loadBottom": { "value": bool } } } }`.

use oxisort_core::{ExtraRelations, RuleSet};
use serde_json::Value;

use crate::rules::{FRAMEWORKS_TIER, LOAD_LAST_TIER};

pub const COMMUNITY_RULES_URL: &str =
    "https://raw.githubusercontent.com/RimSort/Community-Rules-Database/main/communityRules.json";

/// Parses the database. Ids are lowercased, like everywhere else in RimWorld.
/// `loadTop` mods join the frameworks tier ("treated as a tier-1 mod") and
/// `loadBottom` mods the load-last tier, as in RimSort.
pub fn parse_community_rules(text: &str) -> Result<RuleSet, String> {
    let root: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let rules = root
        .get("rules")
        .and_then(Value::as_object)
        .ok_or("missing \"rules\" object")?;

    let mut set = RuleSet::default();
    for (id, entry) in rules {
        let id = id.to_lowercase();
        let extra = ExtraRelations {
            load_after: keys(entry, "loadAfter"),
            load_before: keys(entry, "loadBefore"),
            incompatible_with: keys(entry, "incompatibleWith"),
        };
        if flag(entry, "loadTop") {
            add_to_tier(&mut set, FRAMEWORKS_TIER, &id);
        }
        if flag(entry, "loadBottom") {
            add_to_tier(&mut set, LOAD_LAST_TIER, &id);
        }
        if extra != ExtraRelations::default() {
            set.relations.insert(id, extra);
        }
    }
    Ok(set)
}

fn add_to_tier(set: &mut RuleSet, tier: &str, id: &str) {
    set.tier_members
        .entry(tier.to_string())
        .or_default()
        .push(id.to_string());
}

/// Lowercased keys of the object at `entry[key]`.
fn keys(entry: &Value, key: &str) -> Vec<String> {
    entry
        .get(key)
        .and_then(Value::as_object)
        .map(|object| object.keys().map(|id| id.to_lowercase()).collect())
        .unwrap_or_default()
}

/// `entry[key].value`, false when missing.
fn flag(entry: &Value, key: &str) -> bool {
    entry
        .get(key)
        .and_then(|value| value.get("value"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "timestamp": 1789239946,
      "rules": {
        "Test.Mod.A": {
          "loadAfter": { "Test.Mod.B": { "name": ["B"] } },
          "incompatibleWith": { "test.mod.c": { "name": ["C"] } }
        },
        "test.mod.top": { "loadTop": { "value": true } },
        "test.mod.bottom": { "loadBottom": { "value": true }, "loadBefore": { "test.mod.x": {} } },
        "test.mod.off": { "loadBottom": { "value": false } }
      }
    }"#;

    #[test]
    fn reads_relations_and_flags_with_lowercase_ids() {
        let set = parse_community_rules(SAMPLE).expect("valid database");
        let a = &set.relations["test.mod.a"];
        assert_eq!(a.load_after, ["test.mod.b"]);
        assert_eq!(a.incompatible_with, ["test.mod.c"]);
        assert_eq!(set.relations["test.mod.bottom"].load_before, ["test.mod.x"]);
        assert_eq!(set.tier_members[FRAMEWORKS_TIER], ["test.mod.top"]);
        assert_eq!(set.tier_members[LOAD_LAST_TIER], ["test.mod.bottom"]);
        assert!(!set.relations.contains_key("test.mod.off"));
        assert!(!set.relations.contains_key("test.mod.top"));
    }

    #[test]
    fn rejects_text_that_is_not_the_database() {
        assert!(parse_community_rules("not json").is_err());
        assert!(parse_community_rules(r#"{ "timestamp": 1 }"#).is_err());
    }
}
