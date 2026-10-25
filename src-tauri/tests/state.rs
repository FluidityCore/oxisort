//! Duplicated ids resolve to the first scanned copy, like the UI and the sorter.

use std::path::PathBuf;

use oxisort_core::{GameId, GamePaths, Mod, ModId};
use oxisort_lib::state::LoadedGame;

fn copy(id: &str, source: &str, requires: &[&str]) -> Mod {
    Mod {
        id: ModId::new(GameId::new("testgame"), id),
        name: format!("{id} ({source})"),
        version: None,
        description: None,
        url: None,
        preview: None,
        authors: Vec::new(),
        path: PathBuf::from(source).join(id),
        source: source.into(),
        supported_versions: Vec::new(),
        requires: requires.iter().map(|r| r.to_string()).collect(),
        load_after: Vec::new(),
        load_before: Vec::new(),
        incompatible_with: Vec::new(),
        extra: serde_json::Value::Null,
    }
}

/// `test.mod.a` is installed twice: locally first, then from the Workshop.
fn game_with_duplicate() -> LoadedGame {
    LoadedGame {
        paths: GamePaths {
            game_dir: PathBuf::from("game"),
            mod_roots: Vec::new(),
            config_dir: None,
        },
        mods: vec![
            copy("test.mod.a", "local", &["test.mod.b"]),
            copy("test.mod.b", "local", &[]),
            copy("test.mod.a", "workshop", &[]),
        ],
        version: None,
        rules: None,
    }
}

#[test]
fn select_uses_the_first_copy_of_a_duplicated_id() {
    let selected = game_with_duplicate().select(&["test.mod.a".into(), "test.mod.b".into()]);
    assert_eq!(selected.len(), 2);
    assert_eq!(selected[0].source, "local");
    assert_eq!(selected[0].requires, ["test.mod.b"]);
}

#[test]
fn mod_folder_is_the_first_copy_and_only_for_scanned_mods() {
    let game = game_with_duplicate();
    assert_eq!(
        game.mod_folder("test.mod.a"),
        Some(PathBuf::from("local").join("test.mod.a"))
    );
    assert_eq!(game.mod_folder("not.scanned"), None);
}
