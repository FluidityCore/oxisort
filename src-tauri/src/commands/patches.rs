//! The instance's patches over other mods: listing them with their state,
//! editing, validating and reviewing them after a targeted mod changed.

use oxisort_core::{DefEntry, PathCheck};
use tauri::State;

use crate::error::CommandError;
use crate::mod_patches::{self, PatchDraft, PatchOverview, SavedPatch};
use crate::state::AppState;

#[tauri::command]
#[specta::specta]
pub fn patch_overview(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<PatchOverview, CommandError> {
    mod_patches::overview(&state, &game_id)
}

#[tauri::command]
#[specta::specta]
pub fn read_patch(
    state: State<'_, AppState>,
    game_id: String,
    id: String,
) -> Result<PatchDraft, CommandError> {
    mod_patches::read(&state, &game_id, &id)
}

#[tauri::command]
#[specta::specta]
pub fn save_patch(
    state: State<'_, AppState>,
    game_id: String,
    draft: PatchDraft,
) -> Result<SavedPatch, CommandError> {
    mod_patches::save(&state, &game_id, draft)
}

#[tauri::command]
#[specta::specta]
pub fn delete_patch(
    state: State<'_, AppState>,
    game_id: String,
    id: String,
) -> Result<(), CommandError> {
    mod_patches::delete(&state, &game_id, &id)
}

#[tauri::command]
#[specta::specta]
pub fn mark_patch_reviewed(
    state: State<'_, AppState>,
    game_id: String,
    id: String,
) -> Result<(), CommandError> {
    mod_patches::mark_reviewed(&state, &game_id, &id)
}

#[tauri::command]
#[specta::specta]
pub fn list_mod_defs(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<Vec<DefEntry>, CommandError> {
    mod_patches::defs(&state, &game_id, &mod_id)
}

#[tauri::command]
#[specta::specta]
pub fn read_mod_def(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
    kind: String,
    name: String,
) -> Result<String, CommandError> {
    mod_patches::def(&state, &game_id, &mod_id, &kind, &name)
}

#[tauri::command]
#[specta::specta]
pub fn check_patch_path(
    state: State<'_, AppState>,
    game_id: String,
    path: String,
    targets: Vec<String>,
) -> Result<PathCheck, CommandError> {
    mod_patches::check(&state, &game_id, &path, &targets)
}
