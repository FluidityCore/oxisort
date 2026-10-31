//! Portable mod context for assistants; importing can only change annotations.
use std::collections::BTreeMap;

use oxisort_core::Mod;
use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::list_notes::{self, ListNotes, ModNote};

const HEADER: &str = "Oxisort mod context v1. Return a JSON object with a mods array. Identify each mod by id; edit only tags (string array), color (red, orange, yellow, green, blue, purple, pink, gray or null), and comment (string). Omitted note fields are preserved; [] / null / empty string clear them. Other fields are read-only and ignored on import. position is 1-based in the active load order, null when inactive. Unknown ids or conflicting notes for duplicate ids reject the entire import.";

#[derive(Debug, Serialize)]
pub struct ModContext {
    pub instructions: &'static str,
    pub game_id: String,
    pub mods: Vec<ContextMod>,
}

#[derive(Debug, Serialize)]
pub struct ContextMod {
    pub id: String,
    pub name: String,
    pub authors: Vec<String>,
    pub source: String,
    pub active: bool,
    pub position: Option<usize>,
    pub summary: Option<String>,
    #[serde(flatten)]
    pub note: ModNote,
}

/// All scanned copies are exported; copies sharing an id share the same note.
pub fn context(game_id: &str, mods: &[Mod], active: &[String], notes: &ListNotes) -> ModContext {
    let positions: BTreeMap<_, _> = active
        .iter()
        .enumerate()
        .map(|(i, id)| (id, i + 1))
        .collect();
    let mods = mods
        .iter()
        .map(|found| {
            let position = positions.get(&found.id.id).copied();
            ContextMod {
                id: found.id.id.clone(),
                name: found.name.clone(),
                authors: found.authors.clone(),
                source: found.source.clone(),
                active: position.is_some(),
                position,
                summary: found.summary.clone(),
                note: notes.mods.get(&found.id.id).cloned().unwrap_or_default(),
            }
        })
        .collect();
    ModContext {
        instructions: HEADER,
        game_id: game_id.into(),
        mods,
    }
}

pub fn json(context: &ModContext) -> Result<String, CommandError> {
    serde_json::to_string_pretty(context).map_err(|error| CommandError::Internal(error.to_string()))
}

/// JSON-quoted cells keep multiline notes on one row; Markdown syntax is escaped.
pub fn markdown(context: &ModContext) -> Result<String, CommandError> {
    let mut text = format!(
        "# Oxisort\n\n{HEADER}\n\nGame: {}\n\n| id | name | authors | source | active | position | summary | tags | color | comment |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n",
        cell(&context.game_id)
    );
    for found in &context.mods {
        let row = serde_json::to_value(found)
            .map_err(|error| CommandError::Internal(error.to_string()))?;
        let cells = [
            "id", "name", "authors", "source", "active", "position", "summary", "tags", "color",
            "comment",
        ]
        .map(|key| cell(&row[key].to_string()));
        text.push_str(&format!("| {} |\n", cells.join(" | ")));
    }
    Ok(text)
}

fn cell(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\\', "&#92;")
        .replace('|', "&#124;")
        .replace('`', "&#96;")
        .replace('*', "&#42;")
        .replace('_', "&#95;")
        .replace('[', "&#91;")
        .replace(']', "&#93;")
        .replace('\r', "")
        .replace('\n', "<br>")
}

#[derive(Debug, Deserialize)]
pub struct NoteImport {
    pub mods: Vec<NotePatch>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct NotePatch {
    pub id: String,
    #[serde(default, deserialize_with = "present_color")]
    pub color: Option<Option<String>>,
    #[serde(default, deserialize_with = "present_value")]
    pub tags: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present_value")]
    pub comment: Option<String>,
}

fn present_value<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

fn present_color<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<String>>, D::Error> {
    Option::<String>::deserialize(deserializer).map(Some)
}

pub fn parse(text: &str) -> Result<NoteImport, CommandError> {
    let imported: NoteImport = serde_json::from_str(text)
        .map_err(|error| CommandError::InvalidNotes(error.to_string()))?;
    let mut unique = BTreeMap::<String, NotePatch>::new();
    for patch in imported.mods {
        if patch.id.trim().is_empty() || unique.get(&patch.id).is_some_and(|kept| kept != &patch) {
            return Err(CommandError::InvalidNotes(format!(
                "empty id or conflicting notes for duplicate id: {}",
                patch.id
            )));
        }
        unique.insert(patch.id.clone(), patch);
    }
    Ok(NoteImport {
        mods: unique.into_values().collect(),
    })
}

pub fn merge_note(before: &ModNote, patch: &NotePatch) -> Result<ModNote, CommandError> {
    list_notes::normalize(ModNote {
        color: patch.color.clone().unwrap_or_else(|| before.color.clone()),
        tags: patch.tags.clone().unwrap_or_else(|| before.tags.clone()),
        comment: patch
            .comment
            .clone()
            .unwrap_or_else(|| before.comment.clone()),
    })
    .map_err(|error| CommandError::InvalidNotes(format!("{}: {error:?}", patch.id)))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct NoteChange {
    pub id: String,
    pub name: String,
    pub before: ModNote,
    pub after: ModNote,
    pub added_tags: Vec<String>,
    pub removed_tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct NotePreview {
    pub changes: Vec<NoteChange>,
    pub unknown_ids: Vec<String>,
}

pub fn preview(
    imported: &NoteImport,
    mods: &[Mod],
    notes: &ListNotes,
) -> Result<NotePreview, CommandError> {
    let mut result = NotePreview {
        changes: vec![],
        unknown_ids: vec![],
    };
    for patch in &imported.mods {
        let before = notes.mods.get(&patch.id).cloned().unwrap_or_default();
        let after = merge_note(&before, patch)?;
        let Some(found) = mods.iter().find(|found| found.id.id == patch.id) else {
            result.unknown_ids.push(patch.id.clone());
            continue;
        };
        if before != after {
            result
                .changes
                .push(change(patch.id.clone(), found.name.clone(), before, after));
        }
    }
    Ok(result)
}

fn change(id: String, name: String, before: ModNote, after: ModNote) -> NoteChange {
    let added_tags = after
        .tags
        .iter()
        .filter(|tag| !before.tags.contains(tag))
        .cloned()
        .collect();
    let removed_tags = before
        .tags
        .iter()
        .filter(|tag| !after.tags.contains(tag))
        .cloned()
        .collect();
    NoteChange {
        id,
        name,
        before,
        after,
        added_tags,
        removed_tags,
    }
}

/// Rechecks all ids and the exact preview before changing anything in memory.
pub fn apply(
    imported: &NoteImport,
    expected: &NotePreview,
    mods: &[Mod],
    notes: &ListNotes,
) -> Result<ListNotes, CommandError> {
    let actual = preview(imported, mods, notes)?;
    if !actual.unknown_ids.is_empty() {
        return Err(CommandError::UnknownMod(actual.unknown_ids.join(", ")));
    }
    if &actual != expected {
        return Err(CommandError::NotesChanged);
    }
    let mut merged = notes.clone();
    for change in actual.changes {
        list_notes::set_note(&mut merged, &change.id, change.after);
    }
    Ok(merged)
}
