//! Dividers of the active list and per-mod annotations (color, tags, comment),
//! kept per game in `<config dir>/<game_id>/list-notes.json`. They belong to
//! Oxisort: the game's own mod list never sees them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::settings::{read_json, write_json};

/// The colors a mod can be marked with, as ids the UI maps to its theme.
pub const COLORS: [&str; 8] = [
    "red", "orange", "yellow", "green", "blue", "purple", "pink", "gray",
];

/// A named separator in the active list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct Divider {
    pub id: String,
    pub name: String,
    /// The mod right before the divider; `None` puts it at the top.
    pub after_mod_id: Option<String>,
}

/// What the user noted about one mod.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default)]
pub struct ModNote {
    /// One of [`COLORS`].
    pub color: Option<String>,
    pub tags: Vec<String>,
    pub comment: String,
}

impl ModNote {
    fn is_empty(&self) -> bool {
        self.color.is_none() && self.tags.is_empty() && self.comment.is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default)]
pub struct ListNotes {
    /// In list order.
    pub dividers: Vec<Divider>,
    /// Notes by mod id; mods without any note are left out.
    pub mods: BTreeMap<String, ModNote>,
}

fn notes_path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("list-notes.json")
}

/// Missing or unreadable notes fall back to none.
pub fn load(base: &Path, game_id: &str) -> ListNotes {
    read_json(&notes_path(base, game_id))
}

pub fn save(base: &Path, game_id: &str, notes: &ListNotes) -> Result<(), CommandError> {
    update(base, game_id, |current| {
        *current = notes.clone();
        Ok(())
    })
}

/// Locks, rereads and atomically replaces notes. Malformed files are never overwritten.
pub fn update<T>(
    base: &Path,
    game_id: &str,
    change: impl FnOnce(&mut ListNotes) -> Result<T, CommandError>,
) -> Result<T, CommandError> {
    let path = notes_path(base, game_id);
    let _lock = crate::file_lock::exclusive(&path.with_extension("lock"))?;
    let mut notes = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => ListNotes::default(),
        Err(error) => return Err(CommandError::File(error.to_string())),
    };
    let result = change(&mut notes)?;
    let temporary = path.with_extension("json.tmp");
    write_json(&temporary, &notes)?;
    std::fs::rename(&temporary, &path)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))?;
    Ok(result)
}

/// Replaces the dividers, keeping the mod notes.
pub fn save_dividers(
    base: &Path,
    game_id: &str,
    dividers: Vec<Divider>,
) -> Result<(), CommandError> {
    let dividers = dividers
        .into_iter()
        .map(|divider| Divider {
            name: divider.name.trim().to_string(),
            ..divider
        })
        .collect();
    update(base, game_id, |notes| {
        notes.dividers = dividers;
        Ok(())
    })
}

/// Sets the note of `mod_id`, or forgets it when the note is empty. Returns
/// the note as kept.
pub fn save_mod_note(
    base: &Path,
    game_id: &str,
    mod_id: &str,
    note: ModNote,
) -> Result<ModNote, CommandError> {
    let note = normalize(note)?;
    update(base, game_id, |notes| {
        set_note(notes, mod_id, note.clone());
        Ok(note)
    })
}

/// Trims the tags and drops empty and repeated ones; refuses unknown colors.
pub fn normalize(note: ModNote) -> Result<ModNote, CommandError> {
    if let Some(color) = &note.color
        && !COLORS.contains(&color.as_str())
    {
        return Err(CommandError::Unavailable(format!("unknown color: {color}")));
    }
    let mut tags: Vec<String> = Vec::new();
    for tag in note.tags.iter().map(|tag| tag.trim()) {
        if !tag.is_empty() && !tags.iter().any(|kept| kept == tag) {
            tags.push(tag.to_string());
        }
    }
    Ok(ModNote { tags, ..note })
}

/// Updates an already validated note in memory, using the same empty-note rule.
pub fn set_note(notes: &mut ListNotes, mod_id: &str, note: ModNote) {
    if note.is_empty() {
        notes.mods.remove(mod_id);
    } else {
        notes.mods.insert(mod_id.to_string(), note);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    const GAME: &str = "game";

    fn temp_base(name: &str) -> PathBuf {
        let base =
            std::env::temp_dir().join(format!("oxisort-notes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        base
    }

    fn divider(id: &str, name: &str, after: Option<&str>) -> Divider {
        Divider {
            id: id.into(),
            name: name.into(),
            after_mod_id: after.map(str::to_string),
        }
    }

    fn note(color: Option<&str>, tags: &[&str], comment: &str) -> ModNote {
        ModNote {
            color: color.map(str::to_string),
            tags: tags.iter().map(ToString::to_string).collect(),
            comment: comment.into(),
        }
    }

    #[test]
    fn a_game_without_notes_has_none() {
        let base = temp_base("none");
        assert_eq!(load(&base, GAME), ListNotes::default());
    }

    #[test]
    fn dividers_round_trip_in_order() {
        let base = temp_base("dividers");
        let dividers = vec![divider("d1", "Core", None), divider("d2", "Art", Some("a"))];
        save_dividers(&base, GAME, dividers.clone()).unwrap();
        assert_eq!(load(&base, GAME).dividers, dividers);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn divider_names_are_trimmed() {
        let base = temp_base("trim");
        save_dividers(&base, GAME, vec![divider("d1", "  Core ", None)]).unwrap();
        assert_eq!(load(&base, GAME).dividers[0].name, "Core");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn saving_dividers_keeps_the_mod_notes_and_the_other_way_round() {
        let base = temp_base("independent");
        save_mod_note(&base, GAME, "a", note(Some("red"), &[], "")).unwrap();
        save_dividers(&base, GAME, vec![divider("d1", "Core", None)]).unwrap();
        save_mod_note(&base, GAME, "b", note(None, &["qol"], "")).unwrap();
        let notes = load(&base, GAME);
        assert_eq!(notes.dividers.len(), 1);
        assert_eq!(notes.mods.len(), 2);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_note_round_trips_with_clean_tags() {
        let base = temp_base("note");
        let saved = save_mod_note(
            &base,
            GAME,
            "a",
            note(Some("blue"), &[" qol ", "", "qol", "ui"], "works"),
        )
        .unwrap();
        assert_eq!(saved, note(Some("blue"), &["qol", "ui"], "works"));
        assert_eq!(load(&base, GAME).mods["a"], saved);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn an_empty_note_removes_the_entry() {
        let base = temp_base("empty");
        save_mod_note(&base, GAME, "a", note(Some("green"), &[], "")).unwrap();
        save_mod_note(&base, GAME, "a", note(None, &[" "], "")).unwrap();
        assert!(load(&base, GAME).mods.is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_color_outside_the_palette_is_refused() {
        let base = temp_base("color");
        let result = save_mod_note(&base, GAME, "a", note(Some("#ff0000"), &[], ""));
        assert!(matches!(result, Err(CommandError::Unavailable(_))));
        assert!(load(&base, GAME).mods.is_empty());
    }
}
