//! Game-version checks: the builds a mod ships for, and the
//! `versionMin` / `versionMax` range its `mod.info` declares.

use std::cmp::Ordering;

use oxisort_core::{Issue, IssueKind, Mod, Severity};

use crate::layout::{compare_parts, parse_version};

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

/// Like the game's `GameVersion`, only the major and minor parts count:
/// `versionMax=42.22` covers 42.22.2.
fn in_range(found: &Mod, version: &str) -> bool {
    let minor = |text: &str| Some(parse_version(text)?.into_iter().take(2).collect::<Vec<_>>());
    let game = minor(version);
    let bound = |key: &str| {
        let bound = minor(found.extra[key].as_str()?)?;
        Some(compare_parts(game.as_deref()?, &bound))
    };
    let above_min = bound("version_min").is_none_or(|o| o != Ordering::Less);
    let below_max = bound("version_max").is_none_or(|o| o != Ordering::Greater);
    above_min && below_max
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
}
