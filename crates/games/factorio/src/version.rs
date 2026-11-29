//! Factorio versions: dot-separated numbers such as `2.0.15`.

use std::cmp::Ordering;

/// Compares two versions part by part; a missing part counts as 0, so `2.0`
/// equals `2.0.0`. `None` if either isn't made of numbers.
pub fn compare(a: &str, b: &str) -> Option<Ordering> {
    let (a, b) = (parts(a)?, parts(b)?);
    let len = a.len().max(b.len());
    let part = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(0);
    Some(
        (0..len)
            .map(|i| part(&a, i).cmp(&part(&b, i)))
            .find(|ordering| ordering.is_ne())
            .unwrap_or(Ordering::Equal),
    )
}

fn parts(version: &str) -> Option<Vec<u64>> {
    version
        .trim()
        .split('.')
        .map(|part| part.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_numerically() {
        assert_eq!(compare("1.10.0", "1.9.0"), Some(Ordering::Greater));
        assert_eq!(compare("2.0", "2.0.0"), Some(Ordering::Equal));
        assert_eq!(compare("0.1.2", "0.1.10"), Some(Ordering::Less));
    }

    #[test]
    fn unknown_formats_are_not_compared() {
        assert_eq!(compare("1.0-beta", "1.0"), None);
        assert_eq!(compare("", "1.0"), None);
    }
}
