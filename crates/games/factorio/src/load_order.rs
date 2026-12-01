//! The game decides Factorio's load order: dependencies first, then mods
//! with no relation between them by name. Sorting the active mods by name
//! before core's sort (which keeps the current order for ties) gives the
//! same order.
// ponytail: the name order (natural, ignoring case) is not verified on an install.

use std::cmp::Ordering;

/// `ids` in the order the game loads unrelated mods.
pub fn by_name(mut ids: Vec<String>) -> Vec<String> {
    ids.sort_by(|a, b| natural_cmp(a, b).then_with(|| a.cmp(b)));
    ids
}

/// Compares names ignoring case, with runs of digits compared as numbers.
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (a, b) = (chunks(a), chunks(b));
    for (x, y) in a.iter().zip(&b) {
        let ordering = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(x), Ok(y)) => x.cmp(&y),
            _ => x.to_lowercase().cmp(&y.to_lowercase()),
        };
        if ordering.is_ne() {
            return ordering;
        }
    }
    a.len().cmp(&b.len())
}

/// `name` split into runs of digits and runs of other characters.
fn chunks(name: &str) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut previous: Option<bool> = None;
    for (index, c) in name.char_indices() {
        let digit = c.is_ascii_digit();
        if previous.is_some_and(|was| was != digit) {
            chunks.push(&name[start..index]);
            start = index;
        }
        previous = Some(digit);
    }
    if start < name.len() {
        chunks.push(&name[start..]);
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_naturally_ignoring_case() {
        let ids = [
            "test-mod-10",
            "Test-mod-b",
            "test-mod-2",
            "test-mod-a",
            "base",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(
            by_name(ids),
            [
                "base",
                "test-mod-2",
                "test-mod-10",
                "test-mod-a",
                "Test-mod-b"
            ]
        );
    }
}
