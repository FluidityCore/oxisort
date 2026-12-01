use std::io::Write;

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;
use crate::portal::fixtures::FakePortal;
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
    let info = format!(r#"{{"name":"{name}","version":"{version}","factorio_version":"2.0"}}"#);
    zip_bytes(&[(&format!("{name}_{version}/info.json"), &info)])
}

fn session() -> Session {
    Session {
        username: "tester".into(),
        token: "secret".into(),
    }
}

fn planned(name: &str, version: &str, sha1: &str) -> PlannedMod {
    PlannedMod {
        name: name.into(),
        title: name.into(),
        version: version.into(),
        file_name: format!("{name}_{version}.zip"),
        download_url: format!("/download/{name}/1"),
        sha1: sha1.into(),
        page_url: String::new(),
        installed_version: None,
        required_by: None,
        incompatible_with: Vec::new(),
    }
}

#[test]
fn the_login_page_means_no_session() {
    assert_eq!(
        check_download("/login", b"<!DOCTYPE html>"),
        Err(PortalError::NeedsSession)
    );
    assert_eq!(
        check_download("/download/test-mod-a/1", b"<html>"),
        Err(PortalError::NeedsSession)
    );
    assert_eq!(
        check_download("/download/test-mod-a/1", b"PK\x03\x04rest"),
        Ok(())
    );
}

#[test]
fn hashes_with_sha1() {
    let tmp = TempDir::new("factorio-portal-sha1");
    tmp.write("abc.txt", "abc");
    assert_eq!(
        file_sha1(&tmp.path().join("abc.txt")).as_deref(),
        Ok("a9993e364706816aba3e25717850c26c9cd0d89d")
    );
}

#[test]
fn validates_dropped_zips() {
    let tmp = TempDir::new("factorio-portal-validate");
    let good = tmp.path().join("good.zip");
    fs::write(&good, mod_zip("test-mod-a", "1.0.0")).expect("write");
    assert_eq!(
        validate_zip(&good).map(|i| i.version).as_deref(),
        Ok("1.0.0")
    );
    let other = tmp.path().join("other.zip");
    fs::write(&other, zip_bytes(&[("readme.txt", "hello")])).expect("write");
    assert!(matches!(validate_zip(&other), Err(DropError::NotAMod(_))));
    let bad_info = tmp.path().join("bad-info.zip");
    fs::write(&bad_info, zip_bytes(&[("x/info.json", "{broken")])).expect("write");
    assert!(matches!(
        validate_zip(&bad_info),
        Err(DropError::NotAMod(_))
    ));
    let broken = tmp.path().join("broken.zip");
    fs::write(&broken, "not a zip").expect("write");
    assert!(matches!(validate_zip(&broken), Err(DropError::Broken(_))));
    let text = tmp.path().join("notes.txt");
    fs::write(&text, "text").expect("write");
    let mods = tmp.path().join("mods");
    assert_eq!(install_dropped(&text, &mods), Err(DropError::NotAZip));
}

#[test]
fn a_dropped_zip_replaces_other_copies_of_the_mod() {
    let tmp = TempDir::new("factorio-portal-drop");
    let mods = tmp.path().join("mods");
    fs::create_dir_all(&mods).expect("mods");
    fs::write(
        mods.join("test-mod-a_0.9.0.zip"),
        mod_zip("test-mod-a", "0.9.0"),
    )
    .expect("old");
    tmp.write(
        "mods/test-mod-a/info.json",
        r#"{"name":"test-mod-a","version":"0.8.0"}"#,
    );
    fs::write(
        mods.join("test-mod-b_1.0.0.zip"),
        mod_zip("test-mod-b", "1.0.0"),
    )
    .expect("b");
    let dropped = tmp.path().join("download (1).zip");
    fs::write(&dropped, mod_zip("test-mod-a", "1.0.0")).expect("dropped");

    let placed = install_dropped(&dropped, &mods).expect("installed");

    assert_eq!(placed.installed.file_name, "test-mod-a_1.0.0.zip");
    assert!(mods.join("test-mod-a_1.0.0.zip").is_file());
    assert!(dropped.is_file(), "the original stays");
    let mut replaced = placed.replaced;
    replaced.sort();
    assert_eq!(
        replaced,
        [mods.join("test-mod-a"), mods.join("test-mod-a_0.9.0.zip")]
    );
}

#[test]
fn installs_a_download_with_a_matching_checksum() {
    let tmp = TempDir::new("factorio-portal-download");
    let mods = tmp.path().join("mods");
    let bytes = mod_zip("test-mod-a", "2.0.0");
    let staged = tmp.path().join("hash.zip");
    fs::write(&staged, &bytes).expect("write");
    let sha1 = file_sha1(&staged).expect("hash");
    let portal = FakePortal {
        files: [("/download/test-mod-a/1".to_string(), bytes)].into(),
        ..FakePortal::default()
    };

    let wrong = download_release(
        &portal,
        &planned("test-mod-a", "2.0.0", "00"),
        &session(),
        &mods,
    );
    assert!(matches!(wrong, Err(PortalError::Checksum(_))));
    let other = download_release(
        &portal,
        &planned("test-mod-a", "3.0.0", &sha1),
        &session(),
        &mods,
    );
    assert!(matches!(other, Err(PortalError::NotAMod(_))));
    let placed = download_release(
        &portal,
        &planned("test-mod-a", "2.0.0", &sha1),
        &session(),
        &mods,
    )
    .expect("installed");

    assert_eq!(placed.installed.file_name, "test-mod-a_2.0.0.zip");
    assert!(mods.join("test-mod-a_2.0.0.zip").is_file());
    let leftovers: Vec<_> = fs::read_dir(tmp.path())
        .expect("list")
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".part"))
        .collect();
    assert!(leftovers.is_empty());
}

#[test]
fn a_download_without_session_installs_nothing() {
    let tmp = TempDir::new("factorio-portal-no-session");
    let mods = tmp.path().join("mods");
    let result = download_release(
        &FakePortal::default(),
        &planned("test-mod-a", "2.0.0", "00"),
        &session(),
        &mods,
    );
    assert_eq!(result, Err(PortalError::NeedsSession));
    assert!(!mods.exists());
}

#[test]
fn lists_planned_files_still_missing() {
    let tmp = TempDir::new("factorio-portal-missing");
    tmp.write("mods/test-mod-a_2.0.0.zip", "zip");
    let expected = vec![
        "test-mod-a_2.0.0.zip".to_string(),
        "test-lib-b_1.3.0.zip".to_string(),
    ];
    assert_eq!(
        still_missing(&tmp.path().join("mods"), &expected),
        ["test-lib-b_1.3.0.zip"]
    );
}

#[test]
fn an_update_download_replaces_the_previous_version() {
    let tmp = TempDir::new("factorio-portal-update");
    let mods = tmp.path().join("mods");
    fs::create_dir_all(&mods).expect("mods");
    let old = mods.join("test-mod-a_1.0.0.zip");
    fs::write(&old, mod_zip("test-mod-a", "1.0.0")).expect("old");
    let bytes = mod_zip("test-mod-a", "2.0.0");
    let staged = tmp.path().join("hash.zip");
    fs::write(&staged, &bytes).expect("write");
    let sha1 = file_sha1(&staged).expect("hash");
    let portal = FakePortal {
        files: [("/download/test-mod-a/1".to_string(), bytes)].into(),
        ..FakePortal::default()
    };

    let placed = download_release(
        &portal,
        &planned("test-mod-a", "2.0.0", &sha1),
        &session(),
        &mods,
    )
    .expect("updated");

    assert_eq!(placed.installed.version, "2.0.0");
    assert_eq!(placed.replaced, [old]);
}
