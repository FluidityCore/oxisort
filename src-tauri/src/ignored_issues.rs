//! Validator issues the user chose to hide, kept per game in
//! `<config dir>/<game_id>/ignored-issues.json`. Core's validator doesn't know
//! about them: they are dropped from its results here.

use std::path::{Path, PathBuf};

use oxisort_core::{Issue, IssueKind};
use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::settings::{read_json, write_json};

/// [`IgnoredIssue::kind`] that hides every issue of the mod, whatever its severity.
pub const ALL: &str = "all";

/// One hidden issue kind of one mod, or all of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct IgnoredIssue {
    /// Id of the mod the issues are about.
    pub mod_id: String,
    /// The name of the validator's [`IssueKind`] variant, or [`ALL`].
    pub kind: String,
}

fn path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("ignored-issues.json")
}

/// Missing or unreadable files mean nothing is ignored.
pub fn load(base: &Path, game_id: &str) -> Vec<IgnoredIssue> {
    read_json(&path(base, game_id))
}

pub fn save(base: &Path, game_id: &str, ignored: &[IgnoredIssue]) -> Result<(), CommandError> {
    write_json(&path(base, game_id), &ignored)
}

/// The tag [`IgnoredIssue::kind`] uses for `kind`, ignoring its details (a
/// missing dependency is one kind whether or not it is installed). A
/// game-specific issue goes by its code.
pub fn kind_tag(kind: &IssueKind) -> &str {
    match kind {
        IssueKind::GameSpecific { code } => code,
        IssueKind::MissingDependency { .. } => "MissingDependency",
        IssueKind::Incompatible => "Incompatible",
        IssueKind::Duplicate => "Duplicate",
        IssueKind::UnsupportedVersion => "UnsupportedVersion",
        IssueKind::DependencyVersion => "DependencyVersion",
        IssueKind::OrderViolation { .. } => "OrderViolation",
    }
}

fn hides(entry: &IgnoredIssue, issue: &Issue) -> bool {
    entry.mod_id == issue.mod_id.id && (entry.kind == ALL || entry.kind == kind_tag(&issue.kind))
}

/// `issues` without the ones `ignored` hides.
pub fn without_ignored(issues: Vec<Issue>, ignored: &[IgnoredIssue]) -> Vec<Issue> {
    issues
        .into_iter()
        .filter(|issue| !ignored.iter().any(|entry| hides(entry, issue)))
        .collect()
}

/// `ignored` plus `entry`, unless it is already there.
pub fn with_entry(mut ignored: Vec<IgnoredIssue>, entry: IgnoredIssue) -> Vec<IgnoredIssue> {
    if !ignored.contains(&entry) {
        ignored.push(entry);
    }
    ignored
}

/// `ignored` without `entry`.
pub fn without_entry(mut ignored: Vec<IgnoredIssue>, entry: &IgnoredIssue) -> Vec<IgnoredIssue> {
    ignored.retain(|found| found != entry);
    ignored
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_core::{GameId, ModId, Severity};

    fn entry(mod_id: &str, kind: &str) -> IgnoredIssue {
        IgnoredIssue {
            mod_id: mod_id.into(),
            kind: kind.into(),
        }
    }

    fn issue(mod_id: &str, kind: IssueKind) -> Issue {
        Issue {
            kind,
            severity: Severity::Warning,
            mod_id: ModId {
                game: GameId::new("game"),
                id: mod_id.into(),
            },
            related: vec![],
        }
    }

    fn sample() -> Vec<Issue> {
        vec![
            issue("a", IssueKind::OrderViolation { before: false }),
            issue("a", IssueKind::MissingDependency { installed: true }),
            issue("b", IssueKind::OrderViolation { before: true }),
        ]
    }

    #[test]
    fn a_kind_hides_only_that_kind_of_that_mod() {
        let kept = without_ignored(sample(), &[entry("a", "OrderViolation")]);
        assert_eq!(kept, sample()[1..]);
    }

    #[test]
    fn the_details_of_a_kind_do_not_matter() {
        let kept = without_ignored(sample(), &[entry("a", "MissingDependency")]);
        assert_eq!(kept, [sample()[0].clone(), sample()[2].clone()]);
        let kept = without_ignored(sample(), &[entry("b", "OrderViolation")]);
        assert_eq!(kept, sample()[..2]);
    }

    #[test]
    fn a_game_specific_issue_is_hidden_by_its_code() {
        let game = |code: &str| IssueKind::GameSpecific { code: code.into() };
        let issues = vec![issue("a", game("first")), issue("a", game("second"))];
        let kept = without_ignored(issues.clone(), &[entry("a", "first")]);
        assert_eq!(kept, issues[1..]);
    }

    #[test]
    fn all_hides_every_issue_of_the_mod() {
        let kept = without_ignored(sample(), &[entry("a", ALL)]);
        assert_eq!(kept, sample()[2..]);
    }

    #[test]
    fn no_entries_hide_nothing() {
        assert_eq!(without_ignored(sample(), &[]), sample());
    }

    #[test]
    fn entries_are_added_once_and_removed() {
        let once = with_entry(vec![], entry("a", ALL));
        let twice = with_entry(once.clone(), entry("a", ALL));
        assert_eq!(once, twice);
        assert!(without_entry(twice, &entry("a", ALL)).is_empty());
    }

    #[test]
    fn entries_round_trip_per_game() {
        let base = std::env::temp_dir().join("oxisort-ignored-issues-round-trip");
        let _ = std::fs::remove_dir_all(&base);
        assert!(load(&base, "game").is_empty());
        save(&base, "game", &[entry("a", ALL)]).unwrap();
        assert_eq!(load(&base, "game"), [entry("a", ALL)]);
        assert!(load(&base, "other").is_empty());
    }
}
