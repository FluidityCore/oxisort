use std::sync::Arc;

use specta::Types;
use specta::datatype::DataType;
use tauri::State;
use tauri::ipc::{InvokeResponseBody, IpcResponse, Response};

use crate::error::CommandError;
use crate::folder_stats;
use crate::state::{AppState, StatsById, StatsLookup};

/// Raw bytes sent over IPC without JSON encoding, so they reach the UI as an
/// `ArrayBuffer`. `tauri::ipc::Response` has no specta type, so this wraps it
/// and declares the TypeScript type it really arrives as.
pub struct RawBytes(pub(super) Vec<u8>);

impl specta::Type for RawBytes {
    fn definition(_types: &mut Types) -> DataType {
        DataType::Reference(specta_typescript::define("ArrayBuffer"))
    }
}

impl IpcResponse for RawBytes {
    fn body(self) -> tauri::Result<InvokeResponseBody> {
        Response::new(self.0).body()
    }
}

/// Size and newest file time of every scanned mod's folder, by mod id. Computed
/// off the main thread in one walk and kept until the game is scanned again.
#[tauri::command]
#[specta::specta]
pub async fn mod_folder_stats(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<StatsById, CommandError> {
    let scan = match state.cached_stats(&game_id)? {
        StatsLookup::Cached(stats) => return Ok(stats.as_ref().clone()),
        StatsLookup::Missing { scan } => scan,
    };
    let adapter = state.adapter(&game_id)?;
    let (folders, paths) =
        state.with_game(&game_id, |game| (game.folders_by_id(), game.paths.clone()))?;
    let stats = tauri::async_runtime::spawn_blocking(move || {
        let mut stats = folder_stats::stats_by_id(folders);
        // Without update times the stats are still useful, so a bad file only drops them.
        let versions = adapter
            .installed_remote_versions(&paths)
            .unwrap_or_default();
        folder_stats::add_remote_updates(&mut stats, &versions);
        stats
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?;
    let stats = Arc::new(stats);
    state.store_stats(&game_id, scan, Arc::clone(&stats))?;
    Ok(stats.as_ref().clone())
}

/// The bytes of a scanned mod's preview image. Only the path the scan found is
/// read, so the UI can't ask for an arbitrary file.
#[tauri::command]
#[specta::specta]
pub async fn mod_preview(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<RawBytes, CommandError> {
    let path = state
        .with_game(&game_id, |game| game.mod_preview(&mod_id))?
        .ok_or_else(|| CommandError::Unavailable(format!("{mod_id} has no preview image")))?;
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        std::fs::read(&path)
            .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(RawBytes(bytes))
}
