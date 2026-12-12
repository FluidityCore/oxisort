//! Bannerlord version syntax: a release-type letter, then up to four numbers,
//! e.g. `v1.2.3`, `e1.8.0.12345`. Requirements may end in a wildcard
//! (`v1.0.0.*`) that matches any value from there on.

use std::cmp::Ordering;

/// Release types by their letter, oldest first, as the game's
/// `ApplicationVersionType` orders them: Alpha, Beta, Early Access, Release,
/// Development.
const TYPES: [char; 5] = ['a', 'b', 'e', 'v', 'd'];

/// One part of a version: a number, or the wildcard `*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Number(u64),
    Any,
}

/// `installed` compared with `required`; `None` if either isn't in
/// Bannerlord's syntax, so nothing is guessed. Missing parts count as 0. Only
/// a requirement may hold a wildcard: an installed version is exact.
pub fn compare_versions(installed: &str, required: &str) -> Option<Ordering> {
    let (installed_type, installed_parts) = parse(installed)?;
    let (required_type, required_parts) = parse(required)?;
    if installed_parts.contains(&Part::Any) {
        return None;
    }
    let by_type = installed_type.cmp(&required_type);
    if by_type != Ordering::Equal {
        return Some(by_type);
    }
    let length = installed_parts.len().max(required_parts.len());
    for index in 0..length {
        let left = installed_parts
            .get(index)
            .copied()
            .unwrap_or(Part::Number(0));
        let right = required_parts
            .get(index)
            .copied()
            .unwrap_or(Part::Number(0));
        match (left, right) {
            (_, Part::Any) => return Some(Ordering::Equal),
            (Part::Number(a), Part::Number(b)) if a != b => return Some(a.cmp(&b)),
            _ => {}
        }
    }
    Some(Ordering::Equal)
}

/// Like [`compare_versions`], by release type, major and minor only:
/// `v1.5.7` and `v1.5.2` are equal.
pub(crate) fn compare_minor(installed: &str, required: &str) -> Option<Ordering> {
    compare_versions(&minor(installed), &minor(required))
}

/// `version` without its parts past the minor: `v1.5.7` → `v1.5`.
fn minor(version: &str) -> String {
    let parts: Vec<&str> = version.trim().splitn(3, '.').take(2).collect();
    parts.join(".")
}

/// The release type's rank and the parts of `version`.
fn parse(version: &str) -> Option<(usize, Vec<Part>)> {
    let version = version.trim();
    let letter = version.chars().next()?.to_ascii_lowercase();
    let rank = TYPES.iter().position(|t| *t == letter)?;
    let parts = version[1..]
        .split('.')
        .map(|part| match part.trim() {
            "*" => Some(Part::Any),
            number if !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) => {
                number.parse().ok().map(Part::Number)
            }
            _ => None,
        })
        .collect::<Option<Vec<Part>>>()?;
    Some((rank, parts))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compare(installed: &str, required: &str) -> Option<Ordering> {
        compare_versions(installed, required)
    }

    #[test]
    fn compares_numbers_part_by_part() {
        assert_eq!(compare("v1.4.8", "v1.4.8"), Some(Ordering::Equal));
        assert_eq!(compare("v1.10.0", "v1.9.9"), Some(Ordering::Greater));
        assert_eq!(compare("v1.2.0", "v1.2.1"), Some(Ordering::Less));
    }

    #[test]
    fn missing_parts_count_as_zero() {
        assert_eq!(compare("v1.4.8.119303", "v1.4.8"), Some(Ordering::Greater));
        assert_eq!(compare("v1.4", "v1.4.0.0"), Some(Ordering::Equal));
    }

    #[test]
    fn release_type_comes_first() {
        assert_eq!(compare("v1.0.0", "e1.8.0"), Some(Ordering::Greater));
        assert_eq!(compare("b2.0.0", "e1.0.0"), Some(Ordering::Less));
        assert_eq!(compare("a9.0.0", "b0.1.0"), Some(Ordering::Less));
        assert_eq!(compare("V1.0.0", "v1.0.0"), Some(Ordering::Equal));
    }

    #[test]
    fn wildcard_matches_the_rest() {
        assert_eq!(compare("v1.0.0.42", "v1.0.0.*"), Some(Ordering::Equal));
        assert_eq!(compare("v1.0.3", "v1.0.*"), Some(Ordering::Equal));
        assert_eq!(compare("v0.9.0", "v1.0.0.*"), Some(Ordering::Less));
    }

    #[test]
    fn minor_comparison_ignores_the_patch_and_build() {
        assert_eq!(compare_minor("v1.5.7", "v1.5.2"), Some(Ordering::Equal));
        assert_eq!(
            compare_minor("v1.2.12.66233", "v1.2"),
            Some(Ordering::Equal)
        );
        assert_eq!(compare_minor("v1.5.7", "v1.4.8"), Some(Ordering::Greater));
        assert_eq!(compare_minor("v1.5.7", "v1.10.0"), Some(Ordering::Less));
        assert_eq!(compare_minor("v1.5.7", "e1.5.0"), Some(Ordering::Greater));
        assert_eq!(compare_minor("v1.5.7", "v1.*"), Some(Ordering::Equal));
        assert_eq!(compare_minor("1.5.7", "v1.4.8"), None);
    }

    #[test]
    fn unknown_syntax_is_not_compared() {
        assert_eq!(compare("1.2.3", "v1.2.3"), None);
        assert_eq!(compare("v1.2-beta", "v1.2.0"), None);
        assert_eq!(compare("v1.2.0", ""), None);
        assert_eq!(compare("v+1.2", "v1.2.0"), None);
        assert_eq!(compare("v1.*", "v1.5.0"), None);
    }
}
