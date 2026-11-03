//! User patches over other mods, kept in one mod of the user's own so the
//! patched mods are never edited. The format is the game's: core only knows
//! there are definitions to target and patches to check against them.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{AdapterError, GamePaths};

/// A definition a mod declares, which a patch can target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DefEntry {
    /// The definition's type, e.g. a game's kind of item or recipe.
    pub kind: String,
    pub name: String,
    /// File that declares it, relative to the mod's folder.
    pub file: PathBuf,
}

/// How a path into the definitions fares against the targeted mods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "detail")]
pub enum PathCheck {
    /// It finds this many nodes.
    Matches(u32),
    /// It is valid but finds nothing.
    NoMatch,
    /// It uses syntax the checker doesn't evaluate; the game may still accept it.
    Unsupported(String),
    /// It can't be parsed.
    Invalid(String),
}

/// One patch to write: the operations in the game's format and the mods they target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PatchSource {
    /// Stable file-safe id, which names the patch's file.
    pub id: String,
    /// Ids of the mods the patch changes; it is skipped when none of them is active.
    pub targets: Vec<String>,
    /// The patch's operations, in the game's own format.
    pub operations: String,
}

/// What the patch mod says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchModMeta {
    pub id: String,
    pub name: String,
    /// Mods it patches, so it loads after them.
    pub targets: Vec<String>,
    /// Game versions it supports.
    pub versions: Vec<String>,
}

/// The game's patch format. Games without one return `None` from
/// [`crate::GameAdapter::patches`].
pub trait PatchFormat: Send + Sync {
    /// Folder that holds the user's patch mods (one per instance), if the game has one.
    fn patch_root(&self, paths: &GamePaths) -> Option<PathBuf>;
    /// The mod id of the patch mod named after `slug`.
    fn patch_mod_id(&self, slug: &str) -> String;
    /// Writes the patch mod's metadata so the game loads it after `targets`
    /// and knows it supports `versions` of the game.
    fn write_patch_mod(&self, folder: &Path, meta: &PatchModMeta) -> Result<(), AdapterError>;
    /// Where the patch with `id` lives inside the patch mod's folder.
    fn patch_file(&self, folder: &Path, id: &str) -> PathBuf;
    /// The patch file's text for `source`, guarded so it does nothing when its targets are absent.
    fn render_patch(
        &self,
        source: &PatchSource,
        target_names: &[String],
    ) -> Result<String, AdapterError>;
    /// The operations of a patch file written by [`PatchFormat::render_patch`].
    fn read_operations(&self, text: &str) -> Result<String, AdapterError>;
    /// Paths into the definitions that `operations` uses.
    fn operation_paths(&self, operations: &str) -> Result<Vec<String>, AdapterError>;
    /// Definitions declared by the mod in `mod_folder`.
    fn list_defs(&self, mod_folder: &Path) -> Vec<DefEntry>;
    /// The source of one definition of the mod in `mod_folder`.
    fn read_def(&self, mod_folder: &Path, kind: &str, name: &str) -> Option<String>;
    /// How `path` fares against the definitions of the mods in `mod_folders`.
    fn check_path(&self, mod_folders: &[PathBuf], path: &str) -> PathCheck;
    /// A value that changes whenever the mod's definitions or patches change.
    fn fingerprint(&self, mod_folder: &Path) -> String;
}
