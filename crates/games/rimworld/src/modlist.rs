//! Mod list files shared between players: copies of ModsConfig.xml (what
//! RimSort exports), the game's own saved lists (`.rml`) and savegames (`.rws`).
//!
//! Accepted formats adapted from RimSort app/services/mod_list_parser.py (GPL-3.0).

use std::collections::HashSet;

use roxmltree::{Document, Node};

use crate::modsconfig::list_ids;

/// Where each format keeps its ids, as child element names under the root.
const ID_LISTS: [&[&str]; 3] = [
    // ModsConfig.xml: <ModsConfigData><activeMods>
    &["activeMods"],
    // .rml: <savedModList><modList><ids>
    &["modList", "ids"],
    // .rws: <savegame><meta><modIds>
    &["meta", "modIds"],
];

/// Mod ids in load order, lowercased and without repeats.
pub fn parse(xml: &str) -> Result<Vec<String>, String> {
    let doc = Document::parse(xml.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let list = ID_LISTS
        .iter()
        .find_map(|path| descend(doc.root_element(), path))
        .ok_or("no mod list found in this file")?;
    let mut ids = list_ids(list);
    let mut seen = HashSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    Ok(ids)
}

fn descend<'a, 'i>(node: Node<'a, 'i>, path: &[&str]) -> Option<Node<'a, 'i>> {
    path.iter().try_fold(node, |parent, name| {
        parent
            .children()
            .find(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case(name))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_mods_config_copy() {
        let xml = "<ModsConfigData><activeMods><li>Ludeon.RimWorld</li><li>a.b</li></activeMods></ModsConfigData>";
        assert_eq!(parse(xml).expect("valid"), ["ludeon.rimworld", "a.b"]);
    }

    #[test]
    fn reads_a_saved_mod_list_and_a_savegame() {
        let rml = "<savedModList><meta><gameVersion>1.7</gameVersion></meta><modList><ids><li>ludeon.rimworld</li></ids><names><li>Core</li></names></modList></savedModList>";
        let rws = "<savegame><meta><modIds><li>ludeon.rimworld</li><li>a.b</li></modIds></meta><game/></savegame>";
        assert_eq!(parse(rml).expect("valid"), ["ludeon.rimworld"]);
        assert_eq!(parse(rws).expect("valid"), ["ludeon.rimworld", "a.b"]);
    }

    #[test]
    fn drops_repeated_ids_and_rejects_other_files() {
        let xml =
            "<ModsConfigData><activeMods><li>a.b</li><li>A.B</li></activeMods></ModsConfigData>";
        assert_eq!(parse(xml).expect("valid"), ["a.b"]);
        assert!(parse("<ModMetaData><name>x</name></ModMetaData>").is_err());
        assert!(parse("not xml").is_err());
    }
}
