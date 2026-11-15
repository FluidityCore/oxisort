//! Game-version checks: the builds a mod ships for, and the
//! `versionMin` / `versionMax` range its `mod.info` declares.

use std::cmp::Ordering;

use oxisort_core::{Issue, IssueKind, Mod, Severity};

use crate::layout::parse_version;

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

/// Dotted numeric comparison: `42.9` < `42.21`; missing parts count as 0.
pub(crate) fn compare(a: &str, b: &str) -> Option<Ordering> {
    let (mut a, mut b) = (parse_version(a)?, parse_version(b)?);
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    Some(a.cmp(&b))
}

/// Active mods whose `versionMin` / `versionMax` leave out `version`.
pub(crate) fn out_of_range(active: &[Mod], version: &str) -> Vec<Issue> {
    active
        .iter()
        .filter(|found| !in_range(found, version))
        .map(|found| Issue {
            kind: IssueKind::UnsupportedVersion,
            severity: Severity::Warning,
            mod_id: found.id.clone(),
            related: vec![version.to_string()],
        })
        .collect()
}

fn in_range(found: &Mod, version: &str) -> bool {
    let bound = |key: &str| found.extra[key].as_str().and_then(|b| compare(version, b));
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
    fn compares_dotted_versions_numerically() {
        assert_eq!(compare("42.9", "42.21"), Some(Ordering::Less));
        assert_eq!(compare("42.21", "42.21.0"), Some(Ordering::Equal));
        assert_eq!(compare("42.x", "42"), None);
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
    }
}
