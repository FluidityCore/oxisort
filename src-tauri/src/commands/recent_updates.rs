//! Mods recently updated on the Workshop: how many days count as recent, and
//! the change notes of a mod.

use oxisort_core::RemoteVersion;
use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::settings::{self, GameSettings};
use crate::state::AppState;
use crate::steam_workshop;
use crate::url::open_url;

/// Saves how many days back a mod counts as recently updated.
#[tauri::command]
#[specta::specta]
pub fn set_recent_update_days(
    state: State<'_, AppState>,
    game_id: String,
    days: u32,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    current.recent_update_days = Some(days);
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}

/// Opens the Workshop change notes of an installed mod that comes from the
/// Workshop. Needs a scanned game.
#[tauri::command]
#[specta::specta]
pub async fn open_workshop_changelog(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    let versions =
        tauri::async_runtime::spawn_blocking(move || adapter.installed_remote_versions(&paths))
            .await
            .map_err(|error| CommandError::Internal(error.to_string()))??;
    let remote_id = remote_id_of(&versions, &mod_id)
        .ok_or_else(|| CommandError::Unavailable(format!("{mod_id} has no Workshop page")))?;
    open_url(&app, &steam_workshop::changelog_url(remote_id))
}

fn remote_id_of<'a>(versions: &'a [RemoteVersion], mod_id: &str) -> Option<&'a str> {
    versions
        .iter()
        .find(|version| version.mod_id == mod_id)
        .map(|version| version.remote_id.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(mod_id: &str, remote_id: &str) -> RemoteVersion {
        RemoteVersion {
            mod_id: mod_id.into(),
            remote_id: remote_id.into(),
            local_updated: 0,
        }
    }

    #[test]
    fn finds_the_remote_id_of_an_installed_mod() {
        let versions = [version("a.mod", "111"), version("b.mod", "222")];
        assert_eq!(remote_id_of(&versions, "b.mod"), Some("222"));
        assert_eq!(remote_id_of(&versions, "c.mod"), None);
    }
}
