//! Scans synthetic user folders built by each test: posters kept in a
//! version folder, and the mods the user uploads to the Workshop.

use std::path::PathBuf;

use oxisort_adapter_kit::test_support::TempDir;
use oxisort_core::{IssueKind, Mod, ScanReport, validate};
use oxisort_zomboid::{paths_for_game, scan};

/// Where the fake Steam library keeps the Workshop items.
const WORKSHOP: &str = "lib/steamapps/workshop/content/108600";

/// The scan of a game in `<tmp>/lib` whose user folder is `<tmp>/Zomboid`, on 42.22.2.
fn scan_folders(tmp: &TempDir) -> ScanReport {
    tmp.write("Zomboid/version.txt", "42.22.2 test");
    let game = tmp.path().join("lib/steamapps/common/ProjectZomboid");
    scan(&paths_for_game(game, Some(tmp.path().join("Zomboid"))))
}

fn preview(mods: &[Mod], id: &str) -> Option<PathBuf> {
    let found = mods.iter().find(|found| found.id.id == id);
    found.and_then(|found| found.preview.clone())
}

#[test]
fn a_poster_named_in_common_is_looked_for_in_the_version_folder_first() {
    let tmp = TempDir::new("zomboid-poster");
    for id in ["TestInVersion", "TestInCommon", "TestInBoth"] {
        let info = format!("id={id}\nposter=poster.png");
        tmp.write(&format!("Zomboid/mods/{id}/common/mod.info"), &info);
        tmp.write(&format!("Zomboid/mods/{id}/42/media/readme.txt"), "test");
    }
    for poster in [
        "TestInVersion/42",
        "TestInCommon/common",
        "TestInBoth/42",
        "TestInBoth/common",
    ] {
        tmp.write(&format!("Zomboid/mods/{poster}/poster.png"), "png");
    }
    let mods = scan_folders(&tmp).mods;
    let poster = |dir: &str| Some(tmp.path().join("Zomboid/mods").join(dir).join("poster.png"));
    assert_eq!(preview(&mods, "TestInVersion"), poster("TestInVersion/42"));
    assert_eq!(
        preview(&mods, "TestInCommon"),
        poster("TestInCommon/common")
    );
    assert_eq!(preview(&mods, "TestInBoth"), poster("TestInBoth/42"));
}

#[test]
fn own_uploads_are_local_mods_used_before_a_subscribed_copy() {
    let tmp = TempDir::new("zomboid-uploads");
    let item = "Zomboid/Workshop/TestUpload";
    tmp.write(
        &format!("{item}/workshop.txt"),
        "version=1\ntitle=Test Upload",
    );
    tmp.write(
        &format!("{item}/Contents/mods/TestOwn/42/mod.info"),
        "id=TestOwn",
    );
    tmp.write(
        &format!("{item}/Contents/mods/TestOnlyOwn/mod.info"),
        "id=TestOnlyOwn",
    );
    tmp.write("Zomboid/Workshop/TestNotStarted/preview.png", "png");
    tmp.write(
        "Zomboid/Workshop/ModTemplate/Contents/mods/ModTemplate/mod.info",
        "name=Mod Template\nid=ModTemplate",
    );
    tmp.write(
        &format!("{WORKSHOP}/1000000001/mods/TestOwn/42/mod.info"),
        "id=TestOwn",
    );
    let report = scan_folders(&tmp);
    assert_eq!(report.issues, []);

    let own = tmp.path().join(item).join("Contents/mods");
    let found: Vec<(&str, &str, PathBuf)> = report
        .mods
        .iter()
        .map(|m| (m.id.id.as_str(), m.source.as_str(), m.path.clone()))
        .collect();
    let subscribed = tmp.path().join(WORKSHOP).join("1000000001/mods/TestOwn");
    assert_eq!(
        found,
        [
            ("TestOnlyOwn", "local", own.join("TestOnlyOwn")),
            ("TestOwn", "local", own.join("TestOwn")),
            ("TestOwn", "workshop", subscribed),
        ]
    );
    let duplicates: Vec<(String, usize)> = validate(&report.mods, &report.mods, None, false)
        .into_iter()
        .filter(|issue| issue.kind == IssueKind::Duplicate)
        .map(|issue| (issue.mod_id.id, issue.related.len()))
        .collect();
    assert_eq!(duplicates, [("TestOwn".to_string(), 2)]);
}
