use std::sync::Arc;

use tauri::State;

use crate::database_update::{self, DatabasesUpdate};
use crate::error::CommandError;
use crate::state::AppState;

/// Updates every database the game has from its configured source, all at
/// once. A database that fails is reported in the result, not as an error, so
/// the others still update. Rescan to apply new community rules.
#[tauri::command]
#[specta::specta]
pub async fn update_databases(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<DatabasesUpdate, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    let id = game_id.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        database_update::update_all(&base, &id, adapter.as_ref())
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?;
    if let Some(fresh) = outcome.catalog {
        state.store_catalog(&game_id, Arc::new(fresh))?;
    }
    Ok(outcome.report)
}
