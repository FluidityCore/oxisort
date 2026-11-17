//! When Steam last updated each installed Workshop item.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use oxisort_core::{AdapterError, GamePaths, Mod, RemoteVersion};
use oxisort_steam::{acf, appworkshop_acf_path};

use crate::files::{io_error, malformed};

/// The label of the mod root holding Workshop content, and the `source` of
/// the mods scanned from it.
pub const WORKSHOP_SOURCE: &str = "workshop";

/// `<steamapps>/workshop/appworkshop_<app id>.acf`, two levels above the
/// Workshop content folder.
fn acf_path(paths: &GamePaths, app_id: u32) -> Option<PathBuf> {
    let content = &paths
        .mod_roots
        .iter()
        .find(|root| root.label == WORKSHOP_SOURCE)?
        .path;
    appworkshop_acf_path(content, app_id)
}

/// The scanned Workshop `mods` that Steam knows an update time for, each
/// one reported (an item holding several mods appears once per mod). Empty
/// when there is no Workshop folder or no `.acf` yet; mods missing from the
/// `.acf` are skipped.
pub fn remote_versions(
    paths: &GamePaths,
    mods: &[Mod],
    app_id: u32,
) -> Result<Vec<RemoteVersion>, AdapterError> {
    let Some(path) = acf_path(paths, app_id) else {
        return Ok(Vec::new());
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(io_error(&path, error)),
    };
    let times = acf::workshop_times(&text).map_err(|message| malformed(&path, message))?;
    Ok(mods
        .iter()
        .filter(|found| found.source == WORKSHOP_SOURCE)
        .filter_map(|found| {
            let remote_id = found.extra.get("workshop_id")?.as_str()?;
            let local_updated = *times.get(remote_id)?;
            Some(RemoteVersion {
                mod_id: found.id.id.clone(),
                remote_id: remote_id.to_string(),
                local_updated,
            })
        })
        .collect())
}
