//! Watching the scanned game's mod folders for changes.

use std::sync::LazyLock;
use std::thread;

use tauri::State;
use tauri::ipc::Channel;

use crate::error::CommandError;
use crate::file_search::FileSearches;
use crate::mod_watch::{self, ModWatchEvent, Targets};
use crate::state::AppState;
use crate::steamcmd::{self, Layout};
use crate::workshop_acf;

/// The watches running right now, by the id the UI chose.
static WATCHES: LazyLock<FileSearches> = LazyLock::new(FileSearches::default);

/// Starts watching the mod folders the last scan of `game_id` found, and the
/// Workshop `.acf` files, and returns at once. After each burst of changes
/// `on_event` gets [`ModWatchEvent::Changed`]; `watch_id` (chosen by the UI)
/// names the watch for [`stop_mod_watch`].
#[tauri::command]
#[specta::specta]
pub fn start_mod_watch(
    state: State<'_, AppState>,
    game_id: String,
    watch_id: String,
    on_event: Channel<ModWatchEvent>,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let paths = state.with_game(&game_id, |game| game.paths.clone())?;
    let layout = Layout::new(
        &state.config_dir,
        &steamcmd::load_settings(&state.config_dir),
    );
    let files = adapter
        .steam_app_id()
        .map(|app_id| workshop_acf::acf_paths(&paths, app_id, &layout))
        .into_iter()
        .flat_map(|(steam, steamcmd)| [steam, steamcmd])
        .flatten()
        .collect();
    let targets = Targets::new(&paths, files);
    let cancel = WATCHES.begin(&watch_id)?;
    thread::spawn(move || {
        let result = mod_watch::watch(&targets, &cancel, &mut || {
            on_event.send(ModWatchEvent::Changed).is_ok()
        });
        if let Err(error) = result {
            let message = error.to_string();
            let _ = on_event.send(ModWatchEvent::Failed { message });
        }
        WATCHES.finish(&watch_id);
    });
    Ok(())
}

/// Stops the watch `watch_id`. Does nothing if it already ended.
#[tauri::command]
#[specta::specta]
pub fn stop_mod_watch(watch_id: String) {
    WATCHES.cancel(&watch_id);
}
