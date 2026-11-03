//! Reads and writes the active mod list in `Config/ModsConfig.xml`.
//!
//! Writing replaces only the `<activeMods>` block, so `version`,
//! `knownExpansions` and anything else the game stores stay byte for byte.
//! If the game never created the file, writing creates it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use oxisort_core::{AdapterError, GamePaths};
use roxmltree::{Document, Node};

use crate::{mod_ids, official, paths};

const FILE_NAME: &str = "ModsConfig.xml";
/// Timestamped backups kept next to the file; older ones are deleted.
const BACKUPS_KEPT: usize = 10;
/// Package ids of the official expansions (Royalty, Ideology…), not the base game.
pub(crate) const EXPANSION_PREFIX: &str = "ludeon.rimworld.";
/// Package id of the base game.
pub(crate) const BASE_GAME_ID: &str = "ludeon.rimworld";

/// Active package ids, lowercased, in load order.
pub fn parse_active(xml: &str) -> Result<Vec<String>, String> {
    let mut seen = std::collections::HashSet::new();
    Ok(parse_entries(xml)?
        .iter()
        .map(|id| mod_ids::canonical(id))
        .filter(|id| seen.insert(id.clone()))
        .collect())
}

/// External entries retain copy selectors until the installed copies are resolved.
pub(crate) fn parse_entries(xml: &str) -> Result<Vec<String>, String> {
    let doc = Document::parse(xml.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    Ok(active_node(&doc).map(list_ids).unwrap_or_default())
}

/// Lowercased text of each `<li>` child of `list`.
pub(crate) fn list_ids(list: Node) -> Vec<String> {
    list.children()
        .filter(|li| li.is_element() && li.tag_name().name().eq_ignore_ascii_case("li"))
        .filter_map(|li| li.text().map(str::trim).filter(|t| !t.is_empty()))
        .map(str::to_lowercase)
        .collect()
}

/// `xml` with its `<activeMods>` block replaced by `ids`.
pub fn replace_active(xml: &str, ids: &[String]) -> Result<String, String> {
    let doc = Document::parse(xml.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let offset = xml.len() - xml.trim_start_matches('\u{feff}').len();
    let (start, end, indent) = match active_node(&doc) {
        Some(node) => {
            let range = node.range();
            (
                range.start + offset,
                range.end + offset,
                line_indent(xml, range.start + offset),
            )
        }
        None => {
            // Insert before the closing root tag.
            let root_end = doc.root_element().range().end + offset;
            let close = xml[..root_end]
                .rfind("</")
                .ok_or("missing closing root tag")?;
            (close, close, "  ".to_string())
        }
    };
    Ok(format!(
        "{}{}{}",
        &xml[..start],
        active_block(ids, &indent, line_ending(xml)),
        &xml[end..]
    ))
}

/// A standalone mod list in ModsConfig.xml format, as RimSort exports it.
/// Active official expansions are listed as known so the game keeps them.
pub fn export(ids: &[String], game_version: Option<&str>) -> String {
    let expansions: Vec<String> = ids
        .iter()
        .filter(|id| id.starts_with(EXPANSION_PREFIX))
        .cloned()
        .collect();
    render(ids, game_version, &expansions)
}

/// A whole ModsConfig.xml with its three parts: version, active mods and known expansions.
// Adapted from RimSort app/controllers/troubleshooting_controller.py (GPL-3.0)
fn render(ids: &[String], game_version: Option<&str>, expansions: &[String]) -> String {
    let version = game_version
        .map(|v| {
            format!(
                "
  <version>{}</version>",
                escape(v)
            )
        })
        .unwrap_or_default();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>
<ModsConfigData>{version}
  {}
  {}
</ModsConfigData>
",
        active_block(
            ids, "  ", "
"
        ),
        list_block(
            "knownExpansions",
            expansions,
            "  ",
            "
"
        ),
    )
}

/// The file's own line ending: the game writes CRLF on Windows.
fn line_ending(xml: &str) -> &'static str {
    if xml.contains("\r\n") { "\r\n" } else { "\n" }
}

fn active_node<'a, 'i>(doc: &'a Document<'i>) -> Option<Node<'a, 'i>> {
    doc.root_element()
        .children()
        .find(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case("activeMods"))
}

/// Whitespace before `position` on its line.
fn line_indent(xml: &str, position: usize) -> String {
    let line_start = xml[..position].rfind('\n').map_or(0, |i| i + 1);
    xml[line_start..position]
        .chars()
        .take_while(|c| c.is_whitespace())
        .collect()
}

fn active_block(ids: &[String], indent: &str, newline: &str) -> String {
    list_block("activeMods", ids, indent, newline)
}

fn list_block(tag: &str, ids: &[String], indent: &str, newline: &str) -> String {
    let items: String = ids
        .iter()
        .map(|id| format!("{newline}{indent}  <li>{}</li>", escape(id)))
        .collect();
    format!("<{tag}>{items}{newline}{indent}</{tag}>")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn read(paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
    read_with(paths, parse_active)
}

pub(crate) fn read_entries(paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
    read_with(paths, parse_entries)
}

fn read_with(
    paths: &GamePaths,
    parse: fn(&str) -> Result<Vec<String>, String>,
) -> Result<Option<Vec<String>>, AdapterError> {
    let Some(path) = file_path(paths) else {
        return Ok(None);
    };
    let xml = match fs::read_to_string(&path) {
        Ok(xml) => xml,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error(&path, error)),
    };
    parse(&xml)
        .map(Some)
        .map_err(|message| malformed(&path, message))
}

/// Backs up the current file, then writes through a temporary file and a
/// rename so a crash can't leave a half-written list. Without a file there is
/// nothing to back up: the game never created it, so this does. A file that
/// can't be parsed is never overwritten: it fails with `Malformed` naming the
/// file, and the caller may move it aside so the next write creates it again.
pub fn write(paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
    let path = file_path(paths)
        .ok_or_else(|| malformed(Path::new(FILE_NAME), "no config folder".into()))?;
    let xml = match fs::read_to_string(&path) {
        Ok(xml) => xml,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            persist(&path, &new_file(paths, ids))?;
            prune_backups(&path);
            return Ok(());
        }
        Err(error) => return Err(io_error(&path, error)),
    };
    let updated = replace_active(&xml, ids).map_err(|message| malformed(&path, message))?;

    backup(&path)?;
    persist(&path, &updated)?;
    prune_backups(&path);
    Ok(())
}

/// What the game would have written itself: its version and the expansions it has installed.
fn new_file(paths: &GamePaths, ids: &[String]) -> String {
    let version = paths::full_game_version(&paths.game_dir);
    render(
        ids,
        version.as_deref(),
        &official::installed_expansions(paths),
    )
}

fn persist(path: &Path, content: &str) -> Result<(), AdapterError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
    }
    let temp = path.with_extension("xml.tmp");
    fs::write(&temp, content).map_err(|e| io_error(&temp, e))?;
    fs::rename(&temp, path).map_err(|e| io_error(path, e))
}

fn file_path(paths: &GamePaths) -> Option<PathBuf> {
    paths.config_dir.as_ref().map(|dir| dir.join(FILE_NAME))
}

fn backup(path: &Path) -> Result<(), AdapterError> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let target = path.with_file_name(format!("{FILE_NAME}.{stamp}.bak"));
    fs::copy(path, &target)
        .map(|_| ())
        .map_err(|e| io_error(&target, e))
}

/// Keeps the newest backups. Failing to delete an old one isn't an error.
fn prune_backups(path: &Path) {
    let Some(dir) = path.parent() else { return };
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let prefix = format!("{FILE_NAME}.");
    let mut backups: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".bak"))
        })
        .collect();
    // Timestamps have the same width for centuries, so names sort by age.
    backups.sort();
    let excess = backups.len().saturating_sub(BACKUPS_KEPT);
    for old in backups.into_iter().take(excess) {
        let _ = fs::remove_file(old);
    }
}

fn io_error(path: &Path, error: std::io::Error) -> AdapterError {
    AdapterError::Io {
        path: path.to_path_buf(),
        message: error.to_string(),
    }
}

fn malformed(path: &Path, message: String) -> AdapterError {
    AdapterError::Malformed {
        path: path.to_path_buf(),
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    const SAMPLE: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<ModsConfigData>\n  <version>1.7.4985 rev1269</version>\n  <activeMods>\n    <li>brrainz.harmony</li>\n    <li>Ludeon.RimWorld</li>\n  </activeMods>\n  <knownExpansions>\n    <li>ludeon.rimworld.royalty</li>\n  </knownExpansions>\n</ModsConfigData>\n";

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn parses_active_ids_lowercased_in_order() {
        assert_eq!(
            parse_active(SAMPLE).expect("valid"),
            ["brrainz.harmony", "ludeon.rimworld"]
        );
    }

    #[test]
    fn replace_keeps_everything_outside_active_mods() {
        let updated =
            replace_active(SAMPLE, &ids(&["ludeon.rimworld", "test.mod.a"])).expect("valid");
        assert_eq!(
            parse_active(&updated).expect("still valid"),
            ["ludeon.rimworld", "test.mod.a"]
        );
        assert!(updated.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<ModsConfigData>\n  <version>1.7.4985 rev1269</version>\n  <activeMods>\n    <li>ludeon.rimworld</li>"));
        assert!(updated.ends_with("  </activeMods>\n  <knownExpansions>\n    <li>ludeon.rimworld.royalty</li>\n  </knownExpansions>\n</ModsConfigData>\n"));
    }

    /// Same shape as the file RimWorld 1.7 writes on Windows: BOM + CRLF.
    #[test]
    fn rewriting_the_same_list_keeps_a_crlf_file_byte_identical() {
        // The game writes ids lowercased, which is also what we write back.
        let lowercase = SAMPLE.replace("Ludeon.RimWorld", "ludeon.rimworld");
        let windows = format!("\u{feff}{}", lowercase.replace('\n', "\r\n"));
        let active = parse_active(&windows).expect("valid");
        assert_eq!(replace_active(&windows, &active).expect("valid"), windows);
    }

    #[test]
    fn replace_inserts_active_mods_when_missing_and_escapes_ids() {
        let xml = "<ModsConfigData>\n  <version>1.7</version>\n</ModsConfigData>";
        let updated = replace_active(xml, &ids(&["a&b"])).expect("valid");
        assert!(updated.contains("<li>a&amp;b</li>"));
        assert_eq!(parse_active(&updated).expect("valid"), ["a&b"]);
    }

    #[test]
    fn export_round_trips_and_lists_active_expansions() {
        let active = ids(&["ludeon.rimworld", "ludeon.rimworld.biotech", "test.mod.a"]);
        let xml = export(&active, Some("1.7"));
        assert_eq!(parse_active(&xml).expect("valid"), active);
        assert!(xml.contains("<version>1.7</version>"));
        assert!(xml.contains(
            "<knownExpansions>
    <li>ludeon.rimworld.biotech</li>
  </knownExpansions>"
        ));
    }

    #[test]
    fn read_returns_none_without_a_config_file() {
        let tmp = TempDir::new("modsconfig-missing");
        let paths = GamePaths {
            game_dir: tmp.path().into(),
            mod_roots: vec![],
            config_dir: Some(tmp.path().join("Config")),
        };
        assert_eq!(read(&paths).expect("no error"), None);
    }

    #[test]
    fn write_backs_up_and_round_trips() {
        let tmp = TempDir::new("modsconfig-write");
        tmp.write("Config/ModsConfig.xml", SAMPLE);
        let paths = GamePaths {
            game_dir: tmp.path().into(),
            mod_roots: vec![],
            config_dir: Some(tmp.path().join("Config")),
        };

        write(&paths, &ids(&["ludeon.rimworld", "brrainz.harmony"])).expect("write");
        assert_eq!(
            read(&paths).expect("read"),
            Some(ids(&["ludeon.rimworld", "brrainz.harmony"]))
        );

        let backups: Vec<_> = fs::read_dir(tmp.path().join("Config"))
            .expect("dir")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".bak"))
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(
            fs::read_to_string(backups[0].path()).expect("backup"),
            SAMPLE
        );
    }

    fn game_without_config(tmp: &TempDir) -> GamePaths {
        tmp.write(
            "Version.txt",
            "1.7.4985 rev1269
",
        );
        tmp.write(
            "Data/Core/About/About.xml",
            "<ModMetaData><name>Core</name><packageId>Ludeon.RimWorld</packageId></ModMetaData>",
        );
        tmp.write(
            "Data/Royalty/About/About.xml",
            "<ModMetaData><name>Royalty</name><packageId>Ludeon.RimWorld.Royalty</packageId></ModMetaData>",
        );
        crate::paths_for_game(tmp.path().into(), Some(tmp.path().join("Config")))
    }

    #[test]
    fn write_creates_the_file_the_game_never_wrote() {
        let tmp = TempDir::new("modsconfig-nofile");
        let paths = game_without_config(&tmp);
        let active = ids(&["ludeon.rimworld", "ludeon.rimworld.royalty", "test.mod.a"]);

        write(&paths, &active).expect("creates");

        let xml = fs::read_to_string(tmp.path().join("Config/ModsConfig.xml")).expect("file");
        assert_eq!(read(&paths).expect("read"), Some(active));
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"));
        assert!(xml.contains("<version>1.7.4985 rev1269</version>"));
        // The installed expansions are known even when the list leaves one out.
        assert!(xml.contains(
            "<knownExpansions>
    <li>ludeon.rimworld.royalty</li>
  </knownExpansions>"
        ));
    }

    #[test]
    fn a_created_file_is_rewritten_with_a_backup_next_time() {
        let tmp = TempDir::new("modsconfig-created");
        let paths = game_without_config(&tmp);
        write(&paths, &ids(&["ludeon.rimworld"])).expect("creates");
        assert!(!tmp.path().join("Config/ModsConfig.xml.tmp").exists());

        write(&paths, &ids(&["ludeon.rimworld", "test.mod.a"])).expect("updates");

        assert_eq!(
            read(&paths).expect("read"),
            Some(ids(&["ludeon.rimworld", "test.mod.a"]))
        );
        let backups = fs::read_dir(tmp.path().join("Config"))
            .expect("dir")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".bak"))
            .count();
        assert_eq!(backups, 1);
    }

    #[test]
    fn creating_without_a_version_file_leaves_the_version_out() {
        let tmp = TempDir::new("modsconfig-noversion");
        let paths = crate::paths_for_game(tmp.path().into(), Some(tmp.path().join("Config")));
        write(&paths, &ids(&["a"])).expect("creates");
        let xml = fs::read_to_string(tmp.path().join("Config/ModsConfig.xml")).expect("file");
        assert!(!xml.contains("<version>"));
        assert_eq!(parse_active(&xml).expect("valid"), ["a"]);
    }

    const DAMAGED: &str = "<ModsConfigData><activeMods><li>a</li>";

    #[test]
    fn write_refuses_a_damaged_file_and_names_it() {
        let tmp = TempDir::new("modsconfig-damaged");
        tmp.write("Config/ModsConfig.xml", DAMAGED);
        let paths = game_without_config(&tmp);

        let error = write(&paths, &ids(&["a"])).expect_err("damaged");

        let file = tmp.path().join("Config/ModsConfig.xml");
        assert!(matches!(&error, AdapterError::Malformed { path, .. } if *path == file));
        assert_eq!(fs::read_to_string(file).expect("untouched"), DAMAGED);
    }

    #[test]
    fn a_damaged_file_moved_aside_is_created_again_with_version_and_expansions() {
        let tmp = TempDir::new("modsconfig-regenerate");
        tmp.write("Config/ModsConfig.xml", DAMAGED);
        let paths = game_without_config(&tmp);
        let file = tmp.path().join("Config/ModsConfig.xml");
        let kept = tmp.path().join("Config/ModsConfig.xml.1.bak");
        fs::rename(&file, &kept).expect("moved aside");

        write(&paths, &ids(&["ludeon.rimworld", "test.mod.a"])).expect("regenerates");

        let xml = fs::read_to_string(file).expect("new file");
        assert_eq!(
            parse_active(&xml).expect("valid"),
            ["ludeon.rimworld", "test.mod.a"]
        );
        assert!(xml.contains("<version>1.7.4985 rev1269</version>"));
        assert!(xml.contains("<li>ludeon.rimworld.royalty</li>"));
        assert_eq!(fs::read_to_string(kept).expect("kept"), DAMAGED);
    }
    #[test]
    fn write_without_a_config_folder_fails() {
        let tmp = TempDir::new("modsconfig-noconfig");
        let paths = crate::paths_for_game(tmp.path().into(), None);
        assert!(matches!(
            write(&paths, &ids(&["a"])),
            Err(AdapterError::Malformed { .. })
        ));
    }
}
