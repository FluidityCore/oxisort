//! Duplicated ids resolve to the first scanned copy, like the UI and the sorter.

use std::path::PathBuf;

use oxisort_core::{GameId, GamePaths, Mod, ModId};
use oxisort_lib::state::LoadedGame;

fn copy(id: &str, source: &str, requires: &[&str]) -> Mod {
    Mod {
        id: ModId::new(GameId::new("testgame"), id),
        name: format!("{id} ({source})"),
        version: None,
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

#[test]
fn select_uses_the_first_copy_of_a_duplicated_id() {
    let game = LoadedGame {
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
    };

    let selected = game.select(&["test.mod.a".into(), "test.mod.b".into()]);
    assert_eq!(selected.len(), 2);
    assert_eq!(selected[0].source, "local");
    assert_eq!(selected[0].requires, ["test.mod.b"]);
}
