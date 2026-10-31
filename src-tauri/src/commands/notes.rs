use oxisort_core::FileFilter;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use super::lists::{Dialog, ask_path};
use crate::error::CommandError;
use crate::list_notes::{self, Divider, ListNotes, ModNote};
use crate::mod_exchange::{self, NotePreview};
use crate::state::AppState;

#[derive(Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum ContextFormat {
    Json,
    Markdown,
}

fn context_filter(format: ContextFormat) -> FileFilter {
    match format {
        ContextFormat::Json => FileFilter {
            name: "JSON",
            extensions: &["json"],
            default_file_name: "mods.json",
        },
        ContextFormat::Markdown => FileFilter {
            name: "Markdown",
            extensions: &["md"],
            default_file_name: "mods.md",
        },
    }
}

#[derive(Serialize, Deserialize, specta::Type)]
pub struct PendingNotes {
    pub text: String,
    pub preview: NotePreview,
}

/// Exports all scanned mods with the current, possibly unsaved, active order.
#[tauri::command]
#[specta::specta]
pub async fn export_mod_context(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    active: Vec<String>,
    format: ContextFormat,
) -> Result<Option<String>, CommandError> {
    state.adapter(&game_id)?;
    let mods = state.with_game(&game_id, |game| game.mods.clone())?;
    let notes = list_notes::load(&state.config_dir, &game_id);
    let context = mod_exchange::context(&game_id, &mods, &active, &notes);
    let text = match format {
        ContextFormat::Json => mod_exchange::json(&context)?,
        ContextFormat::Markdown => mod_exchange::markdown(&context)?,
    };
    let Some(path) = ask_path(app, context_filter(format), Dialog::Save).await? else {
        return Ok(None);
    };
    std::fs::write(&path, text).map_err(|error| CommandError::File(error.to_string()))?;
    Ok(Some(path.display().to_string()))
}

/// Reads and validates without writing; unknown ids remain visible in the preview.
#[tauri::command]
#[specta::specta]
pub async fn preview_mod_notes(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<PendingNotes>, CommandError> {
    state.adapter(&game_id)?;
    let Some(path) = ask_path(app, context_filter(ContextFormat::Json), Dialog::Open).await? else {
        return Ok(None);
    };
    let text =
        std::fs::read_to_string(path).map_err(|error| CommandError::File(error.to_string()))?;
    let imported = mod_exchange::parse(&text)?;
    let notes = list_notes::load(&state.config_dir, &game_id);
    let preview = state.with_game(&game_id, |game| {
        mod_exchange::preview(&imported, &game.mods, &notes)
    })??;
    Ok(Some(PendingNotes { text, preview }))
}

/// Revalidates the confirmed preview and saves the complete set in one operation.
#[tauri::command]
#[specta::specta]
pub fn apply_mod_notes(
    state: State<'_, AppState>,
    game_id: String,
    pending: PendingNotes,
) -> Result<ListNotes, CommandError> {
    state.adapter(&game_id)?;
    let imported = mod_exchange::parse(&pending.text)?;
    let notes = list_notes::load(&state.config_dir, &game_id);
    let merged = state.with_game(&game_id, |game| {
        mod_exchange::apply(&imported, &pending.preview, &game.mods, &notes)
    })??;
    list_notes::save(&state.config_dir, &game_id, &merged)?;
    Ok(merged)
}

/// The dividers and mod notes saved for `game_id`.
#[tauri::command]
#[specta::specta]
pub fn get_list_notes(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ListNotes, CommandError> {
    state.adapter(&game_id)?;
    Ok(list_notes::load(&state.config_dir, &game_id))
}

/// Replaces the dividers of the active list. The game's own list is untouched.
#[tauri::command]
#[specta::specta]
pub fn save_dividers(
    state: State<'_, AppState>,
    game_id: String,
    dividers: Vec<Divider>,
) -> Result<(), CommandError> {
    state.adapter(&game_id)?;
    list_notes::save_dividers(&state.config_dir, &game_id, dividers)
}

/// Sets the color, tags and comment of a mod (an empty note removes them) and
/// returns what was kept.
#[tauri::command]
#[specta::specta]
pub fn save_mod_note(
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
    note: ModNote,
) -> Result<ModNote, CommandError> {
    state.adapter(&game_id)?;
    list_notes::save_mod_note(&state.config_dir, &game_id, &mod_id, note)
}
