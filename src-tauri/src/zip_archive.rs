//! Zip archives read and written in process, so installing, backing up and
//! restoring don't depend on the system's `tar` (GNU tar can't read zips and
//! writes a tar under a `.zip` name).

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::CommandError;

/// Whether `path` starts like a zip (a local file header or an empty archive).
pub fn is_zip(path: &Path) -> bool {
    let mut magic = [0u8; 4];
    File::open(path)
        .and_then(|mut file| file.read_exact(&mut magic))
        .is_ok_and(|()| magic == *b"PK\x03\x04" || magic == *b"PK\x05\x06")
}

/// Unpacks the zip `archive` into `into`. Every entry is checked first: an
/// entry that would land outside `into` (`../`, an absolute path) or a link
/// rejects the whole archive before anything is written.
pub fn extract(archive: &Path, into: &Path) -> Result<(), CommandError> {
    let mut zip = open(archive)?;
    let entries = safe_entries(&mut zip, archive)?;
    for (index, relative) in entries.into_iter().enumerate() {
        let mut entry = zip.by_index(index).map_err(|e| zip_error(archive, e))?;
        let target = into.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|e| file_error(&target, e))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| file_error(parent, e))?;
        }
        let mut file = File::create(&target).map_err(|e| file_error(&target, e))?;
        io::copy(&mut entry, &mut file).map_err(|e| file_error(&target, e))?;
    }
    Ok(())
}

/// The path of each entry inside the archive, or why the archive is unsafe.
fn safe_entries(zip: &mut ZipArchive<File>, archive: &Path) -> Result<Vec<PathBuf>, CommandError> {
    (0..zip.len())
        .map(|index| {
            let entry = zip.by_index_raw(index).map_err(|e| zip_error(archive, e))?;
            if entry.is_symlink() {
                return Err(unsafe_archive("a link"));
            }
            let name = String::from_utf8_lossy(entry.name_raw());
            entry
                .enclosed_name()
                .filter(|_| safe_entry(&name))
                .ok_or_else(|| unsafe_archive(&format!("the path {name}")))
        })
        .collect()
}

/// Whether an archive entry named `name` stays inside the folder it is unpacked
/// into: relative, `/`-separated, with no `..`, root or drive.
pub fn safe_entry(name: &str) -> bool {
    let path = Path::new(name);
    !name.contains('\\')
        && !name.contains(':')
        && !path.is_absolute()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}

/// Packs `names` (files or folders, relative to `base`) into the zip `archive`.
pub fn create(
    archive: &Path,
    base: &Path,
    names: &[std::ffi::OsString],
) -> Result<(), CommandError> {
    let file = File::create(archive).map_err(|e| file_error(archive, e))?;
    let mut zip = ZipWriter::new(file);
    for name in names {
        add(&mut zip, base, Path::new(name))?;
    }
    zip.finish().map_err(|e| zip_error(archive, e))?;
    Ok(())
}

/// Adds `relative` (inside `base`) to `zip`, folders with everything in them.
fn add(zip: &mut ZipWriter<File>, base: &Path, relative: &Path) -> Result<(), CommandError> {
    let path = base.join(relative);
    let name = entry_name(relative);
    let metadata = fs::metadata(&path).map_err(|e| file_error(&path, e))?;
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(metadata.len() >= u64::from(u32::MAX));
    if metadata.is_dir() {
        zip.add_directory(format!("{name}/"), options)
            .map_err(|e| zip_error(&path, e))?;
        let mut children: Vec<_> = fs::read_dir(&path)
            .map_err(|e| file_error(&path, e))?
            .filter_map(Result::ok)
            .map(|entry| relative.join(entry.file_name()))
            .collect();
        children.sort();
        return children.iter().try_for_each(|child| add(zip, base, child));
    }
    zip.start_file(name, options)
        .map_err(|e| zip_error(&path, e))?;
    let mut file = File::open(&path).map_err(|e| file_error(&path, e))?;
    io::copy(&mut file, zip).map_err(|e| file_error(&path, e))?;
    Ok(())
}

/// A zip entry name: the path's parts joined with `/`, on every system.
fn entry_name(relative: &Path) -> String {
    relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn open(archive: &Path) -> Result<ZipArchive<File>, CommandError> {
    let file = File::open(archive).map_err(|e| file_error(archive, e))?;
    ZipArchive::new(file).map_err(|e| zip_error(archive, e))
}

fn unsafe_archive(what: &str) -> CommandError {
    CommandError::Unavailable(format!("Archive contains an unsafe entry: {what}"))
}

fn zip_error(path: &Path, error: impl std::fmt::Display) -> CommandError {
    CommandError::File(format!("{}: {error}", path.display()))
}

fn file_error(path: &Path, error: io::Error) -> CommandError {
    CommandError::File(format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::io::Write;

    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-zip-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A zip with one entry written as `name`, as a hostile archive would.
    fn zip_with_entry(path: &Path, name: &str, link: bool) {
        let mut zip = ZipWriter::new(File::create(path).unwrap());
        let options = SimpleFileOptions::default();
        if link {
            zip.add_symlink(name, "C:/Windows", options).unwrap();
        } else {
            zip.start_file(name, options).unwrap();
            zip.write_all(b"test").unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn creates_a_zip_that_extracts_back_with_its_folders() {
        let dir = temp("roundtrip");
        let base = dir.join("base");
        fs::create_dir_all(base.join("Saves/Test Save")).unwrap();
        fs::write(base.join("Saves/Test Save/map.bin"), "map").unwrap();
        fs::write(base.join("notes ñ.txt"), "notes").unwrap();
        let archive = dir.join("backup.zip");
        let names = [OsString::from("Saves"), OsString::from("notes ñ.txt")];
        create(&archive, &base, &names).unwrap();
        assert!(is_zip(&archive));

        let out = dir.join("out");
        fs::create_dir_all(&out).unwrap();
        extract(&archive, &out).unwrap();
        let map = fs::read_to_string(out.join("Saves/Test Save/map.bin")).unwrap();
        assert_eq!(map, "map");
        assert_eq!(
            fs::read_to_string(out.join("notes ñ.txt")).unwrap(),
            "notes"
        );
    }

    #[test]
    fn entries_outside_the_folder_or_links_reject_the_whole_archive() {
        let dir = temp("unsafe");
        for (case, name, link) in [
            ("parent", "../evil.txt", false),
            ("nested", "mod/../../evil.txt", false),
            ("absolute", "/evil.txt", false),
            ("link", "mod/link", true),
        ] {
            let archive = dir.join(format!("{case}.zip"));
            zip_with_entry(&archive, name, link);
            let out = dir.join(case);
            fs::create_dir_all(&out).unwrap();
            let error = extract(&archive, &out).unwrap_err();
            assert!(format!("{error:?}").contains("unsafe"), "{case}: {error:?}");
            assert_eq!(
                fs::read_dir(&out).unwrap().count(),
                0,
                "{case} wrote something"
            );
        }
        assert!(!dir.join("evil.txt").exists());
    }

    #[test]
    fn a_file_that_is_not_a_zip_is_told_apart() {
        let dir = temp("magic");
        fs::write(dir.join("steamcmd.tar.gz"), [0x1f, 0x8b, 0x08, 0x00]).unwrap();
        assert!(!is_zip(&dir.join("steamcmd.tar.gz")));
        assert!(!is_zip(&dir.join("missing.zip")));
    }
}
