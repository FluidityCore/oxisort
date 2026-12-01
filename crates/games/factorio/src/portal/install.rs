//! Puts mod zips into `<write data>/mods` as `{name}_{version}.zip`, kept
//! zipped (the game reads zips): downloads checked against the portal's
//! sha1, and zips the user drops after checking their `info.json`.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use oxisort_core::{GamePaths, ModRoot};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use super::{PlannedMod, PortalError, PortalHttp, Session};
use crate::archive::{self, ArchiveError};
use crate::info::{ModInfo, parse_info};
use crate::paths::LOCAL_SOURCE;
use crate::scanner::scan;

/// A mod that was put into `mods`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct InstalledMod {
    pub name: String,
    pub version: String,
    pub file_name: String,
}

/// An installed zip and the other copies of the same mod it replaces; the
/// caller moves those to the recycle bin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    pub installed: InstalledMod,
    pub replaced: Vec<PathBuf>,
}

/// Why a dropped file wasn't installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "detail")]
pub enum DropError {
    NotAZip,
    /// The zip can't be read.
    Broken(String),
    /// A readable zip without a valid `info.json` in its top folder.
    NotAMod(String),
    File(String),
}

/// One dropped file and what happened to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DroppedFile {
    pub path: String,
    pub installed: Option<InstalledMod>,
    pub error: Option<DropError>,
}

/// What happened to dropped files, and which expected files (e.g. of a
/// plan) are still not in `mods`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DropReport {
    pub files: Vec<DroppedFile>,
    pub still_missing: Vec<String>,
}

/// Whether a download is a zip: the portal answers a request without a
/// valid session with its login page (`final_path` is the path the
/// request ended on, after redirects; `head` the body's first bytes).
pub fn check_download(final_path: &str, head: &[u8]) -> Result<(), PortalError> {
    if final_path.starts_with("/login") || !head.starts_with(b"PK\x03\x04") {
        Err(PortalError::NeedsSession)
    } else {
        Ok(())
    }
}

/// The mod inside the zip at `path`.
pub fn validate_zip(path: &Path) -> Result<ModInfo, DropError> {
    let text = archive::read_info(path).map_err(|error| match error {
        ArchiveError::Broken(message) => DropError::Broken(message),
        ArchiveError::NoInfo => DropError::NotAMod(error.to_string()),
    })?;
    let info = parse_info(&text).map_err(|e| DropError::NotAMod(e.to_string()))?;
    if info.name.contains(['/', '\\', ':']) || info.name.starts_with('.') {
        return Err(DropError::NotAMod(format!(
            "invalid mod name {}",
            info.name
        )));
    }
    Ok(info)
}

/// Installs a zip the user dropped: it must be a Factorio mod; it is copied,
/// the original stays where it was.
pub fn install_dropped(path: &Path, mods_dir: &Path) -> Result<Placed, DropError> {
    let is_zip = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"));
    if !is_zip || !path.is_file() {
        return Err(DropError::NotAZip);
    }
    let info = validate_zip(path)?;
    let file = |e: std::io::Error| DropError::File(e.to_string());
    fs::create_dir_all(mods_dir).map_err(file)?;
    let staged = mods_dir.join(format!(".{}.oxisort-part", zip_name(&info)));
    fs::copy(path, &staged).map_err(file)?;
    place(&staged, &info, mods_dir).map_err(|error| {
        let _ = fs::remove_file(&staged);
        DropError::File(error.to_string())
    })
}

/// Downloads one planned release with the user's session, checks its sha1
/// and its `info.json`, and installs it. The partial file is next to
/// `mods_dir` and removed on failure.
pub fn download_release(
    http: &dyn PortalHttp,
    planned: &PlannedMod,
    session: &Session,
    mods_dir: &Path,
) -> Result<Placed, PortalError> {
    let staging = mods_dir.parent().unwrap_or(mods_dir);
    let safe: String = planned
        .name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    let staged = staging.join(format!(".oxisort-portal-{safe}.part"));
    let result = fetch_checked(http, planned, session, &staged)
        .and_then(|info| place(&staged, &info, mods_dir));
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result
}

fn fetch_checked(
    http: &dyn PortalHttp,
    planned: &PlannedMod,
    session: &Session,
    staged: &Path,
) -> Result<ModInfo, PortalError> {
    http.download(&planned.download_url, session, staged)?;
    if !file_sha1(staged)?.eq_ignore_ascii_case(planned.sha1.trim()) {
        return Err(PortalError::Checksum(planned.file_name.clone()));
    }
    let info = validate_zip(staged).map_err(|e| PortalError::NotAMod(format!("{e:?}")))?;
    if info.name != planned.name || info.version != planned.version {
        return Err(PortalError::NotAMod(format!(
            "{} holds {} {} instead",
            planned.file_name, info.name, info.version
        )));
    }
    Ok(info)
}

fn file_sha1(path: &Path) -> Result<String, PortalError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Moves `staged` to `mods_dir/{name}_{version}.zip` (on the same drive)
/// and finds the other copies of the mod it replaces.
pub fn place(staged: &Path, info: &ModInfo, mods_dir: &Path) -> Result<Placed, PortalError> {
    fs::create_dir_all(mods_dir)?;
    let file_name = zip_name(info);
    let target = mods_dir.join(&file_name);
    fs::rename(staged, &target)?;
    Ok(Placed {
        replaced: other_copies(mods_dir, &info.name, &target),
        installed: InstalledMod {
            name: info.name.clone(),
            version: info.version.clone(),
            file_name,
        },
    })
}

pub(super) fn zip_name(info: &ModInfo) -> String {
    format!("{}_{}.zip", info.name, info.version)
}

/// Zips and folders in `mods_dir` holding the mod `name`, except `keep`.
pub fn other_copies(mods_dir: &Path, name: &str, keep: &Path) -> Vec<PathBuf> {
    let paths = GamePaths {
        game_dir: mods_dir.to_path_buf(),
        mod_roots: vec![ModRoot {
            label: LOCAL_SOURCE.into(),
            path: mods_dir.to_path_buf(),
        }],
        config_dir: None,
    };
    scan(&paths)
        .mods
        .into_iter()
        .filter(|found| found.id.id == name && found.path != keep)
        .map(|found| found.path)
        .collect()
}

/// The `expected` file names (e.g. a plan's) not yet in `mods_dir`.
pub fn still_missing(mods_dir: &Path, expected: &[String]) -> Vec<String> {
    expected
        .iter()
        .filter(|file_name| !mods_dir.join(file_name).is_file())
        .cloned()
        .collect()
}

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
