//! The user's rules, their notes and the ignore list in one JSON file, to move
//! them between machines or keep a backup.

use std::fs;
use std::path::Path;

use oxisort_core::RuleSet;
use serde::{Deserialize, Serialize};

use super::comments::RuleComments;
use crate::error::CommandError;
use crate::ignored_issues::IgnoredIssue;

/// Marks a file as an Oxisort rules export, whatever game it is for.
const FORMAT: &str = "oxisort-user-rules";
const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulesBundle {
    format: String,
    version: u32,
    pub rules: RuleSet,
    #[serde(default)]
    pub comments: RuleComments,
    #[serde(default)]
    pub ignored: Vec<IgnoredIssue>,
}

impl RulesBundle {
    pub fn new(rules: RuleSet, comments: RuleComments, ignored: Vec<IgnoredIssue>) -> Self {
        Self {
            format: FORMAT.into(),
            version: VERSION,
            rules,
            comments,
            ignored,
        }
    }
}

fn file_error(path: &Path, detail: impl std::fmt::Display) -> CommandError {
    CommandError::File(format!("{}: {detail}", path.display()))
}

pub fn export(path: &Path, bundle: &RulesBundle) -> Result<(), CommandError> {
    let json = serde_json::to_string_pretty(bundle)
        .map_err(|error| CommandError::Internal(error.to_string()))?;
    fs::write(path, json).map_err(|error| file_error(path, error))
}

/// Reads a file made by [`export`]; anything else is an error.
pub fn import(path: &Path) -> Result<RulesBundle, CommandError> {
    let text = fs::read_to_string(path).map_err(|error| file_error(path, error))?;
    let bundle: RulesBundle =
        serde_json::from_str(&text).map_err(|error| file_error(path, error))?;
    if bundle.format != FORMAT || bundle.version > VERSION {
        return Err(file_error(path, "not an Oxisort rules file"));
    }
    Ok(bundle)
}

#[cfg(test)]
mod tests {
    use super::super::tests::rules_for;
    use super::*;
    use std::collections::BTreeMap;

    fn temp_file(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-rules-bundle-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("rules.json")
    }

    fn sample() -> RulesBundle {
        let comments = BTreeMap::from([(
            "a".to_string(),
            BTreeMap::from([("load_after:b".to_string(), "needs b".to_string())]),
        )]);
        let ignored = vec![IgnoredIssue {
            mod_id: "a".into(),
            kind: "OrderViolation".into(),
        }];
        RulesBundle::new(rules_for("a", "b"), comments, ignored)
    }

    #[test]
    fn importing_an_export_gives_back_what_was_exported() {
        let file = temp_file("round-trip");
        export(&file, &sample()).unwrap();
        assert_eq!(import(&file).unwrap(), sample());
    }

    #[test]
    fn other_json_files_are_refused() {
        let file = temp_file("refused");
        fs::write(&file, r#"{"relations":{},"tier_members":{}}"#).unwrap();
        assert!(import(&file).is_err());
        fs::write(&file, "not json").unwrap();
        assert!(import(&file).is_err());
        assert!(import(&file.with_file_name("missing.json")).is_err());
    }
}
