use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::thread;

use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::file_search::{
    Filters, Root, SearchEvent, SearchOptions, SearchScope, build_matcher, search,
};
use crate::folders::{self, FolderId};
use crate::state::{AppState, LoadedGame};
use crate::url;

/// What the search dialog can offer for a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct FileSearchInfo {
    /// Extension of the game's data files (without the dot), if it has them.
    pub data_extension: Option<String>,
    pub translations: bool,
    pub source: bool,
    pub textures: bool,
    /// Whether the game's config folder is known and exists.
    pub config_folder: bool,
}

#[tauri::command]
#[specta::specta]
pub fn file_search_info(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<FileSearchInfo, CommandError> {
    let layout = state.adapter(&game_id)?.search_layout();
    Ok(FileSearchInfo {
        data_extension: layout.data_extension.map(str::to_string),
        translations: layout.translations_folder.is_some(),
        source: layout.source_folder.is_some(),
        textures: layout.textures_folder.is_some(),
        config_folder: folders::path(&state, &game_id, &FolderId::Config).is_ok(),
    })
}

/// Starts searching in the background and returns at once. Hits and the end of
/// the search arrive on `on_event`; `search_id` (chosen by the UI) names the
/// search for [`cancel_file_search`]. Only the folders of scanned mods, or the
/// game's config folder, are searched.
#[tauri::command]
#[specta::specta]
pub fn start_file_search(
    state: State<'_, AppState>,
    game_id: String,
    search_id: String,
    scope: SearchScope,
    options: SearchOptions,
    on_event: Channel<SearchEvent>,
) -> Result<(), CommandError> {
    let layout = state.adapter(&game_id)?.search_layout();
    let matcher = build_matcher(&options)?;
    let filters = Filters::new(&options, &layout);
    let roots = resolve_roots(&state, &game_id, &scope)?;
    let cancel = state.file_searches.begin(&search_id)?;
    let searches = Arc::clone(&state.file_searches);
    thread::spawn(move || {
        let summary = search(&roots, &matcher, &filters, &cancel, &mut |hits| {
            on_event.send(SearchEvent::Hits { hits }).is_ok()
        });
        // The dialog may be gone already; nobody is left to tell.
        let _ = on_event.send(SearchEvent::Done { summary });
        searches.finish(&search_id);
    });
    Ok(())
}

/// Stops the search `search_id`. Does nothing if it already ended.
#[tauri::command]
#[specta::specta]
pub fn cancel_file_search(state: State<'_, AppState>, search_id: String) {
    state.file_searches.cancel(&search_id);
}

fn resolve_roots(
    state: &AppState,
    game_id: &str,
    scope: &SearchScope,
) -> Result<Vec<Root>, CommandError> {
    match scope {
        SearchScope::Config => Ok(vec![Root {
            mod_id: None,
            folder: folders::path(state, game_id, &FolderId::Config)?,
        }]),
        SearchScope::Mods { mod_ids } => state.with_game(game_id, |game| mod_roots(game, mod_ids)),
    }
}

/// The folder of each scanned mod in `ids`, once each (the first copy scanned,
/// as everywhere else). Ids that aren't scanned mods are skipped.
fn mod_roots(game: &LoadedGame, ids: &[String]) -> Vec<Root> {
    let mut seen = HashSet::new();
    ids.iter()
        .filter(|id| seen.insert(id.as_str()))
        .filter_map(|id| {
            let folder = game.mod_folder(id).filter(|folder| folder.is_dir())?;
            Some(Root {
                mod_id: Some(id.clone()),
                folder,
            })
        })
        .collect()
}

/// Opens a file the search found, with the system's default program.
#[tauri::command]
#[specta::specta]
pub fn open_search_file(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: Option<String>,
    file: String,
) -> Result<(), CommandError> {
    let path = search_file(&state, &game_id, mod_id.as_deref(), &file)?;
    url::open_dir(&app, &path)
}

/// Shows a file the search found in its folder.
#[tauri::command]
#[specta::specta]
pub fn reveal_search_file(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: Option<String>,
    file: String,
) -> Result<(), CommandError> {
    let path = search_file(&state, &game_id, mod_id.as_deref(), &file)?;
    url::reveal_file(&app, &path)
}

/// The full path of a file the search found, to copy.
#[tauri::command]
#[specta::specta]
pub fn search_file_path(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: Option<String>,
    file: String,
) -> Result<String, CommandError> {
    let path = search_file(&state, &game_id, mod_id.as_deref(), &file)?;
    Ok(path.to_string_lossy().into_owned())
}

/// A file of a scanned mod (or the config folder when `mod_id` is `None`),
/// named relative to that folder. Never a path outside it.
fn search_file(
    state: &AppState,
    game_id: &str,
    mod_id: Option<&str>,
    file: &str,
) -> Result<PathBuf, CommandError> {
    let root = match mod_id {
        Some(id) => state
            .with_game(game_id, |game| game.mod_folder(id))?
            .ok_or_else(|| CommandError::UnknownMod(id.to_string()))?,
        None => folders::path(state, game_id, &FolderId::Config)?,
    };
    inside(&root, file)
}

/// `file` under `root`, if it is a plain relative path to a file there.
fn inside(root: &Path, file: &str) -> Result<PathBuf, CommandError> {
    let relative = Path::new(file);
    if !relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(CommandError::File(format!(
            "{file}: not a path inside the folder"
        )));
    }
    // Component by component, so the separators are the platform's own.
    let mut path = root.to_path_buf();
    path.extend(relative.components());
    if path.is_file() {
        Ok(path)
    } else {
        Err(CommandError::File(format!(
            "{}: file not found",
            path.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_folder(tag: &str) -> PathBuf {
        let name = format!("oxisort-search-file-{tag}-{}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(dir.join("Defs")).expect("folder");
        std::fs::write(dir.join("Defs").join("a.xml"), "x").expect("file");
        dir
    }

    #[test]
    fn a_relative_path_to_a_file_inside_the_folder_resolves() {
        let root = temp_folder("inside");
        let found = inside(&root, "Defs/a.xml");
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(found.expect("path"), root.join("Defs").join("a.xml"));
    }

    #[test]
    fn paths_that_leave_the_folder_are_refused() {
        let root = temp_folder("outside");
        let refused = [
            "../outside.xml",
            "Defs/../../outside.xml",
            "/etc/passwd",
            "C:/Windows/notepad.exe",
            "",
        ];
        let all_refused = refused
            .iter()
            .all(|file| matches!(inside(&root, file), Err(CommandError::File(_))));
        let missing = inside(&root, "Defs/missing.xml");
        let folder = inside(&root, "Defs");
        let _ = std::fs::remove_dir_all(&root);
        assert!(all_refused);
        assert!(matches!(missing, Err(CommandError::File(_))));
        assert!(matches!(folder, Err(CommandError::File(_))));
    }
}
