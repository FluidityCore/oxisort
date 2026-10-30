use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::ModId;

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
    pub requires: Vec<String>,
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
