use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::error::CommandError;
use crate::folders::{self, Folder, FolderId};
use crate::state::AppState;

#[tauri::command]
#[specta::specta]
pub async fn list_folders(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<Folder>, CommandError> {
    folders::list(&state, &game_id)
}

#[tauri::command]
#[specta::specta]
pub async fn open_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    folder: FolderId,
) -> Result<(), CommandError> {
    let path = folders::path(&state, &game_id, &folder)?;
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
}

/// Opens the game's mod search page, including for mods that aren't installed.
#[tauri::command]
#[specta::specta]
pub fn open_mod_search(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let url = state
        .adapter(&game_id)?
        .mod_search_url(&mod_id)
        .ok_or_else(|| CommandError::Internal(format!("{game_id} has no mod search page")))?;
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|error| CommandError::File(format!("{url}: {error}")))
}

/// Opens a scanned mod's folder in the system file manager.
#[tauri::command]
#[specta::specta]
pub fn open_mod_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let folder = state
        .with_game(&game_id, |game| game.mod_folder(&mod_id))?
        .ok_or(CommandError::UnknownMod(mod_id))?;
    app.opener()
        .open_path(folder.to_string_lossy(), None::<&str>)
        .map_err(|error| CommandError::File(format!("{}: {error}", folder.display())))
}

/// Opens the web page a scanned mod declares. Only web pages: a mod's own
/// metadata must not be able to launch other kinds of links.
#[tauri::command]
#[specta::specta]
pub fn open_mod_url(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let url = state
        .with_game(&game_id, |game| game.mod_url(&mod_id))?
        .filter(|url| is_web_url(url))
        .ok_or_else(|| CommandError::Unavailable(format!("{mod_id} has no web page")))?;
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|error| CommandError::File(format!("{url}: {error}")))
}

/// Opens a link found in text the app only displays, such as a mod's
/// description. Only web pages, like [`open_mod_url`].
#[tauri::command]
#[specta::specta]
pub fn open_web_url(app: AppHandle, url: String) -> Result<(), CommandError> {
    if !is_web_url(&url) {
        return Err(CommandError::Unavailable(format!(
            "{url} is not a web page"
        )));
    }
    crate::url::open_url(&app, &url)
}

fn is_web_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_http_and_https_are_web_urls() {
        assert!(is_web_url("https://example.test/a"));
        assert!(is_web_url("HTTP://example.test"));
        assert!(!is_web_url("file:///C:/Windows/notepad.exe"));
        assert!(!is_web_url("steam://run/1"));
        assert!(!is_web_url("example.test"));
    }
}
