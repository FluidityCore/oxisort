//! Importing and exporting mod lists as files, in the game's own format.

use std::fs;
use std::path::Path;

use oxisort_core::GameAdapter;
use serde::Serialize;

use crate::error::CommandError;

/// A mod list read from a file. Nothing is applied until the user saves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ImportedList {
    /// Installed mods from the file, in its load order.
    pub active: Vec<String>,
    /// Mods the file lists that aren't installed.
    pub missing: Vec<String>,
    /// Original entries, retained internally until installed copies are selected.
    #[serde(skip)]
    #[specta(skip)]
    pub copy_ids: Vec<String>,
}

/// Reads the mod list at `path`, splitting installed mods from missing ones.
pub fn import(
    path: &Path,
    adapter: &dyn GameAdapter,
    is_installed: impl Fn(&str) -> bool,
) -> Result<ImportedList, CommandError> {
    let text = fs::read_to_string(path).map_err(|error| file_error(path, error))?;
    Ok(resolve(
        adapter.parse_mod_list(&text)?,
        adapter,
        is_installed,
    ))
}

pub fn resolve(
    copy_ids: Vec<String>,
    adapter: &dyn GameAdapter,
    is_installed: impl Fn(&str) -> bool,
) -> ImportedList {
    let mut seen = std::collections::HashSet::new();
    let (active, missing) = copy_ids
        .iter()
        .map(|id| adapter.canonical_mod_id(id))
        .filter(|id| seen.insert(id.clone()))
        .partition(|id| is_installed(id));
    ImportedList {
        active,
        missing,
        copy_ids,
    }
}

/// Writes `ids` to `path` as a mod list file.
pub fn export(
    path: &Path,
    adapter: &dyn GameAdapter,
    ids: &[String],
    game_version: Option<&str>,
) -> Result<(), CommandError> {
    fs::write(path, adapter.export_mod_list(ids, game_version))
        .map_err(|error| file_error(path, error))
}

fn file_error(path: &Path, error: std::io::Error) -> CommandError {
    CommandError::File(format!("{}: {error}", path.display()))
}
