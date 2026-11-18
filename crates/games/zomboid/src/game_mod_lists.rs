//! The game's own saved mod lists (Build 42), the ones the player picks when
//! starting a game: `<user folder>/Lua/pz_modlist_settings.cfg`, one
//! `name:Id1;Id2;…;` line per list, LF line endings (checked on 42.22.2).
//! Saving the active list also keeps an "Oxisort" list there, so a new game
//! can start with it without building it again in the game's menu.

use std::fs;
use std::path::PathBuf;

use oxisort_core::{AdapterError, GamePaths};

use crate::files::{io_error, write_with_backup};

/// Name of the list Oxisort keeps in the game's list file.
pub const LIST_NAME: &str = "Oxisort";
const FILE_NAME: &str = "pz_modlist_settings.cfg";

/// Writes `ids` as the "Oxisort" list, keeping the player's other lists.
pub fn write(paths: &GamePaths, ids: &[String]) -> Result<(), AdapterError> {
    let Some(path) = file_path(paths) else {
        return Ok(());
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(io_error(&path, error)),
    };
    write_with_backup(&path, &with_list(&text, ids))
}

/// `text` with the "Oxisort" line replaced, or added at the end.
fn with_list(text: &str, ids: &[String]) -> String {
    let prefix = format!("{LIST_NAME}:");
    let line: String = ids.iter().fold(prefix.clone(), |line, id| line + id + ";");
    let mut lines: Vec<&str> = text
        .lines()
        .filter(|existing| !existing.starts_with(&prefix))
        .collect();
    lines.push(&line);
    lines.join("\n") + "\n"
}

fn file_path(paths: &GamePaths) -> Option<PathBuf> {
    Some(paths.config_dir.as_deref()?.join("Lua").join(FILE_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn keeps_the_players_lists_and_replaces_its_own() {
        let text = "!fav!:\nmine:TestA;TestB;\nOxisort:Old;\n";
        let updated = with_list(text, &ids(&["TestA", "Test With Spaces"]));
        assert_eq!(
            updated,
            "!fav!:\nmine:TestA;TestB;\nOxisort:TestA;Test With Spaces;\n"
        );
    }

    #[test]
    fn creates_the_file_when_the_game_never_wrote_one() {
        let tmp = TempDir::new("zomboid-game-lists");
        let paths =
            crate::paths_for_game(tmp.path().join("game"), Some(tmp.path().join("Zomboid")));
        write(&paths, &ids(&["TestA"])).expect("writes");
        let file = tmp.path().join("Zomboid").join("Lua").join(FILE_NAME);
        let text = fs::read_to_string(file).expect("file");
        assert_eq!(text, "Oxisort:TestA;\n");
    }
}
