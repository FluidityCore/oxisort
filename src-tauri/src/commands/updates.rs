use std::collections::HashMap;

use oxisort_core::RemoteVersion;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::commands::steamcmd::{Download, begin_download, layout_of};
use crate::commands::subscribe;
use crate::error::CommandError;
use crate::github_mods::{Env, GithubUpdate, UpdateReport};
use crate::state::AppState;
use crate::steam_helper::{self, Outcome, Request};
use crate::steam_workshop::{self, RemoteItem};
use crate::update_all::{self, AvailableUpdates, UpdateAllReport, UpdateSources};

/// An installed mod whose remote copy is newer than the installed one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ModUpdate {
    pub mod_id: String,
    pub title: String,
    /// Seconds since the Unix epoch.
    pub local_updated: u64,
    /// Seconds since the Unix epoch.
    pub remote_updated: u64,
    /// The mod's id in the remote catalog (its Workshop id).
    pub remote_id: String,
    pub url: String,
}

/// The real sources of updates for one game: Steam's Web API, the GitHub
/// records, SteamCMD and the Steam helper. Everything blocks.
struct GameSources {
    app: AppHandle,
    game_id: String,
}

impl GameSources {
    fn state(&self) -> State<'_, AppState> {
        self.app.state::<AppState>()
    }
}

impl UpdateSources for GameSources {
    fn github_updates(&self) -> Result<Vec<GithubUpdate>, CommandError> {
        match Env::new(&self.state(), &self.game_id) {
            Ok(env) => env.check_updates(),
            // The game has no folder to install GitHub mods into.
            Err(CommandError::Unavailable(_)) => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    fn update_github(&self, mod_ids: &[String]) -> UpdateReport {
        Env::new(&self.state(), &self.game_id).map_or_else(
            |error| UpdateReport::failing(mod_ids, &error),
            |env| env.update(mod_ids),
        )
    }

    fn workshop_updates(&self) -> Result<Vec<ModUpdate>, CommandError> {
        let state = self.state();
        let adapter = state.adapter(&self.game_id)?;
        let paths = state.with_game(&self.game_id, |game| game.paths.clone())?;
        let installed = adapter.installed_remote_versions(&paths)?;
        let ids: Vec<String> = installed.iter().map(|v| v.remote_id.clone()).collect();
        let updates = outdated(&installed, &steam_workshop::fetch_items(&ids)?);
        let pages = updates
            .iter()
            .map(|update| (update.mod_id.clone(), update.url.clone()))
            .collect();
        state.store_update_pages(&self.game_id, pages)?;
        Ok(updates)
    }

    fn steamcmd_installed(&self) -> bool {
        layout_of(&self.state()).is_installed()
    }

    fn steamcmd_download(&self, ids: &[String]) -> Result<(), CommandError> {
        // Validated, so files an item already has are checked and replaced.
        let download = Download {
            validate: true,
            ..Download::default()
        };
        begin_download(&self.state(), &self.game_id, ids, download)
    }

    fn steam_download(&self, ids: &[String]) -> Result<Outcome, CommandError> {
        let app_id = self
            .state()
            .adapter(&self.game_id)?
            .steam_app_id()
            .ok_or_else(|| CommandError::Unavailable(format!("{} isn't on Steam", self.game_id)))?;
        steam_helper::run_blocking(Request::Subscribe, app_id, &subscribe::plan(ids)?)
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// Asks every source of updates (the remote catalog for the mods that come
/// from it, and the GitHub repositories of the mods installed from there) about
/// the installed mods, and returns the ones with a newer version. Needs a
/// scanned game.
#[tauri::command]
#[specta::specta]
pub async fn check_mod_updates(
    app: AppHandle,
    game_id: String,
) -> Result<AvailableUpdates, CommandError> {
    blocking(move || update_all::check(&GameSources { app, game_id })).await
}

/// Updates the GitHub mods to their latest release and downloads the newer
/// Workshop items, with SteamCMD when it is installed and through Steam if not.
/// A SteamCMD download goes on in the background: follow it with
/// `steamcmd_download_status`.
#[tauri::command]
#[specta::specta]
pub async fn update_all_mods(
    app: AppHandle,
    game_id: String,
    github_ids: Vec<String>,
    workshop_ids: Vec<String>,
) -> Result<UpdateAllReport, CommandError> {
    blocking(move || {
        let sources = GameSources { app, game_id };
        Ok(update_all::update_all(&sources, &github_ids, &workshop_ids))
    })
    .await
}

/// Opens the page of a mod listed by the last [`check_mod_updates`].
#[tauri::command]
#[specta::specta]
pub fn open_update_page(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mod_id: String,
) -> Result<(), CommandError> {
    let url = state
        .update_page(&game_id, &mod_id)?
        .ok_or(CommandError::UnknownMod(mod_id))?;
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|error| CommandError::File(format!("{url}: {error}")))
}

/// The installed mods whose remote item is newer, in installed order.
fn outdated(installed: &[RemoteVersion], remote: &[RemoteItem]) -> Vec<ModUpdate> {
    let by_id: HashMap<&str, &RemoteItem> =
        remote.iter().map(|item| (item.id.as_str(), item)).collect();
    installed
        .iter()
        .filter_map(|local| {
            let item = by_id.get(local.remote_id.as_str())?;
            (item.time_updated > local.local_updated).then(|| ModUpdate {
                mod_id: local.mod_id.clone(),
                title: if item.title.is_empty() {
                    local.mod_id.clone()
                } else {
                    item.title.clone()
                },
                local_updated: local.local_updated,
                remote_updated: item.time_updated,
                remote_id: item.id.clone(),
                url: steam_workshop::page_url(&item.id),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(mod_id: &str, remote_id: &str, local_updated: u64) -> RemoteVersion {
        RemoteVersion {
            mod_id: mod_id.into(),
            remote_id: remote_id.into(),
            local_updated,
        }
    }

    fn remote(id: &str, title: &str, time_updated: u64) -> RemoteItem {
        RemoteItem {
            id: id.into(),
            title: title.into(),
            time_updated,
        }
    }

    #[test]
    fn lists_only_strictly_newer_remote_items() {
        let installed = [
            local("a.old", "1", 100),
            local("b.same", "2", 200),
            local("c.ahead", "3", 300),
            local("d.gone", "4", 400),
            local("e.untitled", "5", 500),
        ];
        let remote = [
            remote("1", "Old", 150),
            remote("2", "Same", 200),
            remote("3", "Ahead", 250),
            remote("5", "", 600),
        ];
        let updates = outdated(&installed, &remote);
        assert_eq!(
            updates,
            vec![
                ModUpdate {
                    mod_id: "a.old".into(),
                    title: "Old".into(),
                    local_updated: 100,
                    remote_updated: 150,
                    remote_id: "1".into(),
                    url: "https://steamcommunity.com/sharedfiles/filedetails/?id=1".into(),
                },
                ModUpdate {
                    mod_id: "e.untitled".into(),
                    title: "e.untitled".into(),
                    local_updated: 500,
                    remote_updated: 600,
                    remote_id: "5".into(),
                    url: "https://steamcommunity.com/sharedfiles/filedetails/?id=5".into(),
                },
            ]
        );
    }
}
