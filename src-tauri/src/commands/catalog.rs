use std::sync::Arc;

use tauri::{AppHandle, State};

use crate::catalog::{self, BlacklistedMod, Catalog, CatalogEntry, CatalogStatus};
use crate::error::CommandError;
use crate::state::AppState;
use crate::steam_workshop;
use crate::translations::{self, InstalledTranslations};
use crate::url::open_url;

/// The game's catalog: the one in memory, else the cached download (parsed off
/// the main thread), else `None` if it was never downloaded.
async fn loaded(
    state: &State<'_, AppState>,
    game_id: &str,
) -> Result<Option<Arc<Catalog>>, CommandError> {
    if let Some(found) = state.catalog(game_id)? {
        return Ok(Some(found));
    }
    let adapter = state.adapter(game_id)?;
    let base = state.config_dir.clone();
    let id = game_id.to_string();
    let cached =
        tauri::async_runtime::spawn_blocking(move || catalog::load(&base, &id, adapter.as_ref()))
            .await
            .map_err(|error| CommandError::Internal(error.to_string()))??;
    let Some(cached) = cached.map(Arc::new) else {
        return Ok(None);
    };
    state.store_catalog(game_id, Arc::clone(&cached))?;
    Ok(Some(cached))
}

/// Age and size of the game's cached catalog, or `None` if it was never downloaded.
#[tauri::command]
#[specta::specta]
pub async fn catalog_status(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<CatalogStatus>, CommandError> {
    Ok(loaded(&state, &game_id).await?.map(|found| found.status()))
}

/// Downloads the game's catalog, caches it and uses it from now on.
#[tauri::command]
#[specta::specta]
pub async fn update_catalog(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<CatalogStatus, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    let id = game_id.clone();
    let fresh =
        tauri::async_runtime::spawn_blocking(move || catalog::update(&base, &id, adapter.as_ref()))
            .await
            .map_err(|error| CommandError::Internal(error.to_string()))??;
    let status = fresh.status();
    state.store_catalog(&game_id, Arc::new(fresh))?;
    Ok(status)
}

/// What the catalog knows about each of `mod_ids` (installed or not): their
/// names and remote ids. Empty when there is no usable catalog.
#[tauri::command]
#[specta::specta]
pub async fn catalog_entries(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<Vec<CatalogEntry>, CommandError> {
    let found = loaded(&state, &game_id).await.ok().flatten();
    Ok(found
        .map(|found| found.entries(&mod_ids))
        .unwrap_or_default())
}

/// The Workshop items among `workshop_ids` that the catalog advises against
/// downloading. Empty when there is no usable catalog.
#[tauri::command]
#[specta::specta]
pub async fn blacklisted_mods(
    state: State<'_, AppState>,
    game_id: String,
    workshop_ids: Vec<String>,
) -> Result<Vec<BlacklistedMod>, CommandError> {
    let found = loaded(&state, &game_id).await.ok().flatten();
    Ok(found
        .map(|found| found.blacklisted(&workshop_ids))
        .unwrap_or_default())
}

/// Opens the Workshop page of a mod the catalog lists, by mod id: the UI never
/// supplies a URL.
#[tauri::command]
#[specta::specta]
pub fn open_catalog_page(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let remote_id = state
        .catalog(&game_id)?
        .and_then(|found| found.by_mod_id(&mod_id).map(|item| item.remote_id.clone()))
        .filter(|_| adapter.steam_app_id().is_some())
        .ok_or_else(|| CommandError::Unavailable(format!("{mod_id} has no Workshop page")))?;
    open_url(&app, &steam_workshop::page_url(&remote_id))
}

/// The installed translation mods and the installed mods they translate, or
/// `CatalogNeeded` if the game's catalog was never downloaded. Needs a scanned game.
#[tauri::command]
#[specta::specta]
pub async fn installed_translations(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<InstalledTranslations, CommandError> {
    let Some(catalog) = loaded(&state, &game_id).await? else {
        return Ok(InstalledTranslations::CatalogNeeded);
    };
    let adapter = state.adapter(&game_id)?;
    let (paths, mod_ids) = state.with_game(&game_id, |game| {
        let ids: Vec<String> = game.mods.iter().map(|found| found.id.id.clone()).collect();
        (game.paths.clone(), ids)
    })?;
    let pairs = tauri::async_runtime::spawn_blocking(move || {
        let installed = adapter.installed_remote_versions(&paths)?;
        Ok::<_, CommandError>(translations::find(&mod_ids, &installed, &catalog))
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(InstalledTranslations::Found(pairs))
}
