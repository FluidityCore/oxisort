//! The No Version Warning list: mods that work on the current game version
//! although they don't declare it. Downloaded on demand and cached per game in
//! `<config dir>/<game_id>/no_version_warning.xml`, parsed by the adapter. The
//! validator doesn't know it: it is applied to the issues the app shows.

use std::collections::HashSet;
use std::path::Path;

use oxisort_core::{GameAdapter, Issue, IssueKind};

use crate::error::CommandError;
use crate::remote_db;

const FILE_NAME: &str = "no_version_warning.xml";
/// End-to-end tests point this at a local server; unset in normal use.
const URL_VAR: &str = "OXISORT_NO_VERSION_WARNING_URL";

/// The cached list and its download time, or `None` if never downloaded.
pub fn load(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Option<(Vec<String>, u64)>, CommandError> {
    remote_db::load_cached(base, game_id, FILE_NAME, |bytes| {
        adapter.parse_no_version_warning(bytes)
    })
}

/// Downloads, checks that the adapter can parse it, then caches it.
pub fn update(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Vec<String>, CommandError> {
    let url = remote_db::database_url(URL_VAR, adapter.no_version_warning_url())
        .ok_or_else(|| CommandError::Internal(format!("{game_id} has no version warning list")))?;
    remote_db::update_cached(base, game_id, FILE_NAME, &url, |bytes| {
        adapter.parse_no_version_warning(bytes)
    })
}

/// `issues` without the unsupported-version ones of the `listed` mods.
pub fn without_listed(issues: Vec<Issue>, listed: &[String]) -> Vec<Issue> {
    if listed.is_empty() {
        return issues;
    }
    let listed: HashSet<&str> = listed.iter().map(String::as_str).collect();
    issues
        .into_iter()
        .filter(|issue| {
            issue.kind != IssueKind::UnsupportedVersion
                || !listed.contains(issue.mod_id.id.as_str())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_core::{GameId, ModId, Severity};

    fn issue(mod_id: &str, kind: IssueKind) -> Issue {
        Issue {
            kind,
            severity: Severity::Warning,
            mod_id: ModId {
                game: GameId::new("rimworld"),
                id: mod_id.into(),
            },
            related: Vec::new(),
        }
    }

    #[test]
    fn drops_only_the_version_warnings_of_listed_mods() {
        let issues = vec![
            issue("listed", IssueKind::UnsupportedVersion),
            issue("listed", IssueKind::Duplicate),
            issue("other", IssueKind::UnsupportedVersion),
        ];
        let kept = without_listed(issues, &["listed".to_string()]);
        let summary: Vec<_> = kept
            .iter()
            .map(|found| (found.mod_id.id.as_str(), found.kind))
            .collect();
        assert_eq!(
            summary,
            [
                ("listed", IssueKind::Duplicate),
                ("other", IssueKind::UnsupportedVersion)
            ]
        );
    }

    #[test]
    fn an_empty_list_changes_nothing() {
        let issues = vec![issue("a", IssueKind::UnsupportedVersion)];
        assert_eq!(without_listed(issues.clone(), &[]), issues);
    }
}
