//! `~/Zomboid/latestSave.ini`, where the game records the save its main
//! menu's Continue loads: the save's folder, then its mode's (checked on
//! 42.22.2, Windows, CRLF):
//!
//! ```text
//! 2026-11-18_11-28-26
//! Apocalypse
//! ```

use std::fs;
use std::path::{Component, Path};

const FILE_NAME: &str = "latestSave.ini";

/// The mode and save folder names of the save Continue loads, if the game
/// recorded one in `user_dir`.
pub(crate) fn read(user_dir: &Path) -> Option<(String, String)> {
    let text = fs::read_to_string(user_dir.join(FILE_NAME)).ok()?;
    let mut lines = text.lines();
    let save = lines.next().filter(|name| is_folder_name(name))?;
    let mode = lines.next().filter(|name| is_folder_name(name))?;
    Some((mode.to_string(), save.to_string()))
}

/// A single folder name, so the save can't point outside the saves folder.
fn is_folder_name(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(_)), None)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn reads_the_save_and_its_mode() {
        let tmp = TempDir::new("latest-save");
        assert_eq!(read(tmp.path()), None);
        tmp.write(FILE_NAME, "2026-11-18_11-28-26\r\nApocalypse\r\n");
        assert_eq!(
            read(tmp.path()),
            Some(("Apocalypse".to_string(), "2026-11-18_11-28-26".to_string()))
        );
    }

    #[test]
    fn ignores_a_record_that_is_incomplete_or_leaves_the_saves_folder() {
        let tmp = TempDir::new("latest-save-bad");
        for text in ["Test save\n", "", "..\nSandbox\n", "Test save\n../..\n"] {
            tmp.write(FILE_NAME, text);
            assert_eq!(read(tmp.path()), None, "{text:?}");
        }
    }
}
