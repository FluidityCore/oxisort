use oxisort_core::RuleSet;
use serde::Serialize;
use tauri::State;

use crate::community_rules;
use crate::error::CommandError;
use crate::state::AppState;
use crate::user_rules;

/// The user's rules of a game, plus what the rule editor needs to offer.
#[derive(Debug, Serialize, specta::Type)]
pub struct UserRules {
    pub rules: RuleSet,
    /// Names of the game's tiers, in load order (see `SortRules`).
    pub tiers: Vec<String>,
}

#[tauri::command]
#[specta::specta]
pub fn get_user_rules(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<UserRules, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let tiers = adapter.sort_rules().tiers;
    Ok(UserRules {
        rules: user_rules::load(&state.config_dir, &game_id),
        tiers: tiers.into_iter().map(|tier| tier.name).collect(),
    })
}

/// Saves the user's rules and applies them to the scanned game right away, so
/// the next sort and validation use them (no rescan needed).
#[tauri::command]
#[specta::specta]
pub async fn save_user_rules(
    state: State<'_, AppState>,
    game_id: String,
    rules: RuleSet,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    let id = game_id.clone();
    let effective = tauri::async_runtime::spawn_blocking(move || {
        user_rules::save(&base, &id, &rules)?;
        let community = community_rules::load(&base, &id, adapter.as_ref())?;
        Ok::<_, CommandError>(user_rules::effective(community.map(|(set, _)| set), &rules))
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    state.set_rules(&game_id, effective)
}
