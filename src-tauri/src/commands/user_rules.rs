use std::path::Path;

use oxisort_core::{FileFilter, GameAdapter, RuleSet};
use serde::Serialize;
use tauri::{AppHandle, State};

use super::lists::{Dialog, ask_path};
use crate::community_rules;
use crate::error::CommandError;
use crate::ignored_issues;
use crate::state::AppState;
use crate::user_rules::bundle::{self, RulesBundle};
use crate::user_rules::comments::{self, RuleComments};
use crate::user_rules::duplicates::{DuplicateRule, find_duplicates};
use crate::user_rules::{self, forced_tiers};

const RULES_FILTER: FileFilter = FileFilter {
    name: "Oxisort rules",
    extensions: &["json"],
    default_file_name: "oxisort-rules.json",
};

/// The user's rules of a game, plus what the rule editor needs to offer.
#[derive(Debug, Serialize, specta::Type)]
pub struct UserRules {
    pub rules: RuleSet,
    /// A note per rule, by mod id and rule key.
    pub comments: RuleComments,
    /// Names of the game's tiers, in load order (see `SortRules`).
    pub tiers: Vec<String>,
    /// The tier that forces a mod to load early, if the game has one.
    pub top_tier: Option<String>,
    /// The tier that forces a mod to load late, if the game has one.
    pub bottom_tier: Option<String>,
    pub duplicates: Vec<DuplicateRule>,
}

/// What changed after saving rules.
#[derive(Debug, Serialize, specta::Type)]
pub struct SavedRules {
    /// The notes that were kept (those of rules that still exist).
    pub comments: RuleComments,
    pub duplicates: Vec<DuplicateRule>,
}

/// What an import replaced the user's data with.
#[derive(Debug, Serialize, specta::Type)]
pub struct ImportedRules {
    pub rules: u32,
    pub ignored: u32,
}

#[tauri::command]
#[specta::specta]
pub fn get_user_rules(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<UserRules, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let sort_rules = adapter.sort_rules();
    let (top_tier, bottom_tier) = forced_tiers(&sort_rules);
    let rules = user_rules::load(&state.config_dir, &game_id);
    let community = community_set(&state.config_dir, &game_id, adapter.as_ref())?;
    Ok(UserRules {
        comments: comments::pruned(comments::load(&state.config_dir, &game_id), &rules),
        duplicates: find_duplicates(&rules, community.as_ref()),
        rules,
        tiers: sort_rules.tiers.into_iter().map(|tier| tier.name).collect(),
        top_tier,
        bottom_tier,
    })
}

/// Saves the user's rules and their notes, and applies the rules to the
/// scanned game right away, so the next sort and validation use them (no
/// rescan needed).
#[tauri::command]
#[specta::specta]
pub async fn save_user_rules(
    state: State<'_, AppState>,
    game_id: String,
    rules: RuleSet,
    comments: RuleComments,
) -> Result<SavedRules, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    let id = game_id.clone();
    let (effective, saved) = tauri::async_runtime::spawn_blocking(move || {
        store(&base, &id, adapter.as_ref(), &rules, comments)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    state.set_rules(&game_id, effective)?;
    Ok(saved)
}

/// Asks where to save and writes the user's rules, notes and ignored issues
/// there. Returns the file's path, or `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn export_user_rules(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<String>, CommandError> {
    state.adapter(&game_id)?;
    let Some(path) = ask_path(app, RULES_FILTER, Dialog::Save).await? else {
        return Ok(None);
    };
    let base = &state.config_dir;
    let rules = user_rules::load(base, &game_id);
    let comments = comments::pruned(comments::load(base, &game_id), &rules);
    let ignored = ignored_issues::load(base, &game_id);
    bundle::export(&path, &RulesBundle::new(rules, comments, ignored))?;
    Ok(Some(path.display().to_string()))
}

/// Asks for a file made by [`export_user_rules`] and replaces the user's rules,
/// notes and ignored issues with its content. `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn import_user_rules(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<ImportedRules>, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let Some(path) = ask_path(app, RULES_FILTER, Dialog::Open).await? else {
        return Ok(None);
    };
    let base = state.config_dir.clone();
    let id = game_id.clone();
    let (effective, imported) = tauri::async_runtime::spawn_blocking(move || {
        replace_with_file(&base, &id, adapter.as_ref(), &path)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    state.set_rules(&game_id, effective)?;
    Ok(Some(imported))
}

fn community_set(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Option<RuleSet>, CommandError> {
    Ok(community_rules::load(base, game_id, adapter)?.map(|(set, _)| set))
}

type Effective = Option<RuleSet>;

/// Saves `rules` and the notes that still belong to them.
fn store(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
    rules: &RuleSet,
    notes: RuleComments,
) -> Result<(Effective, SavedRules), CommandError> {
    user_rules::save(base, game_id, rules)?;
    let notes = comments::pruned(notes, rules);
    comments::save(base, game_id, &notes)?;
    let community = community_set(base, game_id, adapter)?;
    let saved = SavedRules {
        comments: notes,
        duplicates: find_duplicates(rules, community.as_ref()),
    };
    Ok((user_rules::effective(community, rules), saved))
}

fn replace_with_file(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
    path: &Path,
) -> Result<(Effective, ImportedRules), CommandError> {
    let bundle = bundle::import(path)?;
    ignored_issues::save(base, game_id, &bundle.ignored)?;
    let imported = ImportedRules {
        rules: user_rules::rule_keys(&bundle.rules).len() as u32,
        ignored: bundle.ignored.len() as u32,
    };
    let (effective, _) = store(base, game_id, adapter, &bundle.rules, bundle.comments)?;
    Ok((effective, imported))
}
