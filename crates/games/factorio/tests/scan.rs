//! Scans a synthetic install: official mods in `data`, user mods zipped and
//! unpacked, and broken ones that must not stop the scan.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use oxisort_adapter_kit::test_support::TempDir;
use oxisort_core::{GameAdapter, IssueKind, Mod, sort};
use oxisort_factorio::{Factorio, paths_for_game};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

const CFG: &str = "config-path=__PATH__system-write-data__/config\n\
    use-system-read-write-data-directories=true\n";

fn write_zip(path: &Path, files: &[(&str, &str)]) {
    let mut zip = ZipWriter::new(File::create(path).expect("create zip"));
    for (name, content) in files {
        zip.start_file(*name, SimpleFileOptions::default())
            .expect("start file");
        zip.write_all(content.as_bytes()).expect("write file");
    }
    zip.finish().expect("finish zip");
}

/// `game/` with base, space-age and core; `appdata/mods` with user mods.
fn install(tmp: &TempDir) {
    tmp.write("game/config-path.cfg", CFG);
    tmp.write("game/data/core/readme.txt", "not a mod");
    tmp.write(
        "game/data/base/info.json",
        r#"{"name":"base","version":"2.1.25","title":"Base mod","dependencies":[]}"#,
    );
    tmp.write(
        "game/data/space-age/info.json",
        r#"{"name":"space-age","version":"2.1.25","dependencies":["base","quality"]}"#,
    );
    tmp.write(
        "appdata/mods/test-mod-a_1.0.0/info.json",
        r#"{"name":"test-mod-a","version":"1.0.0","title":"Test Mod A","author":"Tester",
            "factorio_version":"2.1","dependencies":["base >= 2.0","test-mod-b < 0.2.0",
            "! test-mod-c","~ test-mod-d"]}"#,
    );
    tmp.write("appdata/mods/test-broken_1.0.0/info.json", "{broken");
    tmp.write("appdata/mods/test-empty/readme.txt", "no info.json");
    tmp.write("appdata/mods/mod-list.json", r#"{"mods":[]}"#);
    let mods = tmp.path().join("appdata").join("mods");
    write_zip(
        &mods.join("test-mod-b_0.2.0.zip"),
        &[
            (
                "test-mod-b_0.2.0/info.json",
                r#"{"name":"test-mod-b","version":"0.2.0"}"#,
            ),
            ("test-mod-b_0.2.0/data.lua", "-- empty"),
        ],
    );
    write_zip(
        &mods.join("test-nested_1.0.0.zip"),
        &[("a/b/info.json", "{}")],
    );
    std::fs::write(mods.join("test-garbage_1.0.0.zip"), "not a zip").expect("write");
}

fn by_id<'a>(mods: &'a [Mod], id: &str) -> &'a Mod {
    mods.iter()
        .find(|found| found.id.id == id)
        .unwrap_or_else(|| panic!("{id} scanned"))
}

#[test]
fn scans_official_zipped_and_unpacked_mods_past_broken_ones() {
    let tmp = TempDir::new("factorio-scan");
    install(&tmp);
    let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("appdata")));
    let report = Factorio.scan_mods(&paths);

    let mut ids: Vec<&str> = report.mods.iter().map(|m| m.id.id.as_str()).collect();
    ids.sort();
    assert_eq!(ids, ["base", "space-age", "test-mod-a", "test-mod-b"]);

    let a = by_id(&report.mods, "test-mod-a");
    assert_eq!(a.name, "Test Mod A");
    assert_eq!(a.source, "local");
    assert_eq!(a.supported_versions, ["2.1"]);
    assert_eq!(a.incompatible_with, ["test-mod-c"]);
    let requires: Vec<(&str, Option<&str>)> = a
        .requires
        .iter()
        .map(|d| (d.id.as_str(), d.required_version.as_deref()))
        .collect();
    assert_eq!(requires, [("base", Some("2.0")), ("test-mod-b", None)]);
    assert_eq!(a.extra["unordered_requires"][0], "test-mod-d");

    let b = by_id(&report.mods, "test-mod-b");
    assert_eq!(b.extra["archive"], true);
    assert_eq!(b.requires[0].id, "base");
    assert_eq!(by_id(&report.mods, "base").source, "official");

    let failed: Vec<String> = report
        .issues
        .iter()
        .map(|issue| {
            let name = issue.path.file_name().expect("named").to_string_lossy();
            format!("{name}:{:?}", issue.kind)
        })
        .collect();
    assert_eq!(failed.len(), 4, "{failed:?}");
    for expected in [
        "test-broken_1.0.0:Failed",
        "test-empty:MissingManifest",
        "test-garbage_1.0.0.zip:Failed",
        "test-nested_1.0.0.zip:Failed",
    ] {
        assert!(
            failed.iter().any(|f| f == expected),
            "{expected} in {failed:?}"
        );
    }
    assert!(report.official.iter().any(|c| c.id == "base" && c.required));
}

#[test]
fn validation_reports_missing_and_incompatible_mods() {
    let tmp = TempDir::new("factorio-validate");
    install(&tmp);
    tmp.write(
        "appdata/mods/test-mod-c/info.json",
        r#"{"name":"test-mod-c","version":"1.0.0"}"#,
    );
    let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("appdata")));
    let mods = Factorio.scan_mods(&paths).mods;
    let active: Vec<Mod> = ["base", "test-mod-a", "test-mod-b", "test-mod-c"]
        .iter()
        .map(|id| by_id(&mods, id).clone())
        .collect();

    let mut issues = oxisort_core::validate(&active, &mods, Some("2.1.25"), false);
    issues.extend(Factorio.install_issues(&paths, &active));
    let kinds: Vec<(String, IssueKind, Vec<String>)> = issues
        .into_iter()
        .map(|issue| (issue.mod_id.id, issue.kind, issue.related))
        .collect();

    assert!(kinds.contains(&(
        "test-mod-a".into(),
        IssueKind::Incompatible,
        vec!["test-mod-c".into()]
    )));
    assert!(kinds.contains(&(
        "test-mod-a".into(),
        IssueKind::MissingDependency { installed: false },
        vec!["test-mod-d".into()]
    )));
    assert!(kinds.contains(&(
        "test-mod-a".into(),
        IssueKind::GameSpecific {
            code: "factorio_version_constraint".into()
        },
        vec!["test-mod-b < 0.2.0".into()]
    )));
}

#[test]
fn the_game_order_is_dependencies_then_names() {
    let tmp = TempDir::new("factorio-order");
    install(&tmp);
    tmp.write(
        "appdata/mods/mod-list.json",
        r#"{"mods":[{"name":"test-mod-a","enabled":true},{"name":"test-mod-b","enabled":true},
            {"name":"base","enabled":true}]}"#,
    );
    let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("appdata")));
    let mods = Factorio.scan_mods(&paths).mods;
    let ids = Factorio
        .read_active(&paths)
        .expect("readable")
        .expect("list");
    let active: Vec<Mod> = ids.iter().map(|id| by_id(&mods, id).clone()).collect();
    let order: Vec<String> = sort(&active, &Factorio.sort_rules())
        .expect("no cycles")
        .into_iter()
        .map(|id| id.id)
        .collect();
    assert_eq!(order, ["base", "test-mod-b", "test-mod-a"]);
}
