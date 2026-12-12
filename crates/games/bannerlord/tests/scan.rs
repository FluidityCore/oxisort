//! Scans the fixture install in `tests/fixtures/steam-library`, which mirrors
//! a Steam library: official modules, local modules (some broken on purpose),
//! a multiplayer-only module, Workshop modules and one module installed both
//! locally and from the Workshop.

use std::path::{Path, PathBuf};

use oxisort_bannerlord::{game_version, paths_for_game, scan};
use oxisort_core::{Dependency, Mod, OfficialContent, ScanIssueKind, ScanReport};

fn fixture_game_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/steam-library/steamapps/common/Mount & Blade II Bannerlord")
}

fn scan_fixture() -> ScanReport {
    scan(&paths_for_game(fixture_game_dir(), None))
}

fn find<'a>(report: &'a ScanReport, id: &str) -> &'a Mod {
    report
        .mods
        .iter()
        .find(|m| m.id.id == id)
        .unwrap_or_else(|| panic!("module {id} not scanned"))
}

#[test]
fn scans_official_local_and_workshop_modules() {
    let report = scan_fixture();
    let mut ids: Vec<&str> = report.mods.iter().map(|m| m.id.id.as_str()).collect();
    ids.sort();
    assert_eq!(
        ids,
        [
            "Bannerlord.Harmony",
            "Native",
            "SandBoxCore",
            "test.dup",
            "test.dup",
            "test.lib",
            "test.mod.a",
            "test.workshop"
        ]
    );

    let native = find(&report, "Native");
    assert_eq!(native.source, "official");
    assert_eq!(native.extra["official"], true);
    assert_eq!(native.version.as_deref(), Some("v1.4.8"));
    assert_eq!(find(&report, "test.mod.a").source, "local");

    let workshop = find(&report, "test.workshop");
    assert_eq!(workshop.source, "workshop");
    assert_eq!(workshop.extra["workshop_id"], "1234567890");
    assert_eq!(workshop.extra["official"], false);
}

#[test]
fn a_module_installed_twice_keeps_both_copies() {
    let report = scan_fixture();
    let mut sources: Vec<&str> = report
        .mods
        .iter()
        .filter(|m| m.id.id == "test.dup")
        .map(|m| m.source.as_str())
        .collect();
    sources.sort();
    assert_eq!(sources, ["local", "workshop"]);
}

#[test]
fn reads_relations() {
    let report = scan_fixture();
    let mod_a = find(&report, "test.mod.a");
    assert_eq!(
        mod_a.requires,
        [
            Dependency::required("test.lib"),
            Dependency::required("Native"),
            Dependency {
                id: "test.optional".into(),
                optional: true,
                required_version: None,
            },
        ]
    );

    let sandbox = find(&report, "SandBoxCore");
    assert_eq!(
        sandbox.requires[0].required_version.as_deref(),
        Some("v1.4.8")
    );

    // Libraries load before Native without requiring it.
    let harmony = find(&report, "Bannerlord.Harmony");
    assert!(harmony.requires.is_empty());
    assert_eq!(harmony.load_before, ["Native"]);
    assert_eq!(find(&report, "test.lib").load_before, ["Native"]);
}

#[test]
fn broken_modules_are_issues_and_multiplayer_is_left_out() {
    let report = scan_fixture();
    let mut broken: Vec<(String, ScanIssueKind)> = report
        .issues
        .iter()
        .map(|issue| {
            let folder = if issue.path.ends_with("SubModule.xml") {
                issue.path.parent().unwrap_or(&issue.path)
            } else {
                &issue.path
            };
            let name = folder.file_name().unwrap_or_default().to_string_lossy();
            (name.into_owned(), issue.kind)
        })
        .collect();
    broken.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        broken,
        [
            ("Broken".to_string(), ScanIssueKind::Failed),
            ("NoId".to_string(), ScanIssueKind::Failed),
            ("NoSubModule".to_string(), ScanIssueKind::MissingManifest),
        ]
    );
    assert!(report.mods.iter().all(|m| m.id.id != "Multiplayer"));
}

#[test]
fn lists_official_modules_with_native_required() {
    let official = scan_fixture().official;
    let entry = |id: &str, required: bool| OfficialContent {
        id: id.into(),
        required,
        installed: true,
    };
    assert_eq!(
        official,
        [entry("Native", true), entry("SandBoxCore", false)]
    );
}

#[test]
fn reports_native_as_missing_when_absent() {
    let report = scan(&paths_for_game(PathBuf::from("no-such-game"), None));
    assert_eq!(
        report.official,
        [OfficialContent {
            id: "Native".into(),
            required: true,
            installed: false,
        }]
    );
}

#[test]
fn reads_the_installed_version() {
    assert_eq!(game_version(&fixture_game_dir()).as_deref(), Some("v1.4.8"));
}
