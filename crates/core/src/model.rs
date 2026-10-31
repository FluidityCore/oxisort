use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::ModId;

/// A dependency on another mod of the same game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct Dependency {
    pub id: String,
    /// An absent or inactive optional dependency does not need activating.
    /// When active, it still loads first and must meet `required_version`.
    #[serde(default)]
    pub optional: bool,
    /// Minimum mod version, interpreted only by the game's version comparator.
    #[serde(default)]
    pub required_version: Option<String>,
}

impl Dependency {
    pub fn required(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            optional: false,
            required_version: None,
        }
    }
}

/// A mod as seen by Oxisort, independent of the game it belongs to.
///
/// Relations (`requires`, `load_after`…) hold ids of other mods of the same
/// game. Anything game-specific goes in `extra`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Mod {
    pub id: ModId,
    pub name: String,
    pub version: Option<String>,
    /// Free-text description written by the mod author.
    #[serde(default)]
    pub description: Option<String>,
    /// One line taken from the start of `description`, if it has prose.
    #[serde(default)]
    pub summary: Option<String>,
    /// The mod's web page, if it declares one.
    #[serde(default)]
    pub url: Option<String>,
    /// Preview image shipped with the mod.
    #[serde(default)]
    pub preview: Option<PathBuf>,
    pub authors: Vec<String>,
    /// Folder the mod was found in.
    pub path: PathBuf,
    /// Label of the mod root it came from (see [`crate::ModRoot`]).
    pub source: String,
    pub supported_versions: Vec<String>,
    pub requires: Vec<Dependency>,
    /// Required id -> ids of other mods that satisfy that requirement too.
    #[serde(default)]
    pub alternatives: HashMap<String, Vec<String>>,
    pub load_after: Vec<String>,
    pub load_before: Vec<String>,
    pub incompatible_with: Vec<String>,
    pub extra: serde_json::Value,
}

impl Mod {
    /// Ids that satisfy the requirement `dep`: itself, then its alternatives
    /// when `use_alternatives` is set.
    pub fn satisfiers<'a>(
        &'a self,
        dep: &'a str,
        use_alternatives: bool,
    ) -> impl Iterator<Item = &'a str> {
        let alternatives = self.alternatives.get(dep).filter(|_| use_alternatives);
        std::iter::once(dep).chain(alternatives.into_iter().flatten().map(String::as_str))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependency_defaults_to_required_without_a_version() {
        let dependency: Dependency = serde_json::from_str(r#"{"id":"b"}"#).unwrap();
        assert_eq!(dependency, Dependency::required("b"));
    }

    #[test]
    fn dependency_metadata_survives_serialization() {
        let dependency = Dependency {
            id: "b".into(),
            optional: true,
            required_version: Some("v10".into()),
        };
        let json = serde_json::to_string(&dependency).unwrap();
        assert_eq!(
            serde_json::from_str::<Dependency>(&json).unwrap(),
            dependency
        );
    }
}
