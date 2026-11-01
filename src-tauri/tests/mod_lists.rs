//! Mod list files: export, re-import, missing mods and unreadable files.

use std::path::PathBuf;

use oxisort_lib::mod_lists::{self, ImportedList};
use oxisort_rimworld::RimWorld;

fn temp_file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxisort-lists-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create dir");
    dir.join("modlist.xml")
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| id.to_string()).collect()
}

#[test]
fn an_exported_list_imports_back_and_reports_missing_mods() {
    let path = temp_file("round-trip");
    let exported = ids(&["ludeon.rimworld", "test.mod.gone", "test.mod.a"]);
    mod_lists::export(&path, &RimWorld, &exported, Some("1.7")).expect("export");

    let imported = mod_lists::import(&path, &RimWorld, |id| id != "test.mod.gone").expect("import");
    assert_eq!(
        imported,
        ImportedList {
            active: ids(&["ludeon.rimworld", "test.mod.a"]),
            missing: ids(&["test.mod.gone"]),
            copy_ids: exported.clone(),
        }
    );
    let _ = std::fs::remove_dir_all(path.parent().expect("parent"));
}

#[test]
fn a_file_without_a_mod_list_is_an_error() {
    let path = temp_file("not-a-list");
    std::fs::write(&path, "<ModMetaData><name>x</name></ModMetaData>").expect("write");
    assert!(mod_lists::import(&path, &RimWorld, |_| true).is_err());
    assert!(mod_lists::import(&path.with_file_name("missing.xml"), &RimWorld, |_| true).is_err());
    let _ = std::fs::remove_dir_all(path.parent().expect("parent"));
}

#[test]
fn imported_copy_selectors_are_normalized_before_checking_installed_mods() {
    let path = temp_file("copy-selector");
    std::fs::write(&path, "<ModsConfigData><activeMods><li>Test.Mod.A_STEAM</li><li>test.mod.a</li></activeMods></ModsConfigData>").unwrap();
    let imported = mod_lists::import(&path, &RimWorld, |id| id == "test.mod.a").unwrap();
    assert_eq!(imported.active, ["test.mod.a"]);
    assert!(imported.missing.is_empty());
    assert_eq!(imported.copy_ids[0], "test.mod.a_steam");
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}
