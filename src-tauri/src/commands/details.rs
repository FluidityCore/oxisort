use std::collections::HashMap;
use std::sync::Arc;

use specta::Types;
use specta::datatype::DataType;
use tauri::State;
use tauri::ipc::{InvokeResponseBody, IpcResponse, Response};

use crate::error::CommandError;
use crate::folder_sizes;
use crate::state::{AppState, SizesLookup};

/// Raw bytes sent over IPC without JSON encoding, so they reach the UI as an
/// `ArrayBuffer`. `tauri::ipc::Response` has no specta type, so this wraps it
/// and declares the TypeScript type it really arrives as.
pub struct RawBytes(Vec<u8>);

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

/// Bytes on disk of every scanned mod, by mod id. Computed off the main thread
/// and kept until the game is scanned again.
#[tauri::command]
#[specta::specta]
pub async fn mod_folder_sizes(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<HashMap<String, u64>, CommandError> {
    let scan = match state.cached_sizes(&game_id)? {
        SizesLookup::Cached(sizes) => return Ok(sizes.as_ref().clone()),
        SizesLookup::Missing { scan } => scan,
    };
    let folders = state.with_game(&game_id, |game| game.folders_by_id())?;
    let sizes = tauri::async_runtime::spawn_blocking(move || folder_sizes::sizes_by_id(folders))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?;
    let sizes = Arc::new(sizes);
    state.store_sizes(&game_id, scan, Arc::clone(&sizes))?;
    Ok(sizes.as_ref().clone())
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
