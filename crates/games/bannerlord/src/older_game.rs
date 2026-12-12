//! Modules made for an older game: they require an official module at a
//! version whose major and minor are behind the installed game's.

use std::cmp::Ordering;
use std::collections::HashSet;

use oxisort_core::{Issue, IssueKind, Mod, Severity};

use crate::version::compare_minor;

/// [`IssueKind::GameSpecific`] code, worded by the UI.
const OLDER_GAME_VERSION: &str = "bannerlord_older_game_version";

/// One warning per active module that requires an active official module at
/// an older major.minor than `game_version`; `related` holds the required
/// version and the game's. A newer requirement is core's dependency-version
/// check's to report.
pub(crate) fn issues(active: &[Mod], game_version: &str) -> Vec<Issue> {
    let official = numbered_like_the_game(active, game_version);
    active
        .iter()
        .filter_map(|found| {
            let required = found
                .requires
                .iter()
                .filter(|dep| official.contains(dep.id.as_str()))
                .filter_map(|dep| dep.required_version.as_deref())
                .find(|required| {
                    compare_minor(game_version, required) == Some(Ordering::Greater)
                })?;
            Some(Issue {
                kind: IssueKind::GameSpecific {
                    code: OLDER_GAME_VERSION.into(),
                },
                severity: Severity::Warning,
                mod_id: found.id.clone(),
                related: vec![required.to_string(), game_version.to_string()],
            })
        })
        .collect()
}

/// Ids of the active official modules at the game's major.minor. A DLC with
/// its own numbering (NavalDLC v1.3.7 on game v1.5.7) says nothing about
/// the game version a module was made for.
fn numbered_like_the_game<'a>(active: &'a [Mod], game_version: &str) -> HashSet<&'a str> {
    active
        .iter()
        .filter(|found| found.extra["official"] == true)
        .filter(|found| {
            let version = found.version.as_deref();
            version.and_then(|v| compare_minor(game_version, v)) == Some(Ordering::Equal)
        })
        .map(|found| found.id.id.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use oxisort_core::{GameAdapter, Issue, IssueKind, Mod, Severity};

    use crate::test_support::TempDir;
    use crate::{Bannerlord, paths_for_game, scan};

    const GAME: &str = "v1.5.7";

    fn official(id: &str, version: &str, kind: &str) -> String {
        format!(
            r#"<Module><Id value="{id}"/><Version value="{version}"/><ModuleType value="{kind}"/></Module>"#
        )
    }

    /// A community module whose `DependedModules` are `(id, DependentVersion)`.
    fn requiring(id: &str, dependencies: &[(&str, Option<&str>)]) -> String {
        let entries: String = dependencies
            .iter()
            .map(|(dep, version)| match version {
                Some(version) => {
                    format!(r#"<DependedModule Id="{dep}" DependentVersion="{version}"/>"#)
                }
                None => format!(r#"<DependedModule Id="{dep}"/>"#),
            })
            .collect();
        format!(
            r#"<Module><Id value="{id}"/><Version value="v1.0.0"/><ModuleType value="Community"/><DependedModules>{entries}</DependedModules></Module>"#
        )
    }

    /// The game's official modules at `GAME` plus `modules`, scanned from a
    /// game folder named after the test.
    fn scanned(test: &str, modules: &[String]) -> Vec<Mod> {
        let tmp = TempDir::new(test);
        tmp.write(
            "Modules/Native/SubModule.xml",
            &official("Native", GAME, "Official"),
        );
        tmp.write(
            "Modules/SandBox/SubModule.xml",
            &official("Sandbox", GAME, "Official"),
        );
        for (index, xml) in modules.iter().enumerate() {
            tmp.write(&format!("Modules/Test{index}/SubModule.xml"), xml);
        }
        scan(&paths_for_game(tmp.path().into(), None)).mods
    }

    fn warned(issues: &[Issue]) -> Vec<(&str, &[String])> {
        issues
            .iter()
            .map(|issue| (issue.mod_id.id.as_str(), issue.related.as_slice()))
            .collect()
    }

    #[test]
    fn a_module_made_for_an_older_game_warns_once_with_both_versions() {
        let active = scanned(
            "older-game-warns",
            &[
                requiring(
                    "test.old",
                    &[("Native", Some("v1.4.8")), ("Sandbox", Some("v1.4.8"))],
                ),
                requiring("test.early", &[("Native", Some("e1.5.0"))]),
            ],
        );
        let mut issues = Bannerlord.additional_version_issues(&active, GAME);
        issues.sort_by(|a, b| a.mod_id.id.cmp(&b.mod_id.id));
        assert_eq!(
            warned(&issues),
            [
                (
                    "test.early",
                    ["e1.5.0".to_string(), GAME.to_string()].as_slice()
                ),
                (
                    "test.old",
                    ["v1.4.8".to_string(), GAME.to_string()].as_slice()
                ),
            ]
        );
        let code = IssueKind::GameSpecific {
            code: "bannerlord_older_game_version".into(),
        };
        assert!(
            issues
                .iter()
                .all(|i| i.kind == code && i.severity == Severity::Warning)
        );
    }

    #[test]
    fn the_same_minor_a_missing_version_or_a_newer_one_say_nothing() {
        let active = scanned(
            "older-game-same-minor",
            &[
                requiring("test.patch", &[("Native", Some("v1.5.2"))]),
                requiring("test.wildcard", &[("Native", Some("v1.5.*"))]),
                requiring("test.unversioned", &[("Native", None), ("Sandbox", None)]),
                // Core's dependency-version check already reports a newer one.
                requiring("test.newer", &[("Native", Some("v1.6.0"))]),
            ],
        );
        assert!(
            Bannerlord
                .additional_version_issues(&active, GAME)
                .is_empty()
        );
    }

    #[test]
    fn only_official_modules_numbered_like_the_game_count() {
        let active = scanned(
            "older-game-official-only",
            &[
                // A DLC with its own numbering says nothing about the game's.
                official("NavalDLC", "v1.3.7", "OfficialOptional"),
                requiring("test.naval", &[("NavalDLC", Some("v1.2.8"))]),
                requiring("test.lib", &[]),
                requiring("test.user", &[("test.lib", Some("v0.9.0"))]),
            ],
        );
        assert!(
            Bannerlord
                .additional_version_issues(&active, GAME)
                .is_empty()
        );
    }

    #[test]
    fn an_inactive_official_module_or_an_unreadable_game_version_says_nothing() {
        let installed = scanned(
            "older-game-inactive",
            &[requiring("test.old", &[("Native", Some("v1.4.8"))])],
        );
        let without_native: Vec<Mod> = installed
            .iter()
            .filter(|found| found.id.id != "Native")
            .cloned()
            .collect();
        assert!(
            Bannerlord
                .additional_version_issues(&without_native, GAME)
                .is_empty()
        );
        assert!(
            Bannerlord
                .additional_version_issues(&installed, "1.5.7")
                .is_empty()
        );
    }
}
