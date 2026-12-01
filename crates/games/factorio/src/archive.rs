//! Reads `info.json` from a zipped mod: `name_version.zip` holding one top
//! folder with the mod's files.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use zip::ZipArchive;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ArchiveError {
    /// The file can't be opened or isn't a readable zip.
    #[error("{0}")]
    Broken(String),
    #[error("no info.json in the zip's top folder")]
    NoInfo,
}

/// The text of `<top folder>/info.json` inside the zip at `path`.
pub fn read_info(path: &Path) -> Result<String, ArchiveError> {
    let broken = |error: &dyn std::fmt::Display| ArchiveError::Broken(error.to_string());
    let file = File::open(path).map_err(|e| broken(&e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| broken(&e))?;
    let index = info_index(&archive).ok_or(ArchiveError::NoInfo)?;
    let mut entry = archive.by_index(index).map_err(|e| broken(&e))?;
    let mut text = String::new();
    entry.read_to_string(&mut text).map_err(|e| broken(&e))?;
    Ok(text)
}

fn info_index(archive: &ZipArchive<File>) -> Option<usize> {
    (0..archive.len()).find(|&index| {
        archive
            .name_for_index(index)
            .and_then(Result::ok)
            .is_some_and(|name| is_top_info(&name))
    })
}

/// `<top folder>/info.json`.
fn is_top_info(name: &str) -> bool {
    let parts: Vec<&str> = name.split(['/', '\\']).collect();
    parts.len() == 2 && parts[1] == "info.json"
}
