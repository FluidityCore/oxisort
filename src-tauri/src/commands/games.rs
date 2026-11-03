use std::path::Path;

use oxisort_core::GameAdapter;
use serde::Serialize;
use tauri::State;

use crate::commands::settings::GameInfo;
use crate::error::CommandError;
use crate::instances;
use crate::settings::{self, AppSettings};
use crate::state::AppState;

#[derive(Debug, Clone, Copy, serde::Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum GameArtKind {
    Hero,
    Logo,
}

/// Reads only artwork discovered in the local Steam cache.
#[tauri::command]
#[specta::specta]
pub async fn game_art(
    state: State<'_, AppState>,
    game_id: String,
    kind: GameArtKind,
) -> Result<super::details::RawBytes, CommandError> {
    let app_id = state
        .adapter(&game_id)?
        .steam_app_id()
        .ok_or_else(|| CommandError::Unavailable("this game has no Steam artwork".into()))?;
    tauri::async_runtime::spawn_blocking(move || read_art(app_id, kind))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

fn read_art(app_id: u32, kind: GameArtKind) -> Result<super::details::RawBytes, CommandError> {
    use oxisort_steam::art::{ArtKind, library_art};
    let kind = match kind {
        GameArtKind::Hero => ArtKind::Hero,
        GameArtKind::Logo => ArtKind::Logo,
    };
    let path = oxisort_steam::steam_roots()
        .iter()
        .find_map(|root| library_art(root, app_id, kind))
        .ok_or_else(|| CommandError::Unavailable("no local Steam artwork".into()))?;
    std::fs::read(path)
        .map(super::details::RawBytes)
        .map_err(|error| CommandError::File(error.to_string()))
}

/// A registered game, as listed in the game selector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct GameEntry {
    #[serde(flatten)]
    pub info: GameInfo,
    /// Whether the game's folders resolve, the same way a scan finds them.
    pub detected: bool,
    /// Includes the Default instance.
    pub instance_count: u32,
}

/// Every registered game, in registry order, with whether it was found.
#[tauri::command]
#[specta::specta]
pub async fn list_games(state: State<'_, AppState>) -> Result<Vec<GameEntry>, CommandError> {
    let adapters = state.adapters();
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        adapters
            .iter()
            .map(|adapter| entry(adapter.as_ref(), &base))
            .collect()
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))
}

/// The game the user last picked, unless it is no longer registered.
#[tauri::command]
#[specta::specta]
pub fn selected_game(state: State<'_, AppState>) -> Option<String> {
    selection(&state)
}

/// Remembers `game_id` as the selected game across restarts.
#[tauri::command]
#[specta::specta]
pub fn select_game(state: State<'_, AppState>, game_id: String) -> Result<(), CommandError> {
    select(&state, game_id)
}

fn entry(adapter: &dyn GameAdapter, base: &Path) -> GameEntry {
    let info = GameInfo::of(adapter);
    let detected = settings::resolve_paths(adapter, &settings::load(base, &info.id)).is_ok();
    let instance_count = instances::list(base, &info.id).len() as u32;
    GameEntry {
        info,
        detected,
        instance_count,
    }
}

fn selection(state: &AppState) -> Option<String> {
    settings::load_app(&state.config_dir)
        .selected_game
        .filter(|id| state.adapter(id).is_ok())
}

fn select(state: &AppState, game_id: String) -> Result<(), CommandError> {
    state.adapter(&game_id)?;
    instances::mark_used(&state.config_dir, &game_id)?;
    let settings = AppSettings {
        selected_game: Some(game_id),
        ..settings::load_app(&state.config_dir)
    };
    settings::save_app(&state.config_dir, &settings)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::settings::GameSettings;
    use crate::test_support::{EXAMPLE_ID, EXAMPLE_NAME, example_state};

    fn temp_config_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-games-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn instance_count_includes_default_and_only_the_games_instances() {
        let dir = temp_config_dir("instance-count");
        let state = example_state(dir.clone());
        let adapter = state.adapters().remove(0);
        assert_eq!(entry(adapter.as_ref(), &dir).instance_count, 1);
        instances::create(&dir, EXAMPLE_ID, "Work", &instances::Seed::Empty).unwrap();
        instances::create(&dir, "other", "Play", &instances::Seed::Empty).unwrap();
        assert_eq!(entry(adapter.as_ref(), &dir).instance_count, 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn selecting_updates_last_use_for_default_and_named_instances() {
        let dir = temp_config_dir("last-use");
        let state = example_state(dir.clone());
        let named = instances::create(&dir, EXAMPLE_ID, "Work", &instances::Seed::Empty).unwrap();
        for key in [EXAMPLE_ID, named.key.as_str()] {
            assert_eq!(instances::last_used(&dir, key), None);
            select(&state, key.into()).unwrap();
            let first = instances::last_used(&dir, key).unwrap();
            assert!(first.ends_with('Z'));
            settings::write_json(
                &dir.join(key).join("last-used.json"),
                &"1970-01-01T00:00:00Z",
            )
            .unwrap();
            select(&state, key.into()).unwrap();
            assert!(instances::last_used(&dir, key).unwrap() >= first);
            assert_eq!(selection(&state).as_deref(), Some(key));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn registry_lists_every_adapter_in_order() {
        let state = AppState::new(temp_config_dir("registry"));
        let ids: Vec<String> = state
            .adapters()
            .iter()
            .map(|adapter| adapter.id().as_str().to_string())
            .collect();
        let unique: HashSet<&String> = ids.iter().collect();
        assert!(!ids.is_empty());
        assert_eq!(unique.len(), ids.len());
        assert!(ids.iter().all(|id| state.adapter(id).is_ok()));
    }

    #[test]
    fn a_game_with_an_invalid_folder_is_listed_as_not_detected() {
        let dir = temp_config_dir("undetected");
        let missing = GameSettings {
            game_dir: Some(dir.join("no-such-folder")),
            ..GameSettings::default()
        };
        settings::save(&dir, EXAMPLE_ID, &missing).expect("save settings");
        let state = example_state(dir.clone());

        let adapters = state.adapters();
        let listed = entry(adapters[0].as_ref(), &dir);

        assert_eq!(listed.info.id, EXAMPLE_ID);
        assert_eq!(listed.info.name, EXAMPLE_NAME);
        assert!(!listed.detected);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_selected_game_round_trips() {
        let dir = temp_config_dir("roundtrip");
        let state = example_state(dir.clone());
        assert_eq!(selection(&state), None);

        select(&state, EXAMPLE_ID.into()).expect("select");

        assert_eq!(selection(&state).as_deref(), Some(EXAMPLE_ID));
        assert!(dir.join("app.json").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unknown_game_cannot_be_selected() {
        let dir = temp_config_dir("unknown");
        let state = example_state(dir.clone());

        let result = select(&state, "nope".into());

        assert!(matches!(result, Err(CommandError::UnknownGame(id)) if id == "nope"));
        assert_eq!(selection(&state), None);
        assert!(!dir.join("app.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_saved_game_that_is_no_longer_registered_is_ignored() {
        let dir = temp_config_dir("stale");
        let stale = AppSettings {
            selected_game: Some("removed".into()),
            ..AppSettings::default()
        };
        settings::save_app(&dir, &stale).expect("save app settings");
        let state = example_state(dir.clone());

        assert_eq!(selection(&state), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unreadable_app_settings_fall_back_to_no_selection() {
        let dir = temp_config_dir("corrupt");
        fs::create_dir_all(&dir).expect("create dir");
        fs::write(dir.join("app.json"), "{ not json").expect("write");
        let state = example_state(dir.clone());

        assert_eq!(selection(&state), None);
        let _ = fs::remove_dir_all(&dir);
    }
}
