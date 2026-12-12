//! The game's other mod lists (its saves' and servers'), read and written only
//! when picked from those the adapter finds: never any other file.

use std::path::Path;

use oxisort_core::{GameAdapter, GamePaths, Mod, OtherList};

use crate::error::CommandError;
use crate::saves;

/// The save or server `target` names: its file, as listed, or its name when
/// no other list has that name.
pub fn find(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    target: &str,
) -> Result<OtherList, CommandError> {
    let lists = adapter.other_lists(paths);
    if let Some(found) = lists.iter().find(|list| list.path == Path::new(target)) {
        return Ok(found.clone());
    }
    let mut named: Vec<OtherList> = lists
        .into_iter()
        .filter(|list| list.name == target)
        .collect();
    match named.len() {
        1 => Ok(named.remove(0)),
        0 => Err(CommandError::Unavailable(format!(
            "{target} isn't one of the game's saves or servers"
        ))),
        count => Err(CommandError::Unavailable(format!(
            "{count} saves or servers are named {target}: give its path"
        ))),
    }
}

/// The mod ids `list` names, in its order.
pub fn read(adapter: &dyn GameAdapter, list: &OtherList) -> Result<Vec<String>, CommandError> {
    Ok(saves::read_save_list(&list.path, adapter)?
        .iter()
        .map(|id| adapter.canonical_mod_id(id))
        .collect())
}

/// Writes `ids` into `list` after backing it up; `mods` are the installed
/// ones. Returns the entries it kept that no installed mod provides.
pub fn write(
    adapter: &dyn GameAdapter,
    list: &OtherList,
    ids: &[String],
    mods: &[Mod],
) -> Result<Vec<String>, CommandError> {
    let ids = adapter.mod_list_ids(ids, mods);
    Ok(adapter.write_other_list(&list.path, &ids, mods)?)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use oxisort_rimworld::RimWorld;
    use oxisort_zomboid::Zomboid;

    use super::*;

    const SAVE: &str = "VERSION = 1,\n\nmods\n{\n    mod = TestOld,\n}\n";

    /// A Zomboid user folder with a save and a server named alike, and a
    /// server of its own name.
    fn user_folder(name: &str) -> (PathBuf, GamePaths) {
        let dir = std::env::temp_dir().join(format!("oxisort-other-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (file, text) in [
            ("Saves/Sandbox/test/mods.txt", SAVE),
            ("Server/test.ini", "Mods=TestOld\r\n"),
            ("Server/only.ini", "Mods=TestOld;\\TestOther\r\n"),
            ("mods/default.txt", SAVE),
        ] {
            fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
            fs::write(dir.join(file), text).unwrap();
        }
        let paths = oxisort_zomboid::paths_for_game(dir.join("game"), Some(dir.clone()));
        (dir, paths)
    }

    #[test]
    fn a_list_is_found_by_its_file_or_by_a_name_only_it_has() {
        let (dir, paths) = user_folder("find");
        let server = dir.join("Server/only.ini");
        let by_path = find(&Zomboid, &paths, &server.display().to_string()).unwrap();
        assert_eq!(by_path.path, server);
        assert_eq!(find(&Zomboid, &paths, "only").unwrap(), by_path);
        assert_eq!(read(&Zomboid, &by_path).unwrap(), ["TestOld", "TestOther"]);
        let twice = find(&Zomboid, &paths, "test");
        assert!(matches!(twice, Err(CommandError::Unavailable(m)) if m.contains("2 saves")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn files_that_are_not_listed_are_refused() {
        let (dir, paths) = user_folder("refused");
        let main_list = dir.join("mods/default.txt").display().to_string();
        assert!(matches!(
            find(&Zomboid, &paths, &main_list),
            Err(CommandError::Unavailable(_))
        ));
        assert!(find(&RimWorld, &paths, "test").is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn writing_backs_up_the_list_and_reads_back() {
        let (dir, paths) = user_folder("write");
        let save = dir
            .join("Saves/Sandbox/test/mods.txt")
            .display()
            .to_string();
        let list = find(&Zomboid, &paths, &save).unwrap();
        let ids = vec!["TestA".to_string(), "Test B".into()];
        assert!(write(&Zomboid, &list, &ids, &[]).unwrap().is_empty());
        assert_eq!(read(&Zomboid, &list).unwrap(), ids);
        let files = fs::read_dir(dir.join("Saves/Sandbox/test"))
            .unwrap()
            .count();
        assert_eq!(files, 2, "the list and its backup");
        fs::remove_dir_all(dir).unwrap();
    }
}
