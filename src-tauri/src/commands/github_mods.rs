use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::github_mods::{Env, GithubMod, GithubUpdate, UpdateReport};
use crate::github_releases::{self, Release};
use crate::state::AppState;

/// The releases of a GitHub repository.
#[derive(Debug, Serialize, specta::Type)]
pub struct GithubReleases {
    /// `owner/name`.
    pub repo: String,
    /// Newest first.
    pub releases: Vec<Release>,
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// The releases (with a zip asset) of the repository a GitHub URL or an
/// `owner/name` names.
#[tauri::command]
#[specta::specta]
pub async fn github_releases(repo: String) -> Result<GithubReleases, CommandError> {
    blocking(move || {
        let repo = github_releases::parse_repo(&repo)?;
        let releases = github_releases::fetch_releases(&repo)?;
        Ok(GithubReleases {
            repo: repo.slug(),
            releases,
        })
    })
    .await
}

/// The mods installed from GitHub releases that are still installed.
#[tauri::command]
#[specta::specta]
pub fn github_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<GithubMod>, CommandError> {
    Ok(Env::new(&state, &game_id)?.list())
}

/// Installs a release of a repository as a new mod; returns the mod's folder name.
#[tauri::command]
#[specta::specta]
pub async fn github_install_release(
    state: State<'_, AppState>,
    game_id: String,
    repo: String,
    tag: String,
    asset: String,
) -> Result<String, CommandError> {
    let env = Env::new(&state, &game_id)?;
    blocking(move || env.install(&repo, &tag, &asset)).await
}

/// Replaces an installed mod with another release of its repository; the old
/// folder goes to the recycle bin.
#[tauri::command]
#[specta::specta]
pub async fn github_switch_release(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
    tag: String,
    asset: String,
) -> Result<(), CommandError> {
    let env = Env::new(&state, &game_id)?;
    blocking(move || env.switch(&mod_id, &tag, &asset)).await
}

/// The installed mods that have a newer release.
#[tauri::command]
#[specta::specta]
pub async fn github_check_updates(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<GithubUpdate>, CommandError> {
    let env = Env::new(&state, &game_id)?;
    blocking(move || env.check_updates()).await
}

/// Updates the mods with these ids to their latest release.
#[tauri::command]
#[specta::specta]
pub async fn github_update_mods(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<UpdateReport, CommandError> {
    let env = Env::new(&state, &game_id)?;
    blocking(move || Ok(env.update(&mod_ids))).await
}

/// Updates the mods that have automatic updates on.
#[tauri::command]
#[specta::specta]
pub async fn github_auto_update(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<UpdateReport, CommandError> {
    let env = Env::new(&state, &game_id)?;
    blocking(move || Ok(env.auto_update())).await
}

/// Turns automatic updates of a mod on or off.
#[tauri::command]
#[specta::specta]
pub fn github_set_auto_update(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
    enabled: bool,
) -> Result<(), CommandError> {
    Env::new(&state, &game_id)?.set_auto_update(&mod_id, enabled)
}
