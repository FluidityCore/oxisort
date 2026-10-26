use oxisort_core::Replacement;
use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::replacements::{self, ModReplacement, ReplacementsInfo};
use crate::state::AppState;
use crate::steam_workshop;
use crate::url;

/// When the replacements database was downloaded, or `None` if it never was.
#[tauri::command]
#[specta::specta]
pub async fn replacements_info(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<ReplacementsInfo>, CommandError> {
    let cached = load_cached(&state, game_id).await?;
    Ok(cached.map(|(found, at)| info(&found, at)))
}

/// Downloads the game's replacements database and caches it.
#[tauri::command]
#[specta::specta]
pub async fn update_replacements(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ReplacementsInfo, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    let found = tauri::async_runtime::spawn_blocking(move || {
        replacements::update(&base, &game_id, adapter.as_ref())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(info(&found, now_secs()))
}

/// The scanned mods that have a replacement in the cached database. Needs a
/// scanned game; empty if the database was never downloaded.
#[tauri::command]
#[specta::specta]
pub async fn list_replacements(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<ModReplacement>, CommandError> {
    let mods = state.with_game(&game_id, |game| game.mods.clone())?;
    let cached = load_cached(&state, game_id).await?;
    Ok(cached.map_or_else(Vec::new, |(found, _)| {
        replacements::outdated_mods(&mods, &found)
    }))
}

/// Opens the Workshop page of the replacement suggested for a scanned mod.
#[tauri::command]
#[specta::specta]
pub async fn open_replacement_page(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    state.with_game(&game_id, |_| ())?;
    let cached = load_cached(&state, game_id).await?;
    let remote_id = cached
        .and_then(|(found, _)| replacements::find(&found, &mod_id).cloned())
        .and_then(|entry| entry.remote_id)
        .filter(|id| id.chars().all(|c| c.is_ascii_digit()))
        .ok_or_else(|| CommandError::Unavailable(format!("{mod_id} has no replacement page")))?;
    url::open_url(&app, &steam_workshop::page_url(&remote_id))
}

async fn load_cached(
    state: &State<'_, AppState>,
    game_id: String,
) -> Result<Option<(Vec<Replacement>, u64)>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        replacements::load(&base, &game_id, adapter.as_ref())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

fn info(found: &[Replacement], downloaded_at: u64) -> ReplacementsInfo {
    ReplacementsInfo {
        downloaded_at,
        count: u32::try_from(found.len()).unwrap_or(u32::MAX),
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}
