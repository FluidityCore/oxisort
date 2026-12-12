//! Scans synthetic user folders built by each test: posters kept in a
//! version folder, and the mods the user uploads to the Workshop.

use std::path::PathBuf;

use oxisort_adapter_kit::test_support::TempDir;
use oxisort_core::Mod;
use oxisort_zomboid::{paths_for_game, scan};

/// The mods of a game whose user folder is `<tmp>/Zomboid`, on 42.22.2.
fn scan_user_folder(tmp: &TempDir) -> Vec<Mod> {
    tmp.write("Zomboid/version.txt", "42.22.2 test");
    let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("Zomboid")));
    scan(&paths).mods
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
    let mods = scan_user_folder(&tmp);
    let poster = |dir: &str| Some(tmp.path().join("Zomboid/mods").join(dir).join("poster.png"));
    assert_eq!(preview(&mods, "TestInVersion"), poster("TestInVersion/42"));
    assert_eq!(
        preview(&mods, "TestInCommon"),
        poster("TestInCommon/common")
    );
    assert_eq!(preview(&mods, "TestInBoth"), poster("TestInBoth/42"));
}
