use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, GameTerms};
use serde::Serialize;
use tauri::State;

use crate::appearance::Appearance;
use crate::database_source::{self, Database, DatabaseSource};
use crate::diagnostic_log;
use crate::error::CommandError;
use crate::settings::{self, AppSettings, GameSettings};
use crate::state::AppState;

/// What the UI shows to identify a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct GameInfo {
    pub id: String,
    pub name: String,
    /// Whether the game is on Steam, so it can be launched through it.
    pub steam: bool,
    /// Whether the game's textures can be optimized.
    pub textures: bool,
    pub private_data: bool,
    /// Whether the game keeps other mod lists (saves, servers) the list can be saved into.
    pub other_lists: bool,
    /// Whether mods can conflict over files the game merges by path.
    pub file_conflicts: bool,
    /// Whether the game can test the mod list by itself (see `test_mod_list`).
    pub list_probe: bool,
    /// Whether the game decides the load order, so the user only enables and
    /// disables mods (see `GameAdapter::game_decides_order`).
    pub fixed_order: bool,
    /// Whether mods can be searched and installed from the game's official
    /// mod portal (see `portal_search`).
    pub mod_portal: bool,
    /// How the game names a mod's manifest and id, for the UI's wording.
    pub terms: GameTerms,
    /// The databases the game has its own source for; Settings shows the
    /// others only once the user gives them a source.
    pub databases: Vec<Database>,
}

impl GameInfo {
    pub fn of(adapter: &dyn GameAdapter) -> Self {
        let private_data = adapter
            .instance_data(std::path::Path::new("data"))
            .is_some();
        Self {
            id: adapter.id().as_str().to_string(),
            name: adapter.display_name().to_string(),
            steam: adapter.steam_app_id().is_some(),
            textures: adapter.texture_folder().is_some(),
            private_data,
            other_lists: adapter.other_list_filter().is_some(),
            file_conflicts: adapter.has_file_conflicts(),
            list_probe: adapter
                .list_probe()
                .is_some_and(|probe| private_data || !probe.needs_private_data()),
            fixed_order: adapter.game_decides_order(&[]).is_some(),
            mod_portal: adapter.has_mod_portal(),
            terms: adapter.terms(),
            databases: Database::offered_by(adapter),
        }
    }
}

#[tauri::command]
#[specta::specta]
pub fn game_info(state: State<'_, AppState>, game_id: String) -> Result<GameInfo, CommandError> {
    Ok(GameInfo::of(state.adapter(&game_id)?.as_ref()))
}

#[tauri::command]
#[specta::specta]
pub fn get_settings(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    Ok(settings::load(&state.config_dir, &game_id))
}

#[tauri::command]
#[specta::specta]
pub fn get_app_settings(state: State<'_, AppState>) -> AppSettings {
    settings::load_app(&state.config_dir)
}

#[tauri::command]
#[specta::specta]
pub fn set_start_on_games_screen(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<AppSettings, CommandError> {
    let mut current = settings::load_app(&state.config_dir);
    current.start_on_games_screen = enabled;
    settings::save_app(&state.config_dir, &current)?;
    Ok(current)
}

#[tauri::command]
#[specta::specta]
pub fn set_check_updates_on_start(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<AppSettings, CommandError> {
    let mut current = settings::load_app(&state.config_dir);
    current.check_updates_on_start = enabled;
    settings::save_app(&state.config_dir, &current)?;
    Ok(current)
}

#[tauri::command]
#[specta::specta]
pub fn set_check_mod_updates_on_start(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<AppSettings, CommandError> {
    let mut current = settings::load_app(&state.config_dir);
    current.check_mod_updates_on_start = enabled;
    settings::save_app(&state.config_dir, &current)?;
    Ok(current)
}

#[tauri::command]
#[specta::specta]
pub fn set_update_databases_on_start(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<AppSettings, CommandError> {
    let mut current = settings::load_app(&state.config_dir);
    current.update_databases_on_start = enabled;
    settings::save_app(&state.config_dir, &current)?;
    Ok(current)
}

#[tauri::command]
#[specta::specta]
pub fn set_watch_mod_folders(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<AppSettings, CommandError> {
    let mut current = settings::load_app(&state.config_dir);
    current.watch_mod_folders = enabled;
    settings::save_app(&state.config_dir, &current)?;
    Ok(current)
}

/// Turns the diagnostic log on or off. It applies at once, with no restart.
#[tauri::command]
#[specta::specta]
pub fn set_diagnostic_log(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<AppSettings, CommandError> {
    save_diagnostic_log(&state.config_dir, enabled)
}

fn save_diagnostic_log(base: &Path, enabled: bool) -> Result<AppSettings, CommandError> {
    let mut current = settings::load_app(base);
    current.diagnostic_log = enabled;
    settings::save_app(base, &current)?;
    diagnostic_log::apply(enabled);
    log::debug!("diagnostic log {}", if enabled { "on" } else { "off" });
    Ok(current)
}

/// Saves the interface language; `None` (or a blank one) follows the system's.
#[tauri::command]
#[specta::specta]
pub fn set_language(
    state: State<'_, AppState>,
    language: Option<String>,
) -> Result<AppSettings, CommandError> {
    let mut current = settings::load_app(&state.config_dir);
    current.language = language
        .map(|language| language.trim().to_string())
        .filter(|language| !language.is_empty());
    settings::save_app(&state.config_dir, &current)?;
    Ok(current)
}

/// Saves how the app looks (theme, colors, font and font size).
#[tauri::command]
#[specta::specta]
pub fn set_appearance(
    state: State<'_, AppState>,
    appearance: Appearance,
) -> Result<AppSettings, CommandError> {
    if !appearance.has_valid_accent() {
        return Err(CommandError::Unavailable(
            "the custom accent must be a #rrggbb color".into(),
        ));
    }
    let mut current = settings::load_app(&state.config_dir);
    current.appearance = appearance;
    settings::save_app(&state.config_dir, &current)?;
    Ok(current)
}

/// Sets (after checking it's really the game) or clears the manual game folder.
#[tauri::command]
#[specta::specta]
pub fn set_game_dir(
    state: State<'_, AppState>,
    game_id: String,
    game_dir: Option<String>,
) -> Result<GameSettings, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let game_dir = game_dir
        .map(|dir| PathBuf::from(dir.trim()))
        .filter(|dir| !dir.as_os_str().is_empty());
    if let Some(dir) = &game_dir {
        adapter.paths_from_game_dir(dir)?;
    }
    let mut current = settings::load(&state.config_dir, &game_id);
    current.game_dir = game_dir;
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// Saves how the game is started. Through Steam is refused for a game that isn't on Steam.
#[tauri::command]
#[specta::specta]
pub fn set_launch_options(
    state: State<'_, AppState>,
    game_id: String,
    launch_via_steam: bool,
    launch_args: String,
) -> Result<GameSettings, CommandError> {
    let adapter = state.adapter(&game_id)?;
    if launch_via_steam && adapter.steam_app_id().is_none() {
        return Err(CommandError::Unavailable(format!(
            "{} isn't on Steam",
            adapter.display_name()
        )));
    }
    let mut current = settings::load(&state.config_dir, &game_id);
    current.launch_via_steam = launch_via_steam && current.private_data_dir.is_none();
    current.launch_args =
        crate::separate_version::launch_options(adapter.as_ref(), &current, &launch_args);

    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// Saves whether sorting skips the review of the active mods' unmet dependencies.
#[tauri::command]
#[specta::specta]
pub fn set_skip_dependency_review(
    state: State<'_, AppState>,
    game_id: String,
    skip: bool,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.skip_dependency_review = skip;
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// Saves whether a requirement's alternatives stop counting as satisfying it.
#[tauri::command]
#[specta::specta]
pub fn set_ignore_alternative_dependencies(
    state: State<'_, AppState>,
    game_id: String,
    ignore: bool,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.ignore_alternative_dependencies = ignore;
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// Saves where a database comes from, after checking the URL or file.
#[tauri::command]
#[specta::specta]
pub fn set_database_source(
    state: State<'_, AppState>,
    game_id: String,
    database: Database,
    source: DatabaseSource,
) -> Result<GameSettings, CommandError> {
    let adapter = state.adapter(&game_id)?;
    database_source::validate(database, &source, adapter.as_ref())?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.set_source(database, source);
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{capture_logs, logged};

    #[test]
    fn the_ui_gets_the_games_own_names_for_its_manifest_and_mod_id() {
        let terms = GameInfo::of(&oxisort_zomboid::Zomboid).terms;
        assert_eq!(terms.manifest, "mod.info");
        assert_eq!(terms.id_field, "id");
    }

    #[test]
    fn the_diagnostic_log_setting_is_saved_and_moves_the_level_at_once() {
        capture_logs();
        let dir = std::env::temp_dir().join(format!("oxisort-diagnostic-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!settings::load_app(&dir).diagnostic_log);

        let saved = save_diagnostic_log(&dir, true).unwrap();
        assert!(saved.diagnostic_log && settings::load_app(&dir).diagnostic_log);
        log::debug!("detail with the option on");
        assert!(logged(log::Level::Debug, &["detail with the option on"]));

        let saved = save_diagnostic_log(&dir, false).unwrap();
        assert!(!saved.diagnostic_log && !settings::load_app(&dir).diagnostic_log);
        log::debug!("detail with the option off");
        log::warn!("warning with the option off");
        assert!(!logged(log::Level::Debug, &["detail with the option off"]));
        assert!(logged(log::Level::Warn, &["warning with the option off"]));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
