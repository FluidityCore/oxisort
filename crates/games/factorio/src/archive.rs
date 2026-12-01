//! Reads files from a zipped mod: `name_version.zip` holding one top folder
//! with the mod's files.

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

/// A thumbnail bigger than this is not worth caching.
const MAX_THUMBNAIL_BYTES: u64 = 8 * 1024 * 1024;

/// The text of `<top folder>/info.json` inside the zip at `path`.
pub fn read_info(path: &Path) -> Result<String, ArchiveError> {
    let bytes = read_top_file(path, "info.json", u64::MAX)
        .map_err(ArchiveError::Broken)?
        .ok_or(ArchiveError::NoInfo)?;
    String::from_utf8(bytes).map_err(|e| ArchiveError::Broken(e.to_string()))
}

/// The bytes of `<top folder>/thumbnail.png`, or `None` if the zip has none.
pub fn read_thumbnail(path: &Path) -> Result<Option<Vec<u8>>, String> {
    read_top_file(path, "thumbnail.png", MAX_THUMBNAIL_BYTES)
}

fn read_top_file(path: &Path, file_name: &str, max_bytes: u64) -> Result<Option<Vec<u8>>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let Some(index) = top_file_index(&archive, file_name) else {
        return Ok(None);
    };
    let entry = archive.by_index(index).map_err(|e| e.to_string())?;
    if entry.size() > max_bytes {
        return Err(format!("{file_name} is too big"));
    }
    let mut bytes = Vec::new();
    entry
        .take(max_bytes)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok(Some(bytes))
}

fn top_file_index(archive: &ZipArchive<File>, file_name: &str) -> Option<usize> {
    (0..archive.len()).find(|&index| {
        archive
            .name_for_index(index)
            .and_then(Result::ok)
            .is_some_and(|name| is_top_file(&name, file_name))
    })
}

/// `<top folder>/<file_name>`.
fn is_top_file(name: &str, file_name: &str) -> bool {
    let parts: Vec<&str> = name.split(['/', '\\']).collect();
    parts.len() == 2 && parts[1] == file_name
}
