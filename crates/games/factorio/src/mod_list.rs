//! The active list, `<write data>/mods/mod-list.json`:
//! `{"mods":[{"name":"base","enabled":true}, ...]}`. It names every mod the
//! game has seen, enabled or not; its order doesn't matter, since the game
//! decides the load order.

use std::fs;
use std::path::PathBuf;

use oxisort_adapter_kit::files::{io_error, malformed, write_with_backup};
use oxisort_core::{AdapterError, GamePaths};
use serde_json::{Map, Value, json};

use crate::load_order::by_name;
use crate::scanner::BASE;

const FILE_NAME: &str = "mod-list.json";

/// The enabled mods in the order the game loads unrelated mods (by name), or
/// `None` if the game hasn't written the list yet.
pub fn read(paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
    let Some(path) = list_path(paths) else {
        return Ok(None);
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error(&path, error)),
    };
    let ids = parse(&text).map_err(|message| malformed(&path, message))?;
    Ok(Some(by_name(ids)))
}

/// Enables exactly `ids`, keeping every other entry (also of mods that
/// aren't installed) as disabled. `base` stays enabled.
pub fn write(paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
    let path = list_path(paths).ok_or_else(|| {
        AdapterError::GameNotFound("Factorio's user data folder is unknown".into())
    })?;
    let current = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(io_error(&path, error)),
    };
    let text = update(current.as_deref(), ids).map_err(|message| malformed(&path, message))?;
    write_with_backup(&path, &text)
}

fn list_path(paths: &GamePaths) -> Option<PathBuf> {
    Some(paths.config_dir.as_deref()?.join("mods").join(FILE_NAME))
}

/// Enabled mod names, in the file's order.
pub fn parse(text: &str) -> Result<Vec<String>, String> {
    let list: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let entries = list["mods"].as_array().ok_or("no \"mods\" list")?;
    Ok(entries
        .iter()
        .filter(|entry| entry["enabled"] != false)
        .filter_map(|entry| entry["name"].as_str().map(String::from))
        .collect())
}

/// A new list enabling `ids`, for export.
pub fn render(ids: &[String]) -> String {
    update(None, ids).unwrap_or_default()
}

/// `current` (or an empty list) with `ids` enabled and the rest disabled.
/// Unknown fields of the file and its entries are kept.
fn update(current: Option<&str>, ids: &[String]) -> Result<String, String> {
    let mut list: Value = match current {
        Some(text) => serde_json::from_str(text).map_err(|e| e.to_string())?,
        None => json!({ "mods": [] }),
    };
    let entries = list
        .get_mut("mods")
        .and_then(Value::as_array_mut)
        .ok_or("no \"mods\" list")?;
    let mut missing: Vec<&String> = ids.iter().collect();
    for entry in entries.iter_mut().filter_map(Value::as_object_mut) {
        let Some(name) = entry.get("name").and_then(Value::as_str).map(String::from) else {
            continue;
        };
        missing.retain(|id| **id != name);
        let enabled = name == BASE || ids.contains(&name);
        entry.insert("enabled".into(), Value::Bool(enabled));
    }
    entries.extend(missing.into_iter().map(|id| new_entry(id)));
    serde_json::to_string_pretty(&list).map_err(|e| e.to_string())
}

fn new_entry(name: &str) -> Value {
    let mut entry = Map::new();
    entry.insert("name".into(), Value::String(name.into()));
    entry.insert("enabled".into(), Value::Bool(true));
    Value::Object(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths_for_game;
    use crate::test_support::TempDir;

    const LIST: &str = r#"{
  "mods": [
    {"name": "base", "enabled": true},
    {"name": "test-mod-b", "enabled": true},
    {"name": "test-gone", "enabled": false, "version": "0.1.0"},
    {"name": "test-mod-a", "enabled": true}
  ]
}"#;

    fn ids(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn reads_enabled_mods_by_name() {
        let tmp = TempDir::new("factorio-read-list");
        tmp.write("data/mods/mod-list.json", LIST);
        let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("data")));
        assert_eq!(
            read(&paths).expect("readable"),
            Some(ids(&["base", "test-mod-a", "test-mod-b"]))
        );
    }

    #[test]
    fn a_missing_list_is_none() {
        let tmp = TempDir::new("factorio-no-list");
        let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("data")));
        assert_eq!(read(&paths).expect("no error"), None);
    }

    #[test]
    fn write_round_trip_keeps_unknown_entries() {
        let tmp = TempDir::new("factorio-write-list");
        tmp.write("data/mods/mod-list.json", LIST);
        let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("data")));
        write(&paths, &ids(&["test-mod-a", "test-missing"])).expect("written");

        let text = fs::read_to_string(list_path(&paths).expect("path")).expect("list");
        let list: Value = serde_json::from_str(&text).expect("json");
        let entries = list["mods"].as_array().expect("mods");
        let state: Vec<(&str, bool)> = entries
            .iter()
            .map(|e| (e["name"].as_str().expect("name"), e["enabled"] == true))
            .collect();
        assert_eq!(
            state,
            [
                ("base", true),
                ("test-mod-b", false),
                ("test-gone", false),
                ("test-mod-a", true),
                ("test-missing", true),
            ]
        );
        assert_eq!(entries[2]["version"], "0.1.0");
        assert_eq!(
            read(&paths).expect("readable"),
            Some(ids(&["base", "test-missing", "test-mod-a"]))
        );
    }

    #[test]
    fn base_is_never_written_disabled() {
        let text = update(Some(LIST), &ids(&["test-mod-a"])).expect("updated");
        assert_eq!(parse(&text).expect("parsed"), ids(&["base", "test-mod-a"]));
    }

    #[test]
    fn creates_the_list_when_missing() {
        let tmp = TempDir::new("factorio-new-list");
        let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("data")));
        write(&paths, &ids(&["base", "test-mod-a"])).expect("written");
        assert_eq!(
            read(&paths).expect("readable"),
            Some(ids(&["base", "test-mod-a"]))
        );
    }

    #[test]
    fn a_broken_list_is_not_overwritten() {
        let tmp = TempDir::new("factorio-broken-list");
        tmp.write("data/mods/mod-list.json", "{broken");
        let paths = paths_for_game(tmp.path().join("game"), Some(tmp.path().join("data")));
        assert!(matches!(read(&paths), Err(AdapterError::Malformed { .. })));
        assert!(matches!(
            write(&paths, &ids(&["base"])),
            Err(AdapterError::Malformed { .. })
        ));
    }
}
