//! Reads and writes the singleplayer active list in `Configs/LauncherData.xml`.
//!
//! `UserData > SingleplayerData > ModDatas` holds one `UserModData` per module
//! (`Id`, `LastKnownVersion`, `IsSelected`) in load order. Writing replaces
//! only that `ModDatas`, so the BOM, line endings, `MultiplayerData` and
//! `DLLCheckData` stay byte for byte.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, Mod};
use roxmltree::{Document, Node};

use crate::files::{io_error, malformed, write_with_backup};

const FILE_NAME: &str = "LauncherData.xml";
const BOM: char = '\u{feff}';

/// One `UserModData` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    pub id: String,
    pub version: Option<String>,
    pub selected: bool,
}

/// The singleplayer entries in order, keeping the first of repeated ids (the
/// launcher leaves duplicates).
pub(crate) fn parse_entries(xml: &str) -> Result<Vec<Entry>, String> {
    let doc = Document::parse(xml.trim_start_matches(BOM)).map_err(|e| e.to_string())?;
    let list = singleplayer_list(&doc).ok_or("no <SingleplayerData><ModDatas>")?;
    let mut entries: Vec<Entry> = Vec::new();
    for node in list.children().filter(|n| n.has_tag_name("UserModData")) {
        let Some(id) = child_text(node, "Id") else {
            continue;
        };
        if entries.iter().any(|entry| entry.id == id) {
            continue;
        }
        entries.push(Entry {
            version: child_text(node, "LastKnownVersion"),
            selected: child_text(node, "IsSelected")
                .is_some_and(|v| v.eq_ignore_ascii_case("true")),
            id,
        });
    }
    Ok(entries)
}

/// The ids of the selected modules, in load order.
pub(crate) fn parse_active(xml: &str) -> Result<Vec<String>, String> {
    Ok(parse_entries(xml)?
        .into_iter()
        .filter(|entry| entry.selected)
        .map(|entry| entry.id)
        .collect())
}

fn singleplayer_list<'a, 'i>(doc: &'a Document<'i>) -> Option<Node<'a, 'i>> {
    let data = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("SingleplayerData"))?;
    data.children().find(|n| n.has_tag_name("ModDatas"))
}

fn child_text(node: Node, name: &str) -> Option<String> {
    let text = node
        .children()
        .find(|n| n.has_tag_name(name))?
        .text()?
        .trim();
    Some(text.to_string()).filter(|text| !text.is_empty())
}

/// The entries to write: `ids` selected, in order, then the other known
/// modules unselected, as the launcher keeps them. Versions come from the
/// installed modules, else from the file.
pub(crate) fn merged_entries(ids: &[String], known: &[Entry], mods: &[Mod]) -> Vec<Entry> {
    let version_of = |id: &str| {
        mods.iter()
            .find(|found| found.id.id == id)
            .and_then(|found| found.version.clone())
            .or_else(|| {
                known
                    .iter()
                    .find(|e| e.id == id)
                    .and_then(|e| e.version.clone())
            })
    };
    let mut entries: Vec<Entry> = Vec::new();
    for id in ids.iter().filter(|id| !id.is_empty()) {
        if !entries.iter().any(|entry| entry.id == *id) {
            let version = version_of(id);
            entries.push(Entry {
                id: id.clone(),
                version,
                selected: true,
            });
        }
    }
    let unselected: Vec<Entry> = known
        .iter()
        .filter(|e| !entries.iter().any(|kept| kept.id == e.id))
        .map(|entry| Entry {
            selected: false,
            ..entry.clone()
        })
        .collect();
    entries.extend(unselected);
    entries
}

/// `xml` with its singleplayer `ModDatas` replaced by `entries`.
pub(crate) fn replace(xml: &str, entries: &[Entry]) -> Result<String, String> {
    let offset = if xml.starts_with(BOM) {
        BOM.len_utf8()
    } else {
        0
    };
    let body = &xml[offset..];
    let doc = Document::parse(body).map_err(|e| e.to_string())?;
    let list = singleplayer_list(&doc).ok_or("no <SingleplayerData><ModDatas>")?;
    let range = list.range();
    let newline = if xml.contains("\r\n") { "\r\n" } else { "\n" };
    let indent = line_indent(body, range.start);
    let block = render_list(entries, &indent, newline);
    Ok(format!(
        "{}{block}{}",
        &xml[..offset + range.start],
        &xml[offset + range.end..]
    ))
}

/// A whole file, as the launcher writes it, with `entries` as the list.
pub(crate) fn render(entries: &[Entry]) -> String {
    let nl = "\r\n";
    format!(
        "{BOM}<?xml version=\"1.0\" encoding=\"utf-8\"?>{nl}<UserData xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">{nl}  <GameType>Singleplayer</GameType>{nl}  <SingleplayerData>{nl}    {}{nl}  </SingleplayerData>{nl}  <MultiplayerData>{nl}    <ModDatas />{nl}  </MultiplayerData>{nl}</UserData>",
        render_list(entries, "    ", nl)
    )
}

fn render_list(entries: &[Entry], indent: &str, nl: &str) -> String {
    if entries.is_empty() {
        return "<ModDatas />".into();
    }
    let items: String = entries
        .iter()
        .map(|entry| {
            let version = entry.version.as_deref().map(escape).unwrap_or_default();
            format!(
                "{nl}{indent}  <UserModData>{nl}{indent}    <Id>{}</Id>{nl}{indent}    <LastKnownVersion>{version}</LastKnownVersion>{nl}{indent}    <IsSelected>{}</IsSelected>{nl}{indent}  </UserModData>",
                escape(&entry.id),
                entry.selected
            )
        })
        .collect();
    format!("<ModDatas>{items}{nl}{indent}</ModDatas>")
}

/// The spaces before `position` on its line.
fn line_indent(text: &str, position: usize) -> String {
    let start = text[..position].rfind('\n').map_or(0, |i| i + 1);
    text[start..position]
        .chars()
        .take_while(|c| c.is_whitespace())
        .collect()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub(crate) fn read(paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
    let Some(path) = file_path(paths) else {
        return Ok(None);
    };
    let xml = match fs::read_to_string(&path) {
        Ok(xml) => xml,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error(&path, error)),
    };
    parse_active(&xml)
        .map(Some)
        .map_err(|message| malformed(&path, message))
}

/// Backs up the file, then writes `ids` as the selected list. Without a file
/// the launcher never ran, so this creates it; a file that can't be read is
/// never overwritten.
pub(crate) fn write(paths: &GamePaths, ids: &[String], mods: &[Mod]) -> Result<(), AdapterError> {
    let path = file_path(paths)
        .ok_or_else(|| malformed(Path::new(FILE_NAME), "no Bannerlord Configs folder".into()))?;
    let updated = match fs::read_to_string(&path) {
        Ok(xml) => {
            let known = parse_entries(&xml).map_err(|message| malformed(&path, message))?;
            replace(&xml, &merged_entries(ids, &known, mods)).map_err(|m| malformed(&path, m))?
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            render(&merged_entries(ids, &[], mods))
        }
        Err(error) => return Err(io_error(&path, error)),
    };
    write_with_backup(&path, &updated)
}

fn file_path(paths: &GamePaths) -> Option<PathBuf> {
    paths.config_dir.as_ref().map(|dir| dir.join(FILE_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    const SAMPLE: &str = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n<UserData>\r\n  <GameType>Singleplayer</GameType>\r\n  <SingleplayerData>\r\n    <ModDatas>\r\n      <UserModData>\r\n        <Id>Bannerlord.Harmony</Id>\r\n        <LastKnownVersion>v2.4.2.248</LastKnownVersion>\r\n        <IsSelected>true</IsSelected>\r\n      </UserModData>\r\n      <UserModData>\r\n        <Id>Native</Id>\r\n        <LastKnownVersion>v1.4.8.0</LastKnownVersion>\r\n        <IsSelected>true</IsSelected>\r\n      </UserModData>\r\n      <UserModData>\r\n        <Id>Bannerlord.Harmony</Id>\r\n        <LastKnownVersion>v2.4.2.248</LastKnownVersion>\r\n        <IsSelected>false</IsSelected>\r\n      </UserModData>\r\n      <UserModData>\r\n        <Id>test.off</Id>\r\n        <LastKnownVersion>v1.0.0.0</LastKnownVersion>\r\n        <IsSelected>false</IsSelected>\r\n      </UserModData>\r\n    </ModDatas>\r\n  </SingleplayerData>\r\n  <MultiplayerData>\r\n    <ModDatas>\r\n      <UserModData>\r\n        <Id>Multiplayer</Id>\r\n        <IsSelected>true</IsSelected>\r\n      </UserModData>\r\n    </ModDatas>\r\n  </MultiplayerData>\r\n  <DLLCheckData>\r\n    <DLLData />\r\n  </DLLCheckData>\r\n</UserData>";

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn reads_selected_ids_keeping_the_first_of_repeats() {
        assert_eq!(
            parse_active(SAMPLE),
            Ok(ids(&["Bannerlord.Harmony", "Native"]))
        );
        assert!(parse_active("<UserData/>").is_err());
    }

    #[test]
    fn rewriting_the_same_list_keeps_the_file_byte_for_byte() {
        let known = parse_entries(SAMPLE).expect("valid");
        // The repeated Harmony entry is the one change: the launcher's duplicate goes.
        let updated = replace(
            SAMPLE,
            &merged_entries(&ids(&["Bannerlord.Harmony", "Native"]), &known, &[]),
        )
        .expect("rewritten");
        let without_repeat = SAMPLE.replace(
            "      <UserModData>\r\n        <Id>Bannerlord.Harmony</Id>\r\n        <LastKnownVersion>v2.4.2.248</LastKnownVersion>\r\n        <IsSelected>false</IsSelected>\r\n      </UserModData>\r\n",
            "",
        );
        assert_eq!(updated, without_repeat);
    }

    #[test]
    fn new_order_selects_and_keeps_the_others_unselected() {
        let known = parse_entries(SAMPLE).expect("valid");
        let merged = merged_entries(&ids(&["Native", "test.new"]), &known, &[]);
        let listed: Vec<(&str, bool)> =
            merged.iter().map(|e| (e.id.as_str(), e.selected)).collect();
        assert_eq!(
            listed,
            [
                ("Native", true),
                ("test.new", true),
                ("Bannerlord.Harmony", false),
                ("test.off", false)
            ]
        );
        let updated = replace(SAMPLE, &merged).expect("rewritten");
        assert!(updated.starts_with('\u{feff}'));
        assert!(updated.contains("<Id>Multiplayer</Id>") && updated.contains("<DLLData />"));
        assert_eq!(parse_active(&updated), Ok(ids(&["Native", "test.new"])));
    }

    fn paths(tmp: &TempDir) -> GamePaths {
        GamePaths {
            game_dir: tmp.path().join("game"),
            mod_roots: Vec::new(),
            config_dir: Some(tmp.path().join("Configs")),
        }
    }

    #[test]
    fn a_missing_file_is_created_and_reads_back() {
        let tmp = TempDir::new("launcher-new");
        let paths = paths(&tmp);
        assert!(matches!(read(&paths), Ok(None)));
        write(&paths, &ids(&["Native", "SandBoxCore"]), &[]).expect("created");
        assert_eq!(
            read(&paths).expect("readable"),
            Some(ids(&["Native", "SandBoxCore"]))
        );
    }

    #[test]
    fn a_damaged_file_is_left_untouched() {
        let tmp = TempDir::new("launcher-damaged");
        tmp.write("Configs/LauncherData.xml", "<UserData><Single");
        let paths = paths(&tmp);
        assert!(matches!(
            write(&paths, &ids(&["Native"]), &[]),
            Err(AdapterError::Malformed { .. })
        ));
        let text = fs::read_to_string(tmp.path().join("Configs/LauncherData.xml")).expect("kept");
        assert_eq!(text, "<UserData><Single");
    }

    #[test]
    fn writing_backs_up_and_prunes_old_backups() {
        let tmp = TempDir::new("launcher-backups");
        tmp.write("Configs/LauncherData.xml", SAMPLE);
        for stamp in 0..12 {
            tmp.write(&format!("Configs/LauncherData.xml.{stamp:013}.bak"), "old");
        }
        write(&paths(&tmp), &ids(&["Native"]), &[]).expect("written");
        let backups = fs::read_dir(tmp.path().join("Configs"))
            .expect("folder")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".bak"))
            .count();
        assert_eq!(backups, 10);
    }
}
