use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::state::AppState;
use crate::workshop_browser::{self, ToolbarLabels};
use crate::workshop_downloads;

/// Opens the game's Workshop in its own window, where the user can browse and
/// subscribe, or brings the open one to the front.
///
/// Async on purpose: on Windows, building a webview window from a synchronous
/// command runs on the main thread and deadlocks the new webview (it stays blank).
#[tauri::command]
#[specta::specta]
pub async fn open_workshop_browser(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    labels: ToolbarLabels,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    // With no search text, the search page lists the game's whole Workshop.
    let url = adapter
        .mod_search_url("")
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} has no Workshop")))?;
    let title = format!("Workshop - {}", adapter.display_name());
    workshop_browser::open(&app, &game_id, &title, &url, &labels)
}

/// The items to subscribe to for a Workshop page: the children of a
/// collection, or the item itself.
#[tauri::command]
#[specta::specta]
pub async fn workshop_item_ids(item_id: String) -> Result<Vec<String>, CommandError> {
    if !workshop_browser::is_item_id(&item_id) {
        return Err(CommandError::Unavailable(format!(
            "{item_id} isn't a Workshop item id"
        )));
    }
    let resolved =
        tauri::async_runtime::spawn_blocking(move || workshop_downloads::resolve(&item_id))
            .await
            .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(resolved.ids)
}
