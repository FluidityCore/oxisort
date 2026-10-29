use std::collections::HashSet;
use std::path::Path;

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::error::CommandError;
use crate::state::AppState;
use crate::workshop_browser;
use crate::workshop_downloads::{self, DownloadItem, Selection};

/// An item of the download list, as the list dialog shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct DownloadEntry {
    pub id: String,
    /// Empty when Steam gave no title.
    pub name: String,
    pub installed: bool,
}

/// What adding to the download list did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct AddReport {
    pub added: u32,
    /// Items that were on the list already.
    pub already_listed: u32,
    /// Installed items left out because only the missing ones were asked for.
    pub installed: u32,
}

fn count(items: usize) -> u32 {
    u32::try_from(items).unwrap_or(u32::MAX)
}

fn report_of(selection: &Selection) -> AddReport {
    AddReport {
        added: count(selection.to_add.len()),
        already_listed: count(selection.listed),
        installed: count(selection.installed),
    }
}

fn entries_of(list: Vec<DownloadItem>, installed: &HashSet<String>) -> Vec<DownloadEntry> {
    list.into_iter()
        .map(|item| DownloadEntry {
            installed: installed.contains(&item.id),
            id: item.id,
            name: item.name,
        })
        .collect()
}

/// The game's download list, for a game that is on the Workshop.
fn checked_game(state: &AppState, game_id: &str) -> Result<(), CommandError> {
    let adapter = state.adapter(game_id)?;
    adapter.steam_app_id().ok_or_else(|| {
        CommandError::Unavailable(format!("{} isn't on Steam", adapter.display_name()))
    })?;
    Ok(())
}

/// The items waiting to be downloaded, in the order they were added.
#[tauri::command]
#[specta::specta]
pub fn workshop_download_list(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<DownloadEntry>, CommandError> {
    checked_game(&state, &game_id)?;
    let (installed, _) = workshop_downloads::marks(&state, &game_id);
    Ok(entries_of(
        workshop_downloads::load(&state.config_dir, &game_id),
        &installed,
    ))
}

/// Puts a Workshop item on the download list: `input` is an item id or a
/// Workshop page URL, and a collection adds its items (all of them, or only
/// the ones that aren't installed).
#[tauri::command]
#[specta::specta]
pub async fn add_to_download_list(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    input: String,
    only_missing: bool,
) -> Result<AddReport, CommandError> {
    checked_game(&state, &game_id)?;
    let (installed, listed) = workshop_downloads::marks(&state, &game_id);
    let base = state.config_dir.clone();
    let game = game_id.clone();
    let report = tauri::async_runtime::spawn_blocking(move || {
        add_input(&base, &game, &input, only_missing, &installed, &listed)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    workshop_browser::refresh(&app, &game_id);
    Ok(report)
}

fn add_input(
    base: &Path,
    game_id: &str,
    input: &str,
    only_missing: bool,
    installed: &HashSet<String>,
    listed: &HashSet<String>,
) -> Result<AddReport, CommandError> {
    let page = workshop_downloads::resolve(input)?;
    let selection = workshop_downloads::select(&page.ids, installed, listed, only_missing);
    let names = workshop_downloads::names_of(&selection.to_add);
    let items = selection
        .to_add
        .iter()
        .map(|id| DownloadItem {
            id: id.clone(),
            name: names.get(id).cloned().unwrap_or_default(),
        })
        .collect();
    workshop_downloads::add(base, game_id, items)?;
    Ok(report_of(&selection))
}

/// Takes items off the download list.
#[tauri::command]
#[specta::specta]
pub fn remove_from_download_list(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    workshop_ids: Vec<String>,
) -> Result<(), CommandError> {
    checked_game(&state, &game_id)?;
    workshop_downloads::remove(&state.config_dir, &game_id, &workshop_ids)?;
    workshop_browser::refresh(&app, &game_id);
    Ok(())
}

/// Empties the download list.
#[tauri::command]
#[specta::specta]
pub fn clear_download_list(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), CommandError> {
    checked_game(&state, &game_id)?;
    workshop_downloads::clear(&state.config_dir, &game_id)?;
    workshop_browser::refresh(&app, &game_id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, name: &str) -> DownloadItem {
        DownloadItem {
            id: id.into(),
            name: name.into(),
        }
    }

    #[test]
    fn the_report_counts_each_kind_of_item() {
        let selection = Selection {
            to_add: vec!["1".into(), "2".into()],
            listed: 3,
            installed: 1,
        };
        let expected = AddReport {
            added: 2,
            already_listed: 3,
            installed: 1,
        };
        assert_eq!(report_of(&selection), expected);
    }

    #[test]
    fn entries_tell_which_items_are_installed() {
        let installed: HashSet<String> = ["2".to_string()].into();
        let entries = entries_of(vec![item("1", "One"), item("2", "")], &installed);
        let flags: Vec<(&str, bool)> = entries
            .iter()
            .map(|entry| (entry.id.as_str(), entry.installed))
            .collect();
        assert_eq!(flags, vec![("1", false), ("2", true)]);
        assert_eq!(entries[0].name, "One");
    }
}
