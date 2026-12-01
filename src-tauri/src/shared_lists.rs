//! Versioned, game-neutral lists and conservative annotation merging.
use std::collections::HashSet;

use oxisort_core::{GameAdapter, Mod};
use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::list_notes::{self, ListNotes, ModNote};
use crate::mod_exchange::{self, NotePatch};
use crate::mod_lists::ImportedList;
use crate::patch_sharing::{PatchImport, SharedPatch};

#[derive(Debug, Serialize, Deserialize)]
pub struct SharedDocument {
    pub version: u32,
    pub game_id: String,
    pub mods: Vec<SharedMod>,
    /// Mod patches of the sharing instance; lists from before they were shared have none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patches: Vec<SharedPatch>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SharedMod {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub workshop_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<SharedNote>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SharedNote {
    pub tags: Vec<String>,
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

/// Kept intact for the conflict reviewer; importing never overwrites these notes.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct NoteConflict {
    pub id: String,
    pub before: ModNote,
    pub after: ModNote,
}

#[derive(Debug, Serialize, specta::Type)]
pub struct LinkedList {
    pub list: ImportedList,
    pub notes: ListNotes,
    pub conflicts: Vec<NoteConflict>,
    /// The list's patches, installed by whoever imports it.
    #[serde(skip)]
    pub patches: Vec<SharedPatch>,
    /// What installing them did, once it has.
    pub patch_import: Option<PatchImport>,
}

pub fn export(
    adapter: &dyn GameAdapter,
    active: &[String],
    mods: &[Mod],
    notes: &ListNotes,
    include_comments: bool,
) -> Result<String, CommandError> {
    export_with_patches(adapter, active, mods, notes, include_comments, Vec::new())
}

/// [`export`] carrying `patches` for whoever imports the list.
pub fn export_with_patches(
    adapter: &dyn GameAdapter,
    active: &[String],
    mods: &[Mod],
    notes: &ListNotes,
    include_comments: bool,
    patches: Vec<SharedPatch>,
) -> Result<String, CommandError> {
    let external_ids = adapter.mod_list_ids(active, mods);
    let mods = active
        .iter()
        .zip(external_ids)
        .map(|(id, external)| {
            let found = mods.iter().find(|found| &found.id.id == id);
            SharedMod {
                id: external,
                name: found.map_or_else(|| id.clone(), |found| found.name.clone()),
                source: found.map_or_else(String::new, |found| found.source.clone()),
                workshop_id: found
                    .and_then(|found| found.extra.get("workshop_id"))
                    .and_then(|value| value.as_str())
                    .map(str::to_owned),
                note: notes.mods.get(id).map(|note| SharedNote {
                    tags: note.tags.clone(),
                    color: note.color.clone(),
                    comment: include_comments.then(|| note.comment.clone()),
                }),
            }
        })
        .collect();
    serde_json::to_string(&SharedDocument {
        version: 1,
        game_id: adapter.id().as_str().into(),
        mods,
        patches,
    })
    .map_err(|error| CommandError::Internal(error.to_string()))
}

pub fn import(
    text: &str,
    adapter: &dyn GameAdapter,
    current: &ListNotes,
    is_installed: impl Fn(&str) -> bool,
) -> Result<LinkedList, CommandError> {
    let mut result = LinkedList {
        list: ImportedList {
            active: vec![],
            missing: vec![],
            copy_ids: vec![],
        },
        notes: current.clone(),
        conflicts: vec![],
        patches: vec![],
        patch_import: None,
    };
    let ids = if text.trim_start().starts_with('{') {
        let mut document = parse(text, adapter.id().as_str())?;
        let ids = document.mods.iter().map(|found| found.id.clone()).collect();
        for found in &mut document.mods {
            found.id = adapter.canonical_mod_id(&found.id);
        }
        merge(&document, &mut result)?;
        result.patches = canonical_patches(document.patches, adapter);
        ids
    } else {
        adapter.parse_mod_list(text)?
    };
    result.list = crate::mod_lists::resolve(ids, adapter, is_installed);
    Ok(result)
}

/// Reads the Rentry or PrivateBin list at `link` and imports it.
pub fn import_link(
    link: &str,
    adapter: &dyn GameAdapter,
    current: &ListNotes,
    is_installed: impl Fn(&str) -> bool,
) -> Result<LinkedList, CommandError> {
    import(
        &crate::link_lists::read_link(link)?,
        adapter,
        current,
        is_installed,
    )
}

pub fn parse(text: &str, game_id: &str) -> Result<SharedDocument, CommandError> {
    let document: SharedDocument = serde_json::from_str(text)
        .map_err(|error| CommandError::InvalidNotes(error.to_string()))?;
    if document.version != 1 || document.game_id != game_id {
        return Err(CommandError::Unavailable(
            "Unsupported list version or game".into(),
        ));
    }
    let mut ids = HashSet::new();
    if document
        .mods
        .iter()
        .any(|found| found.id.trim().is_empty() || !ids.insert(&found.id))
    {
        return Err(CommandError::InvalidNotes(
            "Empty or duplicate mod id".into(),
        ));
    }
    Ok(document)
}

/// The patches' targets named the way the adapter names its own mods.
fn canonical_patches(mut patches: Vec<SharedPatch>, adapter: &dyn GameAdapter) -> Vec<SharedPatch> {
    for target in patches.iter_mut().flat_map(|patch| &mut patch.targets) {
        target.id = adapter.canonical_mod_id(&target.id);
    }
    patches
}

fn merge(document: &SharedDocument, result: &mut LinkedList) -> Result<(), CommandError> {
    for found in &document.mods {
        let Some(note) = &found.note else { continue };
        let before = result
            .notes
            .mods
            .get(&found.id)
            .cloned()
            .unwrap_or_default();
        let patch = NotePatch {
            id: found.id.clone(),
            tags: Some(note.tags.clone()),
            color: Some(note.color.clone()),
            comment: note.comment.clone(),
        };
        let after = mod_exchange::merge_note(&before, &patch)?;
        if before == after {
            continue;
        }
        if before != ModNote::default() {
            result.conflicts.push(NoteConflict {
                id: found.id.clone(),
                before,
                after,
            });
        } else {
            list_notes::set_note(&mut result.notes, &found.id, after);
        }
    }
    Ok(())
}
