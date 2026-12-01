//! Which release of a mod fits the installed game.

use std::cmp::Ordering;

use super::PortalRelease;
use crate::dependency::VersionConstraint;
use crate::version::compare;

/// Whether a release made for `factorio_version` (major.minor) runs on
/// `game_version`. Same major.minor always does; from 2.0 on, a release
/// for an older minor of the same major does too (a `2.0` mod on 2.1). An
/// unknown game version accepts every release; a release without a version
/// fits no known game.
pub fn is_compatible(factorio_version: Option<&str>, game_version: Option<&str>) -> bool {
    let Some(game) = game_version else {
        return true;
    };
    let wanted = factorio_version.and_then(major_minor);
    match (wanted, major_minor(game)) {
        (Some((major, minor)), Some((game_major, game_minor))) => {
            major == game_major && (minor == game_minor || (major >= 2 && minor <= game_minor))
        }
        _ => false,
    }
}

fn major_minor(version: &str) -> Option<(u64, u64)> {
    let mut parts = version.trim().split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// The newest release that fits the game and, when given, the constraint a
/// dependency puts on it.
pub fn newest_release<'a>(
    releases: &'a [PortalRelease],
    game_version: Option<&str>,
    constraint: Option<&VersionConstraint>,
) -> Option<&'a PortalRelease> {
    releases
        .iter()
        .filter(|r| is_compatible(r.info_json.factorio_version.as_deref(), game_version))
        .filter(|r| constraint.is_none_or(|c| c.accepts(&r.version) == Some(true)))
        .max_by(|a, b| compare(&a.version, &b.version).unwrap_or(Ordering::Equal))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dependency::parse_dependency;
    use crate::portal::{PortalModFull, fixtures};

    fn releases() -> Vec<PortalRelease> {
        let full: PortalModFull = serde_json::from_str(fixtures::FULL_A).expect("fixture");
        full.releases
    }

    fn chosen(game: Option<&str>) -> Option<String> {
        newest_release(&releases(), game, None).map(|r| r.version.clone())
    }

    #[test]
    fn picks_the_newest_release_for_the_game() {
        assert_eq!(chosen(Some("1.1.110")).as_deref(), Some("1.0.0"));
        assert_eq!(chosen(Some("2.0.15")).as_deref(), Some("2.0.0"));
        assert_eq!(chosen(Some("2.2.0")).as_deref(), Some("3.0.0"));
        assert_eq!(chosen(None).as_deref(), Some("3.0.0"));
        assert_eq!(chosen(Some("0.18.47")), None);
    }

    #[test]
    fn mods_for_2_0_run_on_2_1() {
        assert_eq!(chosen(Some("2.1.25")).as_deref(), Some("2.0.0"));
        assert!(is_compatible(Some("2.0"), Some("2.1.25")));
        assert!(!is_compatible(Some("2.2"), Some("2.1.25")));
        assert!(!is_compatible(Some("1.0"), Some("1.1.110")));
        assert!(!is_compatible(Some("1.1"), Some("2.0.15")));
        assert!(!is_compatible(None, Some("2.0.15")));
    }

    #[test]
    fn honours_the_dependency_constraint() {
        let below = parse_dependency("test-mod-a < 2.0.0").and_then(|d| d.constraint);
        let releases = releases();
        let release = newest_release(&releases, None, below.as_ref());
        assert_eq!(release.map(|r| r.version.as_str()), Some("1.0.0"));
    }
}
