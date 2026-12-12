//! Reads and writes the main-menu active list in `~/Zomboid/mods/default.txt`.
//!
//! ```text
//! VERSION = 1,
//!
//! mods
//! {
//!     mod = ModA,
//! }
//!
//! maps
//! {
//! }
//! ```
//!
//! Writing replaces only the `mods` block, so `VERSION`, `maps` and anything
//! else stay byte for byte. Shared mod lists use the same format.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths};

use crate::files::{io_error, malformed, write_with_backup};
use crate::paths::RESET_MODS_MARKER;

const FILE_NAME: &str = "default.txt";
/// What the game writes in [`RESET_MODS_MARKER`] (`ZomboidFileSystem`, 42.22.2).
const RESET_MODS_TEXT: &str =
    "If this file does not exist, default.txt will be reset to empty (no mods active).";

/// Line range of the `mods { … }` block: the `mods` line to the `}` line.
fn mods_block(lines: &[&str]) -> Option<(usize, usize)> {
    let start = lines.iter().position(|line| line.trim() == "mods")?;
    let open = (start + 1..lines.len()).find(|&i| !lines[i].trim().is_empty())?;
    if lines[open].trim() != "{" {
        return None;
    }
    let close = (open + 1..lines.len()).find(|&i| lines[i].trim() == "}")?;
    Some((start, close))
}

/// Active mod ids in load order.
pub fn parse(text: &str) -> Result<Vec<String>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let (start, close) = mods_block(&lines).ok_or("no `mods { }` block")?;
    Ok(lines[start + 2..close]
        .iter()
        .filter_map(|line| line.trim().strip_prefix("mod"))
        .filter_map(|rest| rest.trim_start().strip_prefix('='))
        .map(|id| id.trim().trim_end_matches(',').trim().to_string())
        .filter(|id| !id.is_empty())
        .collect())
}

/// `text` with its `mods` block replaced by `ids`, appended if it has none.
pub fn replace(text: &str, ids: &[String]) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut block = render_block(ids, newline);
    match mods_block(&lines) {
        Some((start, close)) => {
            if !lines[close].ends_with('\n') {
                block.truncate(block.len() - newline.len());
            }
            [lines[..start].concat(), block, lines[close + 1..].concat()].concat()
        }
        None if text.is_empty() || text.ends_with('\n') => format!("{text}{newline}{block}"),
        None => format!("{text}{newline}{newline}{block}"),
    }
}

/// A whole file, as the game writes it, with `ids` active.
pub fn render(ids: &[String]) -> String {
    format!(
        "VERSION = 1,\n\n{}\nmaps\n{{\n}}\n",
        render_block(ids, "\n")
    )
}

fn render_block(ids: &[String], newline: &str) -> String {
    let entries: String = ids
        .iter()
        .map(|id| format!("    mod = {id},{newline}"))
        .collect();
    format!("mods{newline}{{{newline}{entries}}}{newline}")
}

pub fn read(paths: &GamePaths) -> Result<Option<Vec<String>>, AdapterError> {
    let Some(path) = file_path(paths) else {
        return Ok(None);
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error(&path, error)),
    };
    parse(&text)
        .map(Some)
        .map_err(|message| malformed(&path, message))
}

/// Replaces the `mods` block, backing up the file first. Without a file the
/// game never wrote one, so this creates it.
pub fn write(paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
    let path = file_path(paths)
        .ok_or_else(|| malformed(Path::new(FILE_NAME), "no Zomboid user folder".into()))?;
    let updated = match fs::read_to_string(&path) {
        Ok(text) => replace(&text, ids),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => render(ids),
        Err(error) => return Err(io_error(&path, error)),
    };
    write_with_backup(&path, &updated)?;
    keep_reset_marker(&path.with_file_name(RESET_MODS_MARKER))
}

/// Writes the game's marker when it is missing: without it, build 42 empties
/// the list on its first start in that folder. An existing one is left alone.
fn keep_reset_marker(marker: &Path) -> Result<(), AdapterError> {
    if marker.exists() {
        return Ok(());
    }
    fs::write(marker, RESET_MODS_TEXT).map_err(|error| io_error(marker, error))
}

fn file_path(paths: &GamePaths) -> Option<PathBuf> {
    let user_dir = paths.config_dir.as_ref()?;
    Some(user_dir.join("mods").join(FILE_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    const SAMPLE: &str = "VERSION = 1,\n\nmods\n{\n    mod = TestA,\n    mod = Test With Spaces,\n}\n\nmaps\n{\n    map = TestMap,\n}\n";

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn parses_ids_in_order_with_spaces() {
        assert_eq!(parse(SAMPLE), Ok(ids(&["TestA", "Test With Spaces"])));
        assert!(parse("VERSION = 1,\n").is_err());
    }

    #[test]
    fn replace_keeps_everything_outside_the_mods_block() {
        let updated = replace(SAMPLE, &ids(&["TestB"]));
        assert_eq!(
            updated,
            "VERSION = 1,\n\nmods\n{\n    mod = TestB,\n}\n\nmaps\n{\n    map = TestMap,\n}\n"
        );
    }

    #[test]
    fn rewriting_the_same_list_keeps_a_crlf_file_byte_identical() {
        let crlf = SAMPLE.replace('\n', "\r\n");
        let same = parse(&crlf).expect("valid");
        assert_eq!(replace(&crlf, &same), crlf);
    }

    #[test]
    fn replace_appends_a_missing_block_and_render_round_trips() {
        assert_eq!(
            replace("VERSION = 1,", &ids(&["TestA"])),
            "VERSION = 1,\n\nmods\n{\n    mod = TestA,\n}\n"
        );
        let list = ids(&["TestA", "TestB"]);
        assert_eq!(parse(&render(&list)), Ok(list));
    }

    #[test]
    fn write_adds_the_reset_marker_only_when_missing() {
        let tmp = TempDir::new("default-marker");
        let paths = GamePaths {
            game_dir: tmp.path().into(),
            mod_roots: Vec::new(),
            config_dir: Some(tmp.path().to_path_buf()),
        };
        let marker = tmp.path().join("mods").join(RESET_MODS_MARKER);
        write(&paths, &ids(&["TestA"])).expect("creates the list");
        assert_eq!(
            fs::read_to_string(&marker).expect("marker"),
            RESET_MODS_TEXT
        );
        tmp.write("mods/reset-mods-42_00.txt", "the game's own");
        write(&paths, &ids(&["TestB"])).expect("rewrites the list");
        assert_eq!(
            fs::read_to_string(&marker).expect("marker"),
            "the game's own"
        );
    }

    #[test]
    fn write_backs_up_and_round_trips() {
        let tmp = TempDir::new("default-write");
        let paths = GamePaths {
            game_dir: tmp.path().into(),
            mod_roots: Vec::new(),
            config_dir: Some(tmp.path().to_path_buf()),
        };
        assert!(matches!(read(&paths), Ok(None)));
        write(&paths, &ids(&["TestA"])).expect("creates the file");
        assert_eq!(read(&paths).expect("readable"), Some(ids(&["TestA"])));
        tmp.write("mods/default.txt", SAMPLE);
        write(&paths, &ids(&["TestC"])).expect("rewrites the file");
        assert_eq!(read(&paths).expect("readable"), Some(ids(&["TestC"])));
        let backups = fs::read_dir(tmp.path().join("mods"))
            .expect("mods folder")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".bak"))
            .count();
        assert_eq!(backups, 1);
    }
}
