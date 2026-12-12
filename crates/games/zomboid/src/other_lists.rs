//! The mod lists Project Zomboid keeps besides the main menu's: each saved
//! game's `Saves/<mode>/<save>/mods.txt` (the `default.txt` format) and each
//! server's `Server/<name>.ini`:
//!
//! ```text
//! Mods=ModA;ModB
//! WorkshopItems=111;222
//! Map=SomeModMap;Muldraugh, KY
//! ```
//!
//! Writing changes only the mod entries: the `mods` block of a `mods.txt`, or
//! the `Mods=`, `WorkshopItems=` and `Map=` lines of an `.ini`.

use std::fs;
use std::path::Path;

use oxisort_core::{AdapterError, Mod};

use crate::default_txt;
use crate::files::{io_error, malformed, write_with_backup};

const MODS_KEY: &str = "Mods=";
const WORKSHOP_KEY: &str = "WorkshopItems=";
const MAP_KEY: &str = "Map=";
/// The game's own map: last in `Map=`, and what the game loads without that line.
const VANILLA_MAP: &str = "Muldraugh, KY";

/// Mod ids in load order from a `default.txt`, a save's `mods.txt` or a server `.ini`.
pub(crate) fn parse(text: &str) -> Result<Vec<String>, String> {
    default_txt::parse(text).or_else(|_| {
        ini_value(text, MODS_KEY)
            .map(split_ids)
            .ok_or_else(|| "neither a `mods { }` block nor a `Mods=` line".to_string())
    })
}

/// Writes `ids` into the save or server list at `path`; `mods` gives the
/// Workshop items and maps a server must load. A file that is neither is left
/// untouched. Returns the server maps it kept that no installed mod provides.
pub(crate) fn write_into(
    path: &Path,
    ids: &[String],
    mods: &[Mod],
) -> Result<Vec<String>, AdapterError> {
    // The main menu's list goes through Save, which keeps its history and backups in step.
    if path
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("default.txt"))
    {
        return Err(malformed(
            path,
            "this is the main mod list: use Save instead".into(),
        ));
    }
    let text = fs::read_to_string(path).map_err(|e| io_error(path, e))?;
    let (updated, unknown) = if default_txt::parse(&text).is_ok() {
        (default_txt::replace(&text, ids), Vec::new())
    } else if ini_value(&text, MODS_KEY).is_some() {
        update_server(&text, ids, mods)
    } else {
        return Err(malformed(
            path,
            "not a saved game or server mod list".into(),
        ));
    };
    write_with_backup(path, &updated)?;
    Ok(unknown)
}

/// A server `.ini`'s `text` with its mods, Workshop items and maps set for
/// `ids`, and the maps it kept that no installed mod provides.
fn update_server(text: &str, ids: &[String], mods: &[Mod]) -> (String, Vec<String>) {
    let items = ini_value(text, WORKSHOP_KEY)
        .map(split_ids)
        .unwrap_or_default();
    let maps = ini_value(text, MAP_KEY)
        .map(split_ids)
        .unwrap_or_else(|| vec![VANILLA_MAP.to_string()]);
    let (maps, unknown) = server_maps(ids, mods, &maps);
    let values = [
        (MODS_KEY, ids.join(";")),
        (WORKSHOP_KEY, workshop_items(ids, mods, &items).join(";")),
        (MAP_KEY, maps.join(";")),
    ];
    (replace_ini(text, &values), unknown)
}

fn ini_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| line.strip_prefix(key))
}

fn split_ids(value: &str) -> Vec<String> {
    value
        .split(';')
        .map(|id| id.trim().trim_start_matches('\\').trim())
        .filter(|id| !id.is_empty())
        .map(String::from)
        .collect()
}

/// The Workshop item of each active mod, once each, in load order, then the
/// server's `existing` items that no installed mod comes from (a map, a mod
/// downloaded elsewhere): Oxisort can't tell what they hold, so they stay.
fn workshop_items(ids: &[String], mods: &[Mod], existing: &[String]) -> Vec<String> {
    let item_of = |found: &Mod| found.extra["workshop_id"].as_str().map(String::from);
    let mut items: Vec<String> = Vec::new();
    for id in ids {
        let item = mods
            .iter()
            .find(|found| found.id.id == *id)
            .and_then(item_of);
        if let Some(item) = item.filter(|item| !items.contains(item)) {
            items.push(item);
        }
    }
    let installed: Vec<String> = mods.iter().filter_map(item_of).collect();
    for item in existing {
        if !installed.contains(item) && !items.contains(item) {
            items.push(item.clone());
        }
    }
    items
}

/// The server's maps for the active mods (`ids`), and those of `existing` no
/// installed mod provides. Maps of installed mods that aren't active go; the
/// rest stay in their order, and the active mods' new maps, in load order,
/// go before the game's own map (last without it). Unknown maps stay too:
/// Oxisort can't tell where they come from.
fn server_maps(ids: &[String], mods: &[Mod], existing: &[String]) -> (Vec<String>, Vec<String>) {
    let active: Vec<&Mod> = ids
        .iter()
        .filter_map(|id| mods.iter().find(|found| found.id.id == *id))
        .collect();
    let active_maps = maps_of(&active);
    let known = maps_of(&mods.iter().collect::<Vec<_>>());
    let mut maps: Vec<String> = existing
        .iter()
        .filter(|map| active_maps.contains(map) || !known.contains(map))
        .cloned()
        .collect();
    let unknown = maps
        .iter()
        .filter(|map| !known.contains(map) && *map != VANILLA_MAP)
        .cloned()
        .collect();
    let at = maps
        .iter()
        .position(|map| map == VANILLA_MAP)
        .unwrap_or(maps.len());
    let new: Vec<String> = active_maps
        .into_iter()
        .filter(|map| !maps.contains(map))
        .collect();
    maps.splice(at..at, new);
    (maps, unknown)
}

/// The maps `mods` ship, once each, in their order. The game's own map is
/// never a mod's, even when a mod ships a folder with its name.
fn maps_of(mods: &[&Mod]) -> Vec<String> {
    let mut maps: Vec<String> = Vec::new();
    let names = mods
        .iter()
        .filter_map(|found| found.extra["maps"].as_array())
        .flatten()
        .filter_map(|map| map.as_str());
    for name in names {
        if name != VANILLA_MAP && !maps.iter().any(|map| map == name) {
            maps.push(name.to_string());
        }
    }
    maps
}

/// `text` with the value of each `(key, value)` replaced, and the keys it
/// lacks added at the end; every other line, and each line's ending, stays as
/// it was.
fn replace_ini(text: &str, values: &[(&str, String)]) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut found = vec![false; values.len()];
    let mut lines: Vec<String> = text
        .split_inclusive('\n')
        .map(|line| {
            let ending = &line[line.trim_end_matches(['\r', '\n']).len()..];
            match values.iter().position(|(key, _)| line.starts_with(key)) {
                Some(index) => {
                    found[index] = true;
                    format!("{}{}{ending}", values[index].0, values[index].1)
                }
                None => line.to_string(),
            }
        })
        .collect();
    for ((key, value), _) in values.iter().zip(found).filter(|(_, found)| !found) {
        if lines.last().is_some_and(|line| !line.ends_with('\n')) {
            lines.push(newline.to_string());
        }
        lines.push(format!("{key}{value}{newline}"));
    }
    lines.concat()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;
    use oxisort_core::{GameId, ModId};
    use serde_json::json;

    const INI: &str = "# Test server\r\nPublic=false\r\nMods=TestOld;\\TestOther\r\nMap=Muldraugh, KY\r\nWorkshopItems=999\r\nPVP=true\r\n";

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    fn test_mod(id: &str, workshop_id: Option<&str>) -> Mod {
        Mod {
            id: ModId::new(GameId::new("zomboid"), id),
            name: id.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: id.into(),
            source: "workshop".into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: json!({ "workshop_id": workshop_id }),
        }
    }

    #[test]
    fn reads_server_and_save_lists() {
        assert_eq!(parse(INI), Ok(ids(&["TestOld", "TestOther"])));
        let save = "VERSION = 1,\n\nmods\n{\n    mod = TestA,\n}\n";
        assert_eq!(parse(save), Ok(ids(&["TestA"])));
        assert!(parse("Public=false\n").is_err());
    }

    #[test]
    fn rewriting_a_server_keeps_every_other_key_and_its_order() {
        let mods = [
            test_mod("TestA", Some("111")),
            test_mod("TestB", Some("111")),
            test_mod("TestC", Some("222")),
            test_mod("TestLocal", None),
        ];
        let active = ids(&["TestC", "TestA", "TestB", "TestLocal"]);
        let values = [
            (MODS_KEY, active.join(";")),
            (WORKSHOP_KEY, workshop_items(&active, &mods, &[]).join(";")),
        ];
        assert_eq!(
            replace_ini(INI, &values),
            "# Test server\r\nPublic=false\r\nMods=TestC;TestA;TestB;TestLocal\r\nMap=Muldraugh, KY\r\nWorkshopItems=222;111\r\nPVP=true\r\n"
        );
        assert_eq!(
            replace_ini(
                "Mods=X",
                &[(MODS_KEY, "TestA".into()), (WORKSHOP_KEY, "".into())]
            ),
            "Mods=TestA\nWorkshopItems=\n"
        );
    }

    fn map_mod(id: &str, maps: &[&str]) -> Mod {
        Mod {
            extra: json!({ "workshop_id": null, "maps": maps }),
            ..test_mod(id, None)
        }
    }

    #[test]
    fn server_maps_follow_the_active_map_mods() {
        let mods = [
            map_mod("TestNew", &["TestNewB", "TestNewA"]),
            map_mod("TestKept", &["TestKeptMap"]),
            map_mod("TestOff", &["TestOffMap", "TestSharedMap"]),
            map_mod("TestShared", &["TestSharedMap"]),
            map_mod("TestVanilla", &[VANILLA_MAP]),
            test_mod("TestPlain", Some("111")),
        ];
        let active = ids(&[
            "TestPlain",
            "TestNew",
            "TestKept",
            "TestShared",
            "TestVanilla",
        ]);
        let existing = ids(&[
            "TestOffMap",
            "TestKeptMap",
            "TestUnknown",
            "TestSharedMap",
            VANILLA_MAP,
        ]);
        let expected = ids(&[
            "TestKeptMap",
            "TestUnknown",
            "TestSharedMap",
            "TestNewB",
            "TestNewA",
            VANILLA_MAP,
        ]);
        assert_eq!(
            server_maps(&active, &mods, &existing),
            (expected, ids(&["TestUnknown"]))
        );
    }

    #[test]
    fn without_the_vanilla_map_new_maps_go_last() {
        let mods = [map_mod("TestNew", &["TestNewMap"])];
        assert_eq!(
            server_maps(&ids(&["TestNew"]), &mods, &ids(&["TestStandalone"])),
            (
                ids(&["TestStandalone", "TestNewMap"]),
                ids(&["TestStandalone"])
            )
        );
    }

    #[test]
    fn a_server_gets_the_maps_of_its_active_mods() {
        let mods = [map_mod("TestMap", &["TestMapA"])];
        let ini = "Mods=TestOld\r\nMap=TestGone;Muldraugh, KY\r\nWorkshopItems=\r\n";
        assert_eq!(
            update_server(ini, &ids(&["TestMap"]), &mods),
            (
                "Mods=TestMap\r\nMap=TestGone;TestMapA;Muldraugh, KY\r\nWorkshopItems=\r\n".into(),
                ids(&["TestGone"])
            )
        );
        // Without a `Map=` line the game loads its own map; the mods' go before it.
        assert_eq!(
            update_server("Mods=X", &ids(&["TestMap"]), &mods).0,
            "Mods=TestMap\nWorkshopItems=\nMap=TestMapA;Muldraugh, KY\n"
        );
    }

    #[test]
    fn unknown_server_items_stay_and_inactive_installed_ones_go() {
        let mods = [
            test_mod("TestA", Some("111")),
            test_mod("TestOff", Some("333")),
        ];
        let existing = ids(&["333", "999", "111"]);
        assert_eq!(
            workshop_items(&ids(&["TestA"]), &mods, &existing),
            ids(&["111", "999"])
        );
    }

    #[test]
    fn write_into_backs_up_and_refuses_unknown_files() {
        let tmp = TempDir::new("other-lists");
        tmp.write("Server/test.ini", INI);
        tmp.write(
            "Saves/Sandbox/Test/mods.txt",
            "VERSION = 1,\n\nmods\n{\n}\n\nmaps\n{\n}\n",
        );
        tmp.write("notes.txt", "hello");
        let mods = [test_mod("TestA", Some("111"))];

        let server = tmp.path().join("Server/test.ini");
        let unknown = write_into(&server, &ids(&["TestA"]), &mods).expect("server list");
        assert!(unknown.is_empty());
        let text = fs::read_to_string(&server).expect("written");
        assert!(text.contains("Mods=TestA\r\n") && text.contains("WorkshopItems=111;999\r\n"));
        let backups = fs::read_dir(tmp.path().join("Server"))
            .expect("folder")
            .count();
        assert_eq!(backups, 2);

        let save = tmp.path().join("Saves/Sandbox/Test/mods.txt");
        write_into(&save, &ids(&["TestA"]), &mods).expect("save list");
        assert_eq!(
            parse(&fs::read_to_string(&save).expect("written")),
            Ok(ids(&["TestA"]))
        );

        let notes = tmp.path().join("notes.txt");
        assert!(matches!(
            write_into(&notes, &ids(&["TestA"]), &mods),
            Err(AdapterError::Malformed { .. })
        ));
        assert_eq!(fs::read_to_string(&notes).expect("untouched"), "hello");

        tmp.write(
            "mods/default.txt",
            "VERSION = 1,

mods
{
}
",
        );
        let main_list = tmp.path().join("mods/default.txt");
        assert!(matches!(
            write_into(&main_list, &ids(&["TestA"]), &mods),
            Err(AdapterError::Malformed { .. })
        ));
    }
}
