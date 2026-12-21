//! Game-version checks: the builds a mod ships for, and the
//! `versionMin` / `versionMax` range its `mod.info` declares.

use std::cmp::Ordering;

use oxisort_core::{GamePaths, Issue, IssueKind, Mod, Severity};

use crate::layout::{compare_parts, parse_version};
use crate::paths::{game_version, version_outdated};

/// Major builds a mod supports (`41`, `42`), from its layout's builds
/// (`41`, `42`, `42.20`…). Core matches them as prefixes of the game version.
pub(crate) fn supported_majors(builds: &[String]) -> Vec<String> {
    let mut majors: Vec<String> = builds
        .iter()
        .filter_map(|build| build.split('.').next())
        .map(String::from)
        .collect();
    majors.sort();
    majors.dedup();
    majors
}

/// Active mods whose `versionMin` / `versionMax` leave out `version`. These
/// are errors: the game hides such a mod from its list and never loads it.
pub(crate) fn out_of_range(active: &[Mod], version: &str) -> Vec<Issue> {
    active
        .iter()
        .filter(|found| !in_range(found, version))
        .map(|found| Issue {
            kind: IssueKind::UnsupportedVersion,
            severity: Severity::Error,
            mod_id: found.id.clone(),
            related: vec![version.to_string()],
        })
        .collect()
}

/// [`IssueKind::GameSpecific`] code, worded by the UI.
const GAME_UPDATED: &str = "game_updated";

/// When the game updated after its last run, [`unchecked_after_update`]
/// for the version it last ran.
pub(crate) fn after_update(paths: &GamePaths, active: &[Mod]) -> Vec<Issue> {
    let Some(user_dir) = paths.config_dir.as_deref() else {
        return Vec::new();
    };
    game_version(user_dir)
        .filter(|_| version_outdated(&paths.game_dir, user_dir))
        .map(|version| unchecked_after_update(active, &version))
        .unwrap_or_default()
}

/// Warnings for the active mods whose verdict [`may_change`] once the game
/// runs: `version` is from before an update the game hasn't run since.
pub(crate) fn unchecked_after_update(active: &[Mod], version: &str) -> Vec<Issue> {
    active
        .iter()
        .filter(|found| may_change(found, version))
        .map(|found| Issue {
            kind: IssueKind::GameSpecific {
                code: GAME_UPDATED.into(),
            },
            severity: Severity::Warning,
            mod_id: found.id.clone(),
            related: vec![version.to_string()],
        })
        .collect()
}

fn in_range(found: &Mod, version: &str) -> bool {
    let [min, max] = against_bounds(found, version);
    min != Some(Ordering::Less) && max != Some(Ordering::Greater)
}

/// Whether a game newer than `version` may pass `found`'s `versionMax`,
/// or reach a `versionMin` that leaves `version` out.
fn may_change(found: &Mod, version: &str) -> bool {
    let [min, max] = against_bounds(found, version);
    min == Some(Ordering::Less) || max.is_some_and(|o| o != Ordering::Greater)
}

/// How `version` compares with `found`'s `versionMin` and `versionMax`. Like
/// the game's `GameVersion`, only the major and minor parts count:
/// `versionMax=42.22` covers 42.22.2.
fn against_bounds(found: &Mod, version: &str) -> [Option<Ordering>; 2] {
    let minor = |text: &str| Some(parse_version(text)?.into_iter().take(2).collect::<Vec<_>>());
    let game = minor(version);
    let bound = |key: &str| {
        let bound = minor(found.extra[key].as_str()?)?;
        Some(compare_parts(game.as_deref()?, &bound))
    };
    [bound("version_min"), bound("version_max")]
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_core::{GameId, ModId};
    use serde_json::json;

    fn test_mod(id: &str, extra: serde_json::Value) -> Mod {
        Mod {
            id: ModId::new(GameId::new("zomboid"), id),
            name: id.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: id.into(),
            source: "local".into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra,
        }
    }

    #[test]
    fn majors_come_from_every_build() {
        let builds = ["41", "42", "42.20"].map(String::from);
        assert_eq!(supported_majors(&builds), ["41", "42"]);
    }

    #[test]
    fn flags_mods_outside_their_range() {
        let active = [
            test_mod("TestNew", json!({ "version_min": "42.30.0" })),
            test_mod("TestOld", json!({ "version_max": "42.12" })),
            test_mod(
                "TestFits",
                json!({ "version_min": "42.0.0", "version_max": "42.99" }),
            ),
            test_mod("TestNone", json!({ "version_min": null })),
            test_mod("TestBadText", json!({ "version_min": "soon" })),
        ];
        let flagged: Vec<String> = out_of_range(&active, "42.21.0")
            .into_iter()
            .map(|issue| issue.mod_id.id)
            .collect();
        assert_eq!(flagged, ["TestNew", "TestOld"]);
        let issues = out_of_range(&active, "42.21.0");
        assert!(issues.iter().all(|issue| issue.severity == Severity::Error));
    }

    #[test]
    fn the_range_ignores_the_patch_number_like_the_game() {
        let active = [
            test_mod("TestMax", json!({ "version_max": "42.22" })),
            test_mod("TestMin", json!({ "version_min": "42.22.5" })),
            test_mod("TestOld", json!({ "version_max": "42.21" })),
        ];
        let flagged: Vec<String> = out_of_range(&active, "42.22.2")
            .into_iter()
            .map(|issue| issue.mod_id.id)
            .collect();
        assert_eq!(flagged, ["TestOld"]);
    }

    #[test]
    fn after_an_update_warns_on_the_mods_whose_range_can_change() {
        let active = [
            test_mod("TestEdge", json!({ "version_max": "42.22" })),
            test_mod("TestMin", json!({ "version_min": "42.23" })),
            test_mod("TestOld", json!({ "version_max": "42.21" })),
            test_mod("TestOpen", json!({ "version_min": "42.0.0" })),
        ];
        let issues = unchecked_after_update(&active, "42.22.2");
        let warned: Vec<&str> = issues
            .iter()
            .map(|issue| issue.mod_id.id.as_str())
            .collect();
        assert_eq!(warned, ["TestEdge", "TestMin"]);
        assert!(
            issues
                .iter()
                .all(|issue| issue.severity == Severity::Warning
                    && issue.kind
                        == IssueKind::GameSpecific {
                            code: "game_updated".into()
                        }
                    && issue.related == ["42.22.2"])
        );
    }
}
