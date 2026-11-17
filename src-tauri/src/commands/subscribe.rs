use std::collections::HashSet;

use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;
use crate::steam_helper::{self, Outcome, Request};

/// A Workshop item that Steam couldn't subscribe to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct SubscribeFailure {
    pub workshop_id: String,
    pub reason: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct SubscribeResult {
    /// Ids of the items Steam subscribed to; it downloads them itself.
    pub subscribed: Vec<String>,
    pub failed: Vec<SubscribeFailure>,
}

/// Subscribes to Workshop items through Steam, with the separate Steam helper
/// program (see [`steam_helper`]), and asks Steam to download them right away.
/// Nothing is sent to Steam if any id isn't a published file id.
#[tauri::command]
#[specta::specta]
pub async fn subscribe_mods(
    state: State<'_, AppState>,
    game_id: String,
    workshop_ids: Vec<String>,
) -> Result<SubscribeResult, CommandError> {
    subscribe(&state, &game_id, &workshop_ids).await
}

/// [`subscribe_mods`] for any caller, including `oxisort-cli`.
pub(crate) async fn subscribe(
    state: &AppState,
    game_id: &str,
    workshop_ids: &[String],
) -> Result<SubscribeResult, CommandError> {
    let app_id = state
        .adapter(game_id)?
        .steam_app_id()
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} isn't on Steam")))?;
    let items = plan(workshop_ids)?;
    let outcome = steam_helper::run(Request::Subscribe, app_id, items.clone()).await?;
    Ok(result(&items, &outcome))
}

/// The ids to subscribe to, once each, or why one of them can't be.
pub(crate) fn plan(ids: &[String]) -> Result<Vec<String>, CommandError> {
    let mut seen = HashSet::new();
    let items: Vec<String> = ids
        .iter()
        .filter(|id| seen.insert(id.as_str()))
        .map(|id| match id.parse::<u64>() {
            Ok(_) => Ok(id.clone()),
            Err(_) => Err(CommandError::Unavailable(format!(
                "{id} isn't a Workshop item id"
            ))),
        })
        .collect::<Result<_, _>>()?;
    if items.is_empty() {
        return Err(CommandError::Unavailable(
            "No Workshop items to subscribe to".into(),
        ));
    }
    Ok(items)
}

/// What happened to each planned item. Items the helper left out failed.
pub(crate) fn result(items: &[String], outcome: &Outcome) -> SubscribeResult {
    let mut result = SubscribeResult {
        subscribed: Vec::new(),
        failed: Vec::new(),
    };
    for item in items {
        let failure = outcome.failed.iter().find(|failure| failure.id == *item);
        if failure.is_none() && outcome.succeeded.contains(item) {
            result.subscribed.push(item.clone());
            continue;
        }
        let reason = failure.map_or("Steam didn't report on it", |found| &found.reason);
        result.failed.push(SubscribeFailure {
            workshop_id: item.clone(),
            reason: reason.to_string(),
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use crate::steam_helper::Failure;

    use super::*;

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn plans_each_item_once() {
        let planned = plan(&ids(&["22", "11", "22"]));
        assert_eq!(planned.ok(), Some(ids(&["22", "11"])));
    }

    #[test]
    fn refuses_ids_that_are_not_published_file_ids() {
        for refused in ["", "abc", "../x", "-1", "1 2"] {
            let planned = plan(&ids(&["11", refused]));
            assert!(
                matches!(planned, Err(CommandError::Unavailable(_))),
                "{refused}"
            );
        }
        assert!(matches!(plan(&[]), Err(CommandError::Unavailable(_))));
    }

    #[test]
    fn reports_each_item() {
        let outcome = Outcome {
            succeeded: ids(&["11"]),
            failed: vec![Failure {
                id: "22".into(),
                reason: "Access denied".into(),
            }],
        };
        let failure = |workshop_id: &str, reason: &str| SubscribeFailure {
            workshop_id: workshop_id.into(),
            reason: reason.into(),
        };
        let expected = SubscribeResult {
            subscribed: ids(&["11"]),
            failed: vec![
                failure("22", "Access denied"),
                failure("33", "Steam didn't report on it"),
            ],
        };
        assert_eq!(result(&ids(&["11", "22", "33"]), &outcome), expected);
    }
}
