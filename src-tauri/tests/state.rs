//! Duplicated ids resolve to the first scanned copy, like the UI and the sorter.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use oxisort_core::{GameId, GamePaths, Mod, ModId};
use oxisort_lib::folder_stats::FolderStats;
use oxisort_lib::state::{AppState, LoadedGame, StatsLookup};

fn copy(id: &str, source: &str, requires: &[&str]) -> Mod {
    Mod {
        id: ModId::new(GameId::new("testgame"), id),
        name: format!("{id} ({source})"),
        version: None,
        description: None,
        summary: None,
        url: None,
        preview: None,
        authors: Vec::new(),
        path: PathBuf::from(source).join(id),
        source: source.into(),
        supported_versions: Vec::new(),
        requires: requires
            .iter()
            .map(|r| oxisort_core::Dependency::required(*r))
            .collect(),
        alternatives: Default::default(),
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
    assert_eq!(
        selected[0].requires,
        [oxisort_core::Dependency::required("test.mod.b")]
    );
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

#[test]
fn preview_url_and_folders_come_from_the_first_copy() {
    let mut game = game_with_duplicate();
    game.mods[0].preview = Some(PathBuf::from("local/preview.png"));
    game.mods[0].url = Some("https://example.test/a".into());
    game.mods[2].preview = Some(PathBuf::from("workshop/preview.png"));
    assert_eq!(
        game.mod_preview("test.mod.a"),
        Some(PathBuf::from("local/preview.png"))
    );
    assert_eq!(game.mod_preview("test.mod.b"), None);
    assert_eq!(game.mod_preview("not.scanned"), None);
    assert_eq!(
        game.mod_url("test.mod.a").as_deref(),
        Some("https://example.test/a")
    );
    assert_eq!(game.mod_url("test.mod.b"), None);
    let folders = game.folders_by_id();
    assert_eq!(folders.len(), 2);
    assert_eq!(
        folders[0],
        ("test.mod.a".into(), PathBuf::from("local/test.mod.a"))
    );
}

fn stats(bytes: u64) -> Arc<HashMap<String, FolderStats>> {
    let found = FolderStats {
        size: bytes,
        modified: Some(1_700_000_000),
        remote_updated: None,
    };
    Arc::new(HashMap::from([("test.mod.a".to_string(), found)]))
}

fn cached(state: &AppState) -> Option<u64> {
    match state.cached_stats("testgame").unwrap() {
        StatsLookup::Cached(found) => found.get("test.mod.a").map(|found| found.size),
        StatsLookup::Missing { .. } => None,
    }
}

fn missing_scan(state: &AppState) -> u64 {
    match state.cached_stats("testgame").unwrap() {
        StatsLookup::Missing { scan } => scan,
        StatsLookup::Cached(_) => panic!("stats should not be cached"),
    }
}

#[test]
fn folder_stats_are_cached_until_the_next_scan() {
    let state = AppState::new(PathBuf::from("config"));
    state.store("testgame", game_with_duplicate()).unwrap();
    let scan = missing_scan(&state);
    state.store_stats("testgame", scan, stats(10)).unwrap();
    assert_eq!(cached(&state), Some(10));

    state.store("testgame", game_with_duplicate()).unwrap();
    assert_eq!(cached(&state), None);
}

#[test]
fn stats_computed_before_a_rescan_are_dropped() {
    let state = AppState::new(PathBuf::from("config"));
    state.store("testgame", game_with_duplicate()).unwrap();
    let stale = missing_scan(&state);
    state.store("testgame", game_with_duplicate()).unwrap();
    state.store_stats("testgame", stale, stats(10)).unwrap();
    assert_eq!(cached(&state), None);
}
