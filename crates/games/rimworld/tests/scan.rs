//! Scans the fixture install in `tests/fixtures/steam-library`, which mirrors
//! a Steam library: official content, local mods (some broken on purpose)
//! and one Workshop mod.

use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, Mod, ScanReport};
use oxisort_rimworld::{RimWorld, paths_for_game};

fn fixture_game_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/steam-library/steamapps/common/RimWorld")
}

fn scan_fixture() -> ScanReport {
    let paths = paths_for_game(fixture_game_dir(), None);
    RimWorld.scan_mods(&paths)
}

fn find<'a>(report: &'a ScanReport, id: &str) -> &'a Mod {
    report
        .mods
        .iter()
        .find(|m| m.id.id == id)
        .unwrap_or_else(|| panic!("mod {id} not scanned"))
}

#[test]
fn scans_official_local_and_workshop_mods() {
    let report = scan_fixture();
    let mut ids: Vec<&str> = report.mods.iter().map(|m| m.id.id.as_str()).collect();
    ids.sort();
    assert_eq!(
        ids,
        [
            "ludeon.rimworld",
            "ludeon.rimworld.biotech",
            "test.mod.a",
            "test.mod.a",
            "test.mod.oddcase",
            "test.mod.workshop"
        ]
    );
}

#[test]
fn broken_mods_become_issues_without_stopping_the_scan() {
    let report = scan_fixture();
    let mut broken: Vec<String> = report
        .issues
        .iter()
        .filter_map(|issue| {
            issue.path.components().find_map(|c| {
                let name = c.as_os_str().to_string_lossy();
                ["broken-xml", "no-about", "no-package-id"]
                    .contains(&name.as_ref())
                    .then(|| name.into_owned())
            })
        })
        .collect();
    broken.sort();
    assert_eq!(broken, ["broken-xml", "no-about", "no-package-id"]);
}

#[test]
fn duplicate_ids_are_kept_with_the_local_copy_first() {
    let report = scan_fixture();
    let copies: Vec<&Mod> = report
        .mods
        .iter()
        .filter(|m| m.id.id == "test.mod.a")
        .collect();
    let sources: Vec<&str> = copies.iter().map(|m| m.source.as_str()).collect();
    assert_eq!(sources, ["local", "workshop"]);
}

#[test]
fn fills_mod_fields_and_applies_game_version() {
    let report = scan_fixture();
    let a = find(&report, "test.mod.a");
    assert_eq!(a.name, "Test Mod A");
    assert_eq!(a.source, "local");
    assert_eq!(
        a.requires,
        [oxisort_core::Dependency::required("test.mod.workshop")]
    );
    // Version.txt says 1.7, so loadAfterByVersion/v1.7 replaces loadAfter.
    assert_eq!(a.load_after, ["test.mod.workshop"]);
    assert_eq!(a.extra["package_id"], "Test.Mod.A");
}

#[test]
fn official_core_without_name_uses_folder_name() {
    let report = scan_fixture();
    let core = find(&report, "ludeon.rimworld");
    assert_eq!(core.name, "Core");
    assert_eq!(core.source, "official");
}

#[test]
fn official_expansions_are_flagged_but_not_the_base_game() {
    let report = scan_fixture();
    assert_eq!(find(&report, "ludeon.rimworld").extra["expansion"], false);
    assert_eq!(
        find(&report, "ludeon.rimworld.biotech").extra["expansion"],
        true
    );
    assert_eq!(find(&report, "test.mod.a").extra["expansion"], false);
}

#[test]
fn workshop_mod_gets_its_workshop_id() {
    let report = scan_fixture();
    let workshop = find(&report, "test.mod.workshop");
    assert_eq!(workshop.source, "workshop");
    assert_eq!(workshop.authors, ["Alice", "Bob"]);
    assert_eq!(workshop.extra["workshop_id"], "1000000001");
}

#[test]
fn reads_description_url_and_preview() {
    let report = scan_fixture();
    let a = find(&report, "test.mod.a");
    assert_eq!(
        a.description.as_deref(),
        Some(
            "<b>Test Mod A</b> adds fake things.
<color=#ff0000>Second</color> line."
        )
    );
    assert_eq!(a.summary.as_deref(), Some("Test Mod A adds fake things."));
    assert_eq!(a.url.as_deref(), Some("https://example.test/test-mod-a"));
    let preview = a.preview.as_deref().expect("preview found");
    assert!(preview.is_file());
    assert!(preview.ends_with("About/Preview.png"));
}

#[test]
fn mods_without_description_or_preview_leave_them_empty() {
    let report = scan_fixture();
    let workshop = find(&report, "test.mod.workshop");
    assert_eq!(workshop.description, None);
    assert_eq!(workshop.summary, None);
    assert_eq!(workshop.url, None);
    assert_eq!(workshop.preview, None);
}

#[test]
fn preview_is_found_ignoring_case() {
    let report = scan_fixture();
    let odd = find(&report, "test.mod.oddcase");
    assert!(odd.preview.as_deref().is_some_and(|path| path.is_file()));
}

#[test]
fn mods_with_assemblies_are_flagged_as_code() {
    let report = scan_fixture();
    assert_eq!(find(&report, "test.mod.workshop").extra["has_code"], true);
    assert_eq!(find(&report, "test.mod.a").extra["has_code"], false);
    assert_eq!(find(&report, "ludeon.rimworld").extra["has_code"], false);
}
