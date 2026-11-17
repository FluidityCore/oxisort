//! Installed Workshop items and when Steam last updated each of them.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, Mod, RemoteVersion};

use crate::paths::STEAM_APP_ID;

/// The scanned Workshop mods Steam knows an update time for.
pub(crate) fn remote_versions(
    paths: &GamePaths,
    mods: &[Mod],
) -> Result<Vec<RemoteVersion>, AdapterError> {
    oxisort_adapter_kit::workshop::remote_versions(paths, mods, STEAM_APP_ID)
}

/// Each mod folder an item holds under `mods/`, linked by its own name so the
/// game finds it in `~/Zomboid/mods`. Empty when the item has no mods.
pub(crate) fn item_links(item_dir: &Path) -> Vec<(PathBuf, String)> {
    let Ok(entries) = fs::read_dir(item_dir.join("mods")) else {
        return Vec::new();
    };
    let mut links: Vec<(PathBuf, String)> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| {
            (
                entry.path(),
                entry.file_name().to_string_lossy().into_owned(),
            )
        })
        .collect();
    links.sort();
    links
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;
    use crate::{paths_for_game, scan};

    const ACF: &str = r#""AppWorkshop"
{
	"WorkshopItemsInstalled"
	{
		"111"
		{
			"timeupdated"		"1700000000"
		}
	}
}"#;

    /// Item 111 with two mods, item 222 missing from the `.acf`, and a local mod.
    fn library(name: &str) -> (TempDir, GamePaths) {
        let dir = TempDir::new(name);
        let content = "steamapps/workshop/content/108600";
        dir.write(&format!("{content}/111/mods/TestA/mod.info"), "id=TestA");
        dir.write(&format!("{content}/111/mods/TestB/mod.info"), "id=TestB");
        dir.write(&format!("{content}/222/mods/TestC/mod.info"), "id=TestC");
        dir.write("Zomboid/mods/TestLocal/mod.info", "id=TestLocal");
        let game = dir.path().join("steamapps/common/ProjectZomboid");
        let paths = paths_for_game(game, Some(dir.path().join("Zomboid")));
        (dir, paths)
    }

    #[test]
    fn every_mod_of_an_item_gets_its_update_time() {
        let (dir, paths) = library("workshop-versions");
        dir.write("steamapps/workshop/appworkshop_108600.acf", ACF);
        let mut found = remote_versions(&paths, &scan(&paths).mods).expect("readable acf");
        found.sort_by(|a, b| a.mod_id.cmp(&b.mod_id));
        let version = |mod_id: &str| RemoteVersion {
            mod_id: mod_id.into(),
            remote_id: "111".into(),
            local_updated: 1_700_000_000,
        };
        assert_eq!(found, [version("TestA"), version("TestB")]);
    }

    #[test]
    fn no_acf_is_no_versions_and_a_broken_one_is_an_error() {
        let (dir, paths) = library("workshop-acf");
        assert_eq!(remote_versions(&paths, &[]).expect("no acf yet"), []);
        dir.write(
            "steamapps/workshop/appworkshop_108600.acf",
            "\"AppWorkshop\" {",
        );
        let mods = scan(&paths).mods;
        assert!(matches!(
            remote_versions(&paths, &mods),
            Err(AdapterError::Malformed { .. })
        ));
    }
}
