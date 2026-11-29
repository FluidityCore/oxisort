//! Parses the entries of `info.json`'s `dependencies`, such as
//! `? some-mod >= 1.2.0`: an optional prefix, the mod's name and an optional
//! version constraint.

use std::cmp::Ordering;

use crate::version::compare;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyKind {
    /// No prefix: must be active, and loads first.
    Required,
    /// `?`: loads first when active. Also `+`, which official 2.1 mods use
    /// (`+ quality >= 2.1.0`) with no documented meaning.
    Optional,
    /// `(?)`: like `?`, but the game doesn't show it.
    HiddenOptional,
    /// `~`: must be active, but doesn't change the load order.
    Unordered,
    /// `!`: can't be active together.
    Incompatible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Less,
    LessOrEqual,
    Equal,
    GreaterOrEqual,
    Greater,
}

impl Operator {
    /// Whether `ordering` (the installed version compared to the
    /// constraint's) meets this operator.
    pub fn accepts(self, ordering: Ordering) -> bool {
        match self {
            Self::Less => ordering == Ordering::Less,
            Self::LessOrEqual => ordering != Ordering::Greater,
            Self::Equal => ordering == Ordering::Equal,
            Self::GreaterOrEqual => ordering != Ordering::Less,
            Self::Greater => ordering == Ordering::Greater,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Less => "<",
            Self::LessOrEqual => "<=",
            Self::Equal => "=",
            Self::GreaterOrEqual => ">=",
            Self::Greater => ">",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionConstraint {
    pub operator: Operator,
    pub version: String,
}

impl VersionConstraint {
    /// `None` when `installed` can't be compared.
    pub fn accepts(&self, installed: &str) -> Option<bool> {
        Some(self.operator.accepts(compare(installed, &self.version)?))
    }

    /// As written in `info.json`, e.g. `>= 1.2.0`.
    pub fn display(&self) -> String {
        format!("{} {}", self.operator.symbol(), self.version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorioDependency {
    pub kind: DependencyKind,
    pub name: String,
    pub constraint: Option<VersionConstraint>,
}

/// Longest first, so `<=` isn't read as `<`.
const OPERATORS: [(&str, Operator); 5] = [
    ("<=", Operator::LessOrEqual),
    (">=", Operator::GreaterOrEqual),
    ("<", Operator::Less),
    (">", Operator::Greater),
    ("=", Operator::Equal),
];

/// `None` when the entry names no mod, its constraint has no version, or it
/// starts with a prefix Oxisort doesn't know: an id never holds a prefix.
pub fn parse_dependency(entry: &str) -> Option<FactorioDependency> {
    let (kind, rest) = split_prefix(entry.trim());
    let (name, constraint) = match rest.find(['<', '>', '=']) {
        Some(at) => (&rest[..at], Some(parse_constraint(&rest[at..])?)),
        None => (rest, None),
    };
    let name = name.trim();
    let valid = name
        .chars()
        .next()
        .is_some_and(|first| first.is_alphanumeric() || first == '_' || first == '-');
    valid.then(|| FactorioDependency {
        kind,
        name: name.to_string(),
        constraint,
    })
}

fn split_prefix(entry: &str) -> (DependencyKind, &str) {
    let prefixes = [
        ("(?)", DependencyKind::HiddenOptional),
        ("?", DependencyKind::Optional),
        ("+", DependencyKind::Optional),
        ("!", DependencyKind::Incompatible),
        ("~", DependencyKind::Unordered),
    ];
    prefixes
        .iter()
        .find_map(|(prefix, kind)| entry.strip_prefix(prefix).map(|rest| (*kind, rest)))
        .unwrap_or((DependencyKind::Required, entry))
}

fn parse_constraint(text: &str) -> Option<VersionConstraint> {
    let (symbol, operator) = OPERATORS
        .iter()
        .find(|(symbol, _)| text.starts_with(symbol))?;
    let version = text[symbol.len()..].trim();
    (!version.is_empty()).then(|| VersionConstraint {
        operator: *operator,
        version: version.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(entry: &str) -> FactorioDependency {
        parse_dependency(entry).expect("valid dependency")
    }

    #[test]
    fn reads_every_prefix() {
        let kinds: Vec<DependencyKind> = ["a", "? a", "(?) a", "~ a", "! a"]
            .iter()
            .map(|entry| parsed(entry).kind)
            .collect();
        assert_eq!(
            kinds,
            [
                DependencyKind::Required,
                DependencyKind::Optional,
                DependencyKind::HiddenOptional,
                DependencyKind::Unordered,
                DependencyKind::Incompatible,
            ]
        );
    }

    #[test]
    fn plus_is_optional() {
        let dependency = parsed("+ quality >= 2.1.0");
        assert_eq!(dependency.kind, DependencyKind::Optional);
        assert_eq!(dependency.name, "quality");
    }

    #[test]
    fn unknown_prefixes_are_not_part_of_the_id() {
        assert_eq!(parse_dependency("* test-mod-b"), None);
        assert_eq!(parse_dependency("& test-mod-b >= 1.0.0"), None);
        assert_eq!(parse_dependency("? ? test-mod-b"), None);
    }

    #[test]
    fn prefixes_need_no_space() {
        let dependency = parsed("?test-mod-b");
        assert_eq!(dependency.kind, DependencyKind::Optional);
        assert_eq!(dependency.name, "test-mod-b");
    }

    #[test]
    fn reads_every_operator() {
        for (entry, operator) in [
            ("a < 1.0.0", Operator::Less),
            ("a <= 1.0.0", Operator::LessOrEqual),
            ("a = 1.0.0", Operator::Equal),
            ("a >= 1.0.0", Operator::GreaterOrEqual),
            ("a > 1.0.0", Operator::Greater),
        ] {
            let constraint = parsed(entry).constraint.expect("has a constraint");
            assert_eq!(constraint.operator, operator, "{entry}");
            assert_eq!(constraint.version, "1.0.0");
        }
    }

    #[test]
    fn names_may_hold_spaces() {
        let dependency = parsed("~ Test Mod C>=0.2.1");
        assert_eq!(dependency.name, "Test Mod C");
        assert_eq!(
            dependency.constraint.map(|c| c.display()).as_deref(),
            Some(">= 0.2.1")
        );
    }

    #[test]
    fn rejects_entries_without_a_name_or_version() {
        assert_eq!(parse_dependency(""), None);
        assert_eq!(parse_dependency("? "), None);
        assert_eq!(parse_dependency("a >="), None);
        assert_eq!(parse_dependency(">= 1.0.0"), None);
    }

    #[test]
    fn constraints_compare_numerically() {
        let constraint = parsed("a >= 1.10.0").constraint.expect("constraint");
        assert_eq!(constraint.accepts("1.9.0"), Some(false));
        assert_eq!(constraint.accepts("1.10.0"), Some(true));
        let below = parsed("a < 2.0.0").constraint.expect("constraint");
        assert_eq!(below.accepts("1.99.0"), Some(true));
        assert_eq!(below.accepts("2.0.0"), Some(false));
        assert_eq!(below.accepts("not a version"), None);
    }
}
