//! Thumbnails of zipped mods go to a per-game cache: reused while the zip is
//! unchanged, pruned when the zip changes or goes away, and never a reason
//! for the scan to fail.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use oxisort_adapter_kit::test_support::TempDir;
use oxisort_core::{GameAdapter, Mod};
use oxisort_factorio::{Factorio, paths_for_game};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

const PNG: &[u8] = b"\x89PNG synthetic thumbnail";

fn write_zip(path: &Path, files: &[(&str, &[u8])]) {
    let mut zip = ZipWriter::new(File::create(path).expect("create zip"));
    for (name, content) in files {
        zip.start_file(*name, SimpleFileOptions::default())
            .expect("start file");
        zip.write_all(content).expect("write file");
    }
    zip.finish().expect("finish zip");
}

fn info(name: &str) -> String {
    format!(r#"{{"name":"{name}","version":"1.0.0"}}"#)
}

fn zip_mod(mods: &Path, name: &str, thumbnail: Option<&[u8]>) {
    let info_path = format!("{name}_1.0.0/info.json");
    let thumbnail_path = format!("{name}_1.0.0/thumbnail.png");
    let info = info(name);
    let mut files: Vec<(&str, &[u8])> = vec![(&info_path, info.as_bytes())];
    if let Some(bytes) = thumbnail {
        files.push((&thumbnail_path, bytes));
    }
    write_zip(&mods.join(format!("{name}_1.0.0.zip")), &files);
}

struct Setup {
    tmp: TempDir,
    mods: PathBuf,
    cache: PathBuf,
}

fn setup(name: &str) -> Setup {
    let tmp = TempDir::new(&format!("factorio-thumbnails-{name}"));
    tmp.write("game/data/base/info.json", &info("base"));
    let mods = tmp.path().join("appdata").join("mods");
    fs::create_dir_all(&mods).expect("mods folder");
    let cache = tmp.path().join("data").join("factorio").join("previews");
    Setup { tmp, mods, cache }
}

fn scan(setup: &Setup) -> Vec<Mod> {
    let paths = paths_for_game(
        setup.tmp.path().join("game"),
        Some(setup.tmp.path().join("appdata")),
    );
    let mut mods = Factorio.scan_mods(&paths).mods;
    Factorio.cache_previews(&mut mods, &setup.cache);
    mods
}

fn preview_of(mods: &[Mod], id: &str) -> Option<PathBuf> {
    mods.iter()
        .find(|found| found.id.id == id)
        .unwrap_or_else(|| panic!("{id} scanned"))
        .preview
        .clone()
}

fn cached_files(setup: &Setup) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(&setup.cache) else {
        return Vec::new();
    };
    entries.flatten().map(|entry| entry.path()).collect()
}

#[test]
fn a_zip_with_a_thumbnail_gets_it_from_the_cache() {
    let setup = setup("a_zip_with_a_thumbnail_gets_it_from_the_cache");
    zip_mod(&setup.mods, "test-with", Some(PNG));
    let mods = scan(&setup);
    let preview = preview_of(&mods, "test-with").expect("has a preview");
    assert!(preview.starts_with(&setup.cache));
    assert_eq!(fs::read(preview).expect("cached"), PNG);
}

#[test]
fn a_zip_without_a_thumbnail_has_no_preview_and_is_not_reopened() {
    let setup = setup("a_zip_without_a_thumbnail_has_no_preview_and_is_not_reopened");
    zip_mod(&setup.mods, "test-without", None);
    assert_eq!(preview_of(&scan(&setup), "test-without"), None);
    let files = cached_files(&setup);
    assert_eq!(files.len(), 1, "an empty marker records the lookup");
    assert_eq!(fs::metadata(&files[0]).expect("marker").len(), 0);
}

#[test]
fn a_broken_zip_does_not_stop_the_scan_or_the_other_thumbnails() {
    let setup = setup("a_broken_zip_does_not_stop_the_scan_or_the_other_thumbnails");
    zip_mod(&setup.mods, "test-with", Some(PNG));
    fs::write(setup.mods.join("test-garbage_1.0.0.zip"), "not a zip").expect("write");
    write_zip(
        &setup.mods.join("test-nested_1.0.0.zip"),
        &[("a/b/info.json", b"{}")],
    );
    let mods = scan(&setup);
    assert!(preview_of(&mods, "test-with").is_some());
    assert_eq!(cached_files(&setup).len(), 1);
}

#[test]
fn the_cache_is_reused_without_extracting_again() {
    let setup = setup("the_cache_is_reused_without_extracting_again");
    zip_mod(&setup.mods, "test-with", Some(PNG));
    let first = preview_of(&scan(&setup), "test-with").expect("has a preview");
    fs::write(&first, b"already cached").expect("overwrite the cache");
    let second = preview_of(&scan(&setup), "test-with").expect("has a preview");
    assert_eq!(second, first);
    assert_eq!(fs::read(second).expect("cached"), b"already cached");
}

#[test]
fn a_changed_zip_is_extracted_again_and_the_old_thumbnail_goes() {
    let setup = setup("a_changed_zip_is_extracted_again_and_the_old_thumbnail_goes");
    zip_mod(&setup.mods, "test-with", Some(PNG));
    let first = preview_of(&scan(&setup), "test-with").expect("has a preview");
    zip_mod(&setup.mods, "test-with", Some(b"\x89PNG newer"));
    let later = SystemTime::now() + Duration::from_secs(120);
    File::options()
        .write(true)
        .open(setup.mods.join("test-with_1.0.0.zip"))
        .and_then(|file| file.set_modified(later))
        .expect("touch the zip");
    let second = preview_of(&scan(&setup), "test-with").expect("has a preview");
    assert_ne!(second, first);
    assert_eq!(fs::read(&second).expect("cached"), b"\x89PNG newer");
    assert_eq!(cached_files(&setup), [second]);
}

#[test]
fn thumbnails_of_removed_zips_are_deleted() {
    let setup = setup("thumbnails_of_removed_zips_are_deleted");
    zip_mod(&setup.mods, "test-gone", Some(PNG));
    zip_mod(&setup.mods, "test-kept", Some(PNG));
    scan(&setup);
    assert_eq!(cached_files(&setup).len(), 2);
    fs::remove_file(setup.mods.join("test-gone_1.0.0.zip")).expect("remove");
    let mods = scan(&setup);
    let files = cached_files(&setup);
    assert_eq!(files, [preview_of(&mods, "test-kept").expect("kept")]);
}

#[test]
fn an_unpacked_mod_keeps_its_own_thumbnail() {
    let setup = setup("an_unpacked_mod_keeps_its_own_thumbnail");
    setup.tmp.write(
        "appdata/mods/test-folder_1.0.0/info.json",
        &info("test-folder"),
    );
    setup
        .tmp
        .write("appdata/mods/test-folder_1.0.0/thumbnail.png", "png");
    let preview = preview_of(&scan(&setup), "test-folder").expect("has a preview");
    assert!(preview.starts_with(setup.mods.join("test-folder_1.0.0")));
    assert!(cached_files(&setup).is_empty());
}
