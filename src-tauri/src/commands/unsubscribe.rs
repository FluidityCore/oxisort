use std::collections::HashSet;

use oxisort_core::Mod;
use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;
use crate::steam_helper::{self, Outcome, Request};

/// Source label and `Mod.extra` key that Steam game adapters give Workshop mods.
pub(crate) const WORKSHOP_SOURCE: &str = "workshop";
pub(crate) const WORKSHOP_ID_KEY: &str = "workshop_id";

/// A Workshop mod that Steam couldn't unsubscribe from.
#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct UnsubscribeFailure {
    pub mod_id: String,
    pub reason: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct UnsubscribeResult {
    /// Ids of the mods Steam unsubscribed from; it removes their files itself.
    pub unsubscribed: Vec<String>,
    pub failed: Vec<UnsubscribeFailure>,
}

/// A scanned Workshop mod and its published file id.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WorkshopItem {
    mod_id: String,
    item_id: String,
}

/// Unsubscribes from scanned Workshop mods through Steam, with the separate
/// Steam helper program (see [`steam_helper`]).
/// Nothing is sent to Steam if any id isn't scanned or isn't a Workshop mod.
#[tauri::command]
#[specta::specta]
pub async fn unsubscribe_mods(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<UnsubscribeResult, CommandError> {
    unsubscribe(&state, &game_id, &mod_ids).await
}

/// [`unsubscribe_mods`] for any caller, including `oxisort-cli`.
pub(crate) async fn unsubscribe(
    state: &AppState,
    game_id: &str,
    mod_ids: &[String],
) -> Result<UnsubscribeResult, CommandError> {
    let app_id = state
        .adapter(game_id)?
        .steam_app_id()
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} isn't on Steam")))?;
    let items = state.with_game(game_id, |game| plan(&game.mods, mod_ids))??;
    let item_ids = items.iter().map(|item| item.item_id.clone()).collect();
    let outcome = steam_helper::run(Request::Unsubscribe, app_id, item_ids).await?;
    Ok(per_mod(&items, &outcome))
}

/// The Workshop item of each mod (once each, the first copy scanned), or why
/// one of them can't be unsubscribed from.
fn plan(mods: &[Mod], ids: &[String]) -> Result<Vec<WorkshopItem>, CommandError> {
    let mut seen = HashSet::new();
    ids.iter()
        .filter(|id| seen.insert(id.as_str()))
        .map(|id| {
            let found = mods
                .iter()
                .find(|found| found.id.id == *id)
                .ok_or_else(|| CommandError::UnknownMod(id.clone()))?;
            workshop_item(found)
                .ok_or_else(|| CommandError::Unavailable(format!("{id} isn't a Workshop mod")))
        })
        .collect()
}

fn workshop_item(found: &Mod) -> Option<WorkshopItem> {
    if found.source != WORKSHOP_SOURCE {
        return None;
    }
    let item_id = found.extra.get(WORKSHOP_ID_KEY)?.as_str()?;
    item_id.parse::<u64>().ok()?;
    Some(WorkshopItem {
        mod_id: found.id.id.clone(),
        item_id: item_id.to_string(),
    })
}

/// The helper's per-item results, by mod id. Items it left out failed.
fn per_mod(items: &[WorkshopItem], outcome: &Outcome) -> UnsubscribeResult {
    let Outcome { succeeded, failed } = outcome;
    let mut result = UnsubscribeResult {
        unsubscribed: Vec::new(),
        failed: Vec::new(),
    };
    for item in items {
        let failure = failed.iter().find(|failure| failure.id == item.item_id);
        if failure.is_none() && succeeded.contains(&item.item_id) {
            result.unsubscribed.push(item.mod_id.clone());
            continue;
        }
        let reason = failure.map_or("Steam didn't report on it", |found| &found.reason);
        result.failed.push(UnsubscribeFailure {
            mod_id: item.mod_id.clone(),
            reason: reason.to_string(),
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use oxisort_core::{GameId, ModId};

    use crate::steam_helper::Failure;

    use super::*;

    fn installed(id: &str, source: &str, item_id: Option<&str>) -> Mod {
        Mod {
            id: ModId::new(GameId::new("testgame"), id),
            name: id.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: PathBuf::from("mods").join(source).join(id),
            source: source.into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::json!({ "workshop_id": item_id }),
        }
    }

    fn item(mod_id: &str, item_id: &str) -> WorkshopItem {
        WorkshopItem {
            mod_id: mod_id.into(),
            item_id: item_id.into(),
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn plans_the_items_of_workshop_mods_once_each() {
        let mods = [
            installed("a", "workshop", Some("11")),
            installed("b", "workshop", Some("22")),
        ];
        let planned = plan(&mods, &ids(&["b", "a", "b"]));
        assert_eq!(planned.ok(), Some(vec![item("b", "22"), item("a", "11")]));
    }

    #[test]
    fn refuses_mods_that_are_not_from_the_workshop() {
        let mods = [
            installed("shared", "workshop", Some("11")),
            installed("mine", "local", Some("22")),
            installed("core", "official", None),
            installed("odd", "workshop", Some("not-a-number")),
            installed("bare", "workshop", None),
        ];
        for refused in ["mine", "core", "odd", "bare"] {
            let planned = plan(&mods, &ids(&["shared", refused]));
            assert!(matches!(planned, Err(CommandError::Unavailable(_))));
        }
    }

    #[test]
    fn refuses_mods_that_were_not_scanned() {
        let mods = [installed("a", "workshop", Some("11"))];
        let refused = plan(&mods, &ids(&["a", "ghost"]));
        assert!(matches!(refused, Err(CommandError::UnknownMod(id)) if id == "ghost"));
    }

    #[test]
    fn maps_items_back_to_their_mods() {
        let items = [item("a", "11"), item("b", "22"), item("c", "33")];
        let outcome = Outcome {
            succeeded: ids(&["11"]),
            failed: vec![Failure {
                id: "22".into(),
                reason: "Access denied".into(),
            }],
        };
        let result = per_mod(&items, &outcome);
        let failure = |mod_id: &str, reason: &str| UnsubscribeFailure {
            mod_id: mod_id.into(),
            reason: reason.into(),
        };
        let expected = UnsubscribeResult {
            unsubscribed: ids(&["a"]),
            failed: vec![
                failure("b", "Access denied"),
                failure("c", "Steam didn't report on it"),
            ],
        };
        assert_eq!(result, expected);
    }
}
