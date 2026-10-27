//! The base game and its expansions: which exist for the game and which are installed.

use oxisort_core::{GamePaths, Mod, OfficialContent};

use crate::modsconfig::{BASE_GAME_ID, EXPANSION_PREFIX};
use crate::paths::OFFICIAL_SOURCE;
use crate::rules::LOAD_FIRST;
use crate::scanner;

/// Every official content RimWorld has, flagging the installed ones.
/// Only the base game is required; an expansion matters once the list activates it.
pub(crate) fn content(mods: &[Mod]) -> Vec<OfficialContent> {
    LOAD_FIRST
        .iter()
        .filter(|id| **id == BASE_GAME_ID || id.starts_with(EXPANSION_PREFIX))
        .map(|id| OfficialContent {
            id: (*id).to_string(),
            required: *id == BASE_GAME_ID,
            installed: mods
                .iter()
                .any(|m| m.source == OFFICIAL_SOURCE && m.id.id == *id),
        })
        .collect()
}

/// Ids of the expansions found in the game's own content folder, sorted.
pub(crate) fn installed_expansions(paths: &GamePaths) -> Vec<String> {
    let official_only = GamePaths {
        mod_roots: paths
            .mod_roots
            .iter()
            .filter(|root| root.label == OFFICIAL_SOURCE)
            .cloned()
            .collect(),
        ..paths.clone()
    };
    let mut ids: Vec<String> = scanner::scan(&official_only, None)
        .mods
        .into_iter()
        .filter(|m| m.extra["expansion"] == true)
        .map(|m| m.id.id)
        .collect();
    ids.sort();
    ids
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths_for_game;
    use crate::test_support::TempDir;

    fn about(package_id: &str) -> String {
        format!(
            "<ModMetaData><name>{package_id}</name><packageId>{package_id}</packageId></ModMetaData>"
        )
    }

    fn install(tmp: &TempDir, folder: &str, package_id: &str) {
        tmp.write(
            &format!("Data/{folder}/About/About.xml"),
            &about(package_id),
        );
    }

    fn found(paths: &GamePaths) -> Vec<OfficialContent> {
        content(&scanner::scan(paths, None).mods)
    }

    fn entry<'a>(list: &'a [OfficialContent], id: &str) -> &'a OfficialContent {
        list.iter().find(|c| c.id == id).expect("listed")
    }

    #[test]
    fn lists_the_base_game_and_expansions_but_not_harmony() {
        let tmp = TempDir::new("official-list");
        let list = found(&paths_for_game(tmp.path().into(), None));
        assert_eq!(list.len(), 6);
        assert!(list.iter().all(|c| !c.installed));
        assert!(entry(&list, "ludeon.rimworld").required);
        assert!(!entry(&list, "ludeon.rimworld.royalty").required);
        assert!(list.iter().all(|c| c.id.starts_with("ludeon.rimworld")));
    }

    #[test]
    fn flags_only_content_found_in_the_official_folder() {
        let tmp = TempDir::new("official-installed");
        install(&tmp, "Core", "Ludeon.RimWorld");
        install(&tmp, "Royalty", "Ludeon.RimWorld.Royalty");
        // A local mod can't stand in for official content.
        tmp.write(
            "Mods/Fake/About/About.xml",
            &about("ludeon.rimworld.biotech"),
        );
        let list = found(&paths_for_game(tmp.path().into(), None));
        assert!(entry(&list, "ludeon.rimworld").installed);
        assert!(entry(&list, "ludeon.rimworld.royalty").installed);
        assert!(!entry(&list, "ludeon.rimworld.biotech").installed);
    }

    #[test]
    fn installed_expansions_leave_out_the_base_game_and_local_mods() {
        let tmp = TempDir::new("official-expansions");
        install(&tmp, "Core", "Ludeon.RimWorld");
        install(&tmp, "Royalty", "Ludeon.RimWorld.Royalty");
        install(&tmp, "Biotech", "Ludeon.RimWorld.Biotech");
        tmp.write(
            "Mods/Fake/About/About.xml",
            &about("ludeon.rimworld.ideology"),
        );
        let paths = paths_for_game(tmp.path().into(), None);
        assert_eq!(
            installed_expansions(&paths),
            ["ludeon.rimworld.biotech", "ludeon.rimworld.royalty"]
        );
    }
}
