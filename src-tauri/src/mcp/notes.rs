use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::CommandError;
use crate::list_notes;
use crate::mod_exchange::{self, NoteImport, NotePatch};
use crate::state::AppState;

use super::session::{decode, invalid, require_ids};

pub(super) fn set(state: &AppState, key: &str, args: Value) -> Result<Value, CommandError> {
    let imported = mod_exchange::parse(&json!({ "mods": [args] }).to_string())?;
    merge(state, key, imported)
}

#[derive(Deserialize)]
struct Tags {
    ids: Vec<String>,
    #[serde(default)]
    add: Vec<String>,
    #[serde(default)]
    remove: Vec<String>,
}

pub(super) fn bulk(state: &AppState, key: &str, args: Value) -> Result<Value, CommandError> {
    let tags: Tags = decode(args)?;
    require_ids(state, key, &tags.ids)?;
    if tags
        .add
        .iter()
        .chain(&tags.remove)
        .any(|tag| tag.trim().is_empty())
    {
        return Err(invalid("tags must not be empty"));
    }
    list_notes::update(&state.config_dir, key, |notes| {
        for id in &tags.ids {
            let before = notes.mods.get(id).cloned().unwrap_or_default();
            let mut next = before.tags.clone();
            next.retain(|tag| !tags.remove.iter().any(|removed| removed.trim() == tag));
            next.extend(tags.add.iter().cloned());
            let patch = NotePatch {
                id: id.clone(),
                tags: Some(next),
                color: None,
                comment: None,
            };
            list_notes::set_note(notes, id, mod_exchange::merge_note(&before, &patch)?);
        }
        Ok(json!({ "notes": notes.mods }))
    })
}

fn merge(state: &AppState, key: &str, imported: NoteImport) -> Result<Value, CommandError> {
    list_notes::update(&state.config_dir, key, |notes| {
        state.with_game(key, |game| {
            let preview = mod_exchange::preview(&imported, &game.mods, notes)?;
            *notes = mod_exchange::apply(&imported, &preview, &game.mods, notes)?;
            Ok(json!({ "changes": preview.changes }))
        })?
    })
}
