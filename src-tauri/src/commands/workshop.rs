use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::link_lists;
use crate::state::AppState;
use crate::workshop_browser;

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
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    // With no search text, the search page lists the game's whole Workshop.
    let url = adapter
        .mod_search_url("")
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} has no Workshop")))?;
    let title = format!("Workshop - {}", adapter.display_name());
    workshop_browser::open(&app, &game_id, &title, &url)
}

/// The items to subscribe to for a Workshop page: the children of a
/// collection, or the item itself.
#[tauri::command]
#[specta::specta]
pub async fn workshop_item_ids(item_id: String) -> Result<Vec<String>, CommandError> {
    if item_id.is_empty() || !item_id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(CommandError::Unavailable(format!(
            "{item_id} isn't a Workshop item id"
        )));
    }
    let id = item_id.clone();
    let children = tauri::async_runtime::spawn_blocking(move || link_lists::fetch_collection(&id))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?;
    expand(item_id, children)
}

/// Steam answers "unavailable" for ids that aren't collections, which are
/// then the single item to subscribe to.
fn expand(
    item_id: String,
    children: Result<Vec<String>, CommandError>,
) -> Result<Vec<String>, CommandError> {
    match children {
        Ok(children) if !children.is_empty() => Ok(children),
        Ok(_) | Err(CommandError::Unavailable(_)) => Ok(vec![item_id]),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn a_collection_expands_to_its_children() {
        let children = Ok(ids(&["1", "2"]));
        assert_eq!(expand("9".into(), children).ok(), Some(ids(&["1", "2"])));
    }

    #[test]
    fn anything_that_is_not_a_collection_is_one_item() {
        let unavailable = Err(CommandError::Unavailable("not a collection".into()));
        assert_eq!(expand("9".into(), unavailable).ok(), Some(ids(&["9"])));
        assert_eq!(expand("9".into(), Ok(Vec::new())).ok(), Some(ids(&["9"])));
    }

    #[test]
    fn network_errors_are_not_hidden() {
        let offline = Err(CommandError::Network("offline".into()));
        assert!(matches!(
            expand("9".into(), offline),
            Err(CommandError::Network(_))
        ));
    }
}
