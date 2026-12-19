//! Scans the fixtures: `steam-library` mirrors a Steam library (the game and
//! two Workshop items, one with two mods and one with none), and
//! `user/Zomboid` mirrors the user folder (B41, dual B41/B42 and broken mods).

use std::path::{Path, PathBuf};

use oxisort_core::{Dependency, Mod, ScanIssueKind, ScanReport};
use oxisort_zomboid::{game_version, paths_for_game, scan};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn user_dir() -> PathBuf {
    fixtures().join("user/Zomboid")
}

fn scan_fixture() -> ScanReport {
    let game = fixtures().join("steam-library/steamapps/common/ProjectZomboid");
    scan(&paths_for_game(game, Some(user_dir())))
}

fn find<'a>(report: &'a ScanReport, id: &str) -> &'a Mod {
    report
        .mods
        .iter()
        .find(|m| m.id.id == id)
        .unwrap_or_else(|| panic!("mod {id} not scanned"))
}

#[test]
fn scans_local_and_workshop_mods() {
    let report = scan_fixture();
    let mut ids: Vec<&str> = report.mods.iter().map(|m| m.id.id.as_str()).collect();
    ids.sort();
    assert_eq!(
        ids,
        [
            "TestB41",
            "TestDual",
            "TestNeedsOld",
            "TestNew",
            "TestWsA",
            "TestWsB"
        ]
    );
    assert!(report.official.is_empty());

    let b41 = find(&report, "TestB41");
    assert_eq!(b41.source, "local");
    assert_eq!(b41.version.as_deref(), Some("1.0"));
    assert_eq!(b41.authors, ["Tester"]);
    assert_eq!(b41.summary.as_deref(), Some("A fake mod for tests."));
    assert_eq!(b41.extra["builds"], serde_json::json!(["41"]));
    assert_eq!(b41.extra["maps"], serde_json::json!(["TestB41Map"]));
    assert_eq!(b41.supported_versions, ["41"]);
}

#[test]
fn a_workshop_item_can_hold_two_mods() {
    let report = scan_fixture();
    for id in ["TestWsA", "TestWsB"] {
        let found = find(&report, id);
        assert_eq!(found.source, "workshop");
        assert_eq!(found.extra["workshop_id"], "1000000001");
    }
    let ws_a = find(&report, "TestWsA");
    assert!(
        ws_a.preview
            .as_ref()
            .is_some_and(|p| p.ends_with("poster.png"))
    );
    assert_eq!(find(&report, "TestWsB").extra["version_min"], "42.0.0");
}

#[test]
fn uses_the_version_folder_for_the_installed_build() {
    let report = scan_fixture();
    let dual = find(&report, "TestDual");
    assert_eq!(dual.name, "Test Dual");
    assert_eq!(dual.extra["version_dir"], "42");
    assert_eq!(
        dual.extra["builds"],
        serde_json::json!(["41", "42", "42.30"])
    );
    assert_eq!(dual.extra["maps"], serde_json::json!(["TestDualMap"]));
    assert_eq!(dual.supported_versions, ["41", "42"]);
    assert_eq!(
        dual.requires,
        [
            Dependency::required("TestB41"),
            Dependency::required("TestWsA")
        ]
    );
    assert_eq!(dual.load_after, ["TestB41"]);
    assert_eq!(dual.load_before, ["TestWsB"]);
    assert_eq!(dual.incompatible_with, ["TestBad"]);
}

#[test]
fn an_old_id_from_renamed_from_id_points_at_the_renamed_mod() {
    let report = scan_fixture();
    let needs_old = find(&report, "TestNeedsOld");
    // TestB41 is also an old id of TestNew, but a mod with that id is
    // installed, and the game keeps it.
    assert_eq!(
        needs_old.requires,
        [
            Dependency::required("TestNew"),
            Dependency::required("TestB41")
        ]
    );
    assert_eq!(needs_old.load_after, ["TestNew"]);
    assert_eq!(needs_old.load_before, ["TestNew"]);
    assert_eq!(needs_old.incompatible_with, ["TestNew"]);
}

#[test]
fn broken_mods_become_issues() {
    let report = scan_fixture();
    let mut issues: Vec<(String, ScanIssueKind)> = report
        .issues
        .iter()
        .map(|issue| {
            let name = issue.path.iter().rev().find(|part| *part != "mod.info");
            let name = name.map(|n| n.to_string_lossy().into_owned());
            (name.unwrap_or_default(), issue.kind)
        })
        .collect();
    issues.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        issues,
        [
            ("1000000002".into(), ScanIssueKind::MissingManifest),
            ("Broken".into(), ScanIssueKind::MissingManifest),
            ("NoId".into(), ScanIssueKind::Failed),
        ]
    );
}

#[test]
fn reads_the_fixture_game_version() {
    assert_eq!(game_version(&user_dir()).as_deref(), Some("42.21.0"));
}
