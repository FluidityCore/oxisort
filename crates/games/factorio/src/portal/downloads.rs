//! Mod zips that appear in the user's Downloads folder: the ones that are
//! complete, valid mods the game doesn't have yet, to offer installing. The
//! zip is only read here; installing it is `install_dropped`, which copies it
//! and leaves the original in place.

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use super::install::{validate_zip, zip_name};

/// A zip in Downloads that is a mod the game doesn't have in that version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DownloadedMod {
    pub path: String,
    pub name: String,
    pub version: String,
    /// `{name}_{version}.zip`, the name it gets in `mods`.
    pub file_name: String,
}

/// The zips in `downloads` changed at or after `since` (seconds since the
/// epoch) that are mods missing from `mods_dir`. A zip that can't be read yet
/// (a download still going, with no end of archive) or isn't a mod is left
/// out; it is offered once it is complete. Newest first.
pub fn new_mod_zips(downloads: &Path, since: u64, mods_dir: &Path) -> Vec<DownloadedMod> {
    let Ok(entries) = fs::read_dir(downloads) else {
        return Vec::new();
    };
    let mut found: Vec<(u64, DownloadedMod)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let is_zip = path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"));
            let modified = entry.metadata().ok()?.modified().ok()?;
            let secs = modified.duration_since(UNIX_EPOCH).ok()?.as_secs();
            if !is_zip || !path.is_file() || secs < since {
                return None;
            }
            let info = validate_zip(&path).ok()?;
            let file_name = zip_name(&info);
            (!mods_dir.join(&file_name).exists()).then(|| {
                let offered = DownloadedMod {
                    path: path.to_string_lossy().into_owned(),
                    name: info.name,
                    version: info.version,
                    file_name,
                };
                (secs, offered)
            })
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    found.into_iter().map(|(_, offered)| offered).collect()
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::*;
    use crate::test_support::TempDir;

    fn zip_bytes(files: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, content) in files {
            zip.start_file(*name, SimpleFileOptions::default())
                .expect("start file");
            zip.write_all(content.as_bytes()).expect("write file");
        }
        zip.finish().expect("finish zip").into_inner()
    }

    fn mod_zip(name: &str, version: &str) -> Vec<u8> {
        let info = format!(r#"{{"name":"{name}","version":"{version}"}}"#);
        zip_bytes(&[(&format!("{name}_{version}/info.json"), &info)])
    }

    fn offered(tmp: &TempDir, since: u64) -> Vec<String> {
        new_mod_zips(
            &tmp.path().join("Downloads"),
            since,
            &tmp.path().join("mods"),
        )
        .into_iter()
        .map(|found| found.file_name)
        .collect()
    }

    #[test]
    fn offers_a_new_valid_mod_zip() {
        let tmp = TempDir::new("factorio-downloads-new");
        let zip = tmp.path().join("Downloads").join("download (3).zip");
        fs::create_dir_all(zip.parent().expect("dir")).expect("dir");
        fs::write(&zip, mod_zip("test-mod-a", "2.0.0")).expect("zip");

        let found = new_mod_zips(&tmp.path().join("Downloads"), 0, &tmp.path().join("mods"));

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "test-mod-a");
        assert_eq!(found[0].version, "2.0.0");
        assert_eq!(found[0].file_name, "test-mod-a_2.0.0.zip");
        assert_eq!(Path::new(&found[0].path), zip);
    }

    #[test]
    fn ignores_zips_that_are_not_mods_and_other_files() {
        let tmp = TempDir::new("factorio-downloads-other");
        let downloads = tmp.path().join("Downloads");
        fs::create_dir_all(&downloads).expect("dir");
        fs::write(downloads.join("photos.zip"), zip_bytes(&[("a.txt", "hi")])).expect("zip");
        fs::write(downloads.join("notes.txt"), "text").expect("txt");
        let part = downloads.join("test-mod-a_2.0.0.zip.crdownload");
        fs::write(part, mod_zip("test-mod-a", "2.0.0")).expect("part");
        fs::create_dir_all(downloads.join("folder.zip")).expect("folder");

        assert!(offered(&tmp, 0).is_empty());
    }

    #[test]
    fn waits_for_an_unfinished_download() {
        let tmp = TempDir::new("factorio-downloads-partial");
        let downloads = tmp.path().join("Downloads");
        fs::create_dir_all(&downloads).expect("dir");
        let whole = mod_zip("test-mod-a", "2.0.0");
        let cut = &whole[..whole.len() / 2];
        fs::write(downloads.join("test-mod-a_2.0.0.zip"), cut).expect("partial");
        assert!(offered(&tmp, 0).is_empty());

        fs::write(downloads.join("test-mod-a_2.0.0.zip"), whole).expect("complete");
        assert_eq!(offered(&tmp, 0), ["test-mod-a_2.0.0.zip"]);
    }

    #[test]
    fn ignores_old_zips_and_mods_the_game_already_has() {
        let tmp = TempDir::new("factorio-downloads-old");
        let downloads = tmp.path().join("Downloads");
        fs::create_dir_all(&downloads).expect("dir");
        fs::write(downloads.join("a.zip"), mod_zip("test-mod-a", "2.0.0")).expect("a");
        fs::write(downloads.join("b.zip"), mod_zip("test-lib-b", "1.3.0")).expect("b");
        tmp.write("mods/test-lib-b_1.3.0.zip", "installed");

        assert_eq!(offered(&tmp, 0), ["test-mod-a_2.0.0.zip"]);
        assert!(offered(&tmp, u64::MAX).is_empty());
    }

    #[test]
    fn a_missing_downloads_folder_offers_nothing() {
        let tmp = TempDir::new("factorio-downloads-none");
        assert!(offered(&tmp, 0).is_empty());
    }
}
