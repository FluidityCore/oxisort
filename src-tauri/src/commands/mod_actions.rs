use std::path::PathBuf;

use tauri::State;

use crate::commands::steamcmd::{Download, Replaces, begin_download, layout_of};
use crate::error::CommandError;
use crate::mod_actions::kind::{self, Kind, SteamCmdMod, Target};
use crate::mod_actions::{self, ModActionResult, blocking};
use crate::process::Phase;
use crate::state::AppState;

fn app_id_of(state: &AppState, game_id: &str) -> Result<u32, CommandError> {
    state
        .adapter(game_id)?
        .steam_app_id()
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} isn't on Steam")))
}

/// Where SteamCMD puts the items it downloaded for the game, if the game is on Steam.
fn steamcmd_content(state: &AppState, game_id: &str) -> Result<Option<PathBuf>, CommandError> {
    let app_id = state.adapter(game_id)?.steam_app_id();
    Ok(app_id.map(|app_id| layout_of(state).content_dir(app_id)))
}

/// Whether clearing out a mod keeps its `.dds` textures: only in games whose
/// textures todds optimizes, where they took a while to make.
fn keeps_dds(state: &AppState, game_id: &str) -> Result<bool, CommandError> {
    Ok(state.adapter(game_id)?.texture_folder().is_some())
}

/// The scanned mods in `ids`, if all are of a kind in `allowed`.
fn targets_of(
    state: &AppState,
    game_id: &str,
    ids: &[String],
    allowed: &[Kind],
    action: &str,
) -> Result<Vec<Target>, CommandError> {
    let content = steamcmd_content(state, game_id)?;
    state.with_game(game_id, |game| {
        kind::plan(&game.mods, ids, content.as_deref(), allowed, action)
    })?
}

/// Moves everything of local and SteamCMD mods but their `.dds` textures to the
/// recycle bin.
#[tauri::command]
#[specta::specta]
pub async fn delete_mods_keep_dds(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<ModActionResult, CommandError> {
    let allowed = [Kind::Local, Kind::SteamCmd];
    let targets = targets_of(&state, &game_id, &mod_ids, &allowed, "be deleted")?;
    blocking(move || mod_actions::clear_out(&targets, true)).await
}

/// Unsubscribes from Workshop mods through Steam and moves their folders to the
/// recycle bin without waiting for Steam to remove them.
#[tauri::command]
#[specta::specta]
pub async fn delete_and_unsubscribe_mods(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<ModActionResult, CommandError> {
    let app_id = app_id_of(&state, &game_id)?;
    let targets = targets_of(&state, &game_id, &mod_ids, &[Kind::Workshop], "be deleted")?;
    mod_actions::delete_and_unsubscribe(app_id, targets).await
}

/// Unsubscribes from Workshop mods and subscribes again, so Steam downloads them anew.
/// Their folders are cleared out first, keeping the `.dds` textures in games whose
/// textures can be optimized.
#[tauri::command]
#[specta::specta]
pub async fn resubscribe_mods(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<ModActionResult, CommandError> {
    let app_id = app_id_of(&state, &game_id)?;
    let keep_dds = keeps_dds(&state, &game_id)?;
    let action = "be subscribed to again";
    let targets = targets_of(&state, &game_id, &mod_ids, &[Kind::Workshop], action)?;
    mod_actions::resubscribe(app_id, targets, keep_dds).await
}

/// Copies Workshop and SteamCMD mods into the game's local mods folder, then
/// unsubscribes from the Workshop ones and unlinks the SteamCMD ones.
#[tauri::command]
#[specta::specta]
pub async fn convert_mods_to_local(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<ModActionResult, CommandError> {
    let app_id = app_id_of(&state, &game_id)?;
    let install_dir = install_dir_of(&state, &game_id)?;
    let allowed = [Kind::Workshop, Kind::SteamCmd];
    let targets = targets_of(&state, &game_id, &mod_ids, &allowed, "be made local")?;
    mod_actions::convert_to_local(app_id, install_dir, targets).await
}

/// Subscribes to the Workshop item of local mods, then moves the local copies to
/// the recycle bin.
#[tauri::command]
#[specta::specta]
pub async fn convert_mods_to_workshop(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<ModActionResult, CommandError> {
    let app_id = app_id_of(&state, &game_id)?;
    let action = "be moved to the Workshop";
    let targets = targets_of(&state, &game_id, &mod_ids, &[Kind::Local], action)?;
    mod_actions::convert_to_workshop(app_id, targets).await
}

/// Starts downloading the Workshop item of local mods with SteamCMD, in the
/// background; the local copy of each is moved to the recycle bin once its
/// download is linked. Follow it with `steamcmd_download_status`.
#[tauri::command]
#[specta::specta]
pub fn convert_mods_to_steamcmd(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<(), CommandError> {
    let action = "be moved to SteamCMD";
    let targets = targets_of(&state, &game_id, &mod_ids, &[Kind::Local], action)?;
    let (ids, replaces) = replacements(&targets)?;
    begin_download(
        &state,
        &game_id,
        &ids,
        Download {
            validate: false,
            replaces,
        },
    )
}

/// The Workshop items to download, and the local folder each one replaces.
fn replacements(targets: &[Target]) -> Result<(Vec<String>, Replaces), CommandError> {
    let mut ids = Vec::new();
    let mut replaces = Vec::new();
    for target in targets {
        let id = target.item_id()?;
        if target.path.file_name().is_some_and(|name| name == id) {
            return Err(CommandError::Unavailable(format!(
                "The folder of {} is already named after its Workshop item",
                target.mod_id
            )));
        }
        ids.push(id.to_string());
        replaces.push((id.to_string(), target.path.clone()));
    }
    Ok((ids, replaces))
}

/// Clears out the SteamCMD copy of these Workshop items (but for the `.dds`
/// textures in games whose textures can be optimized), and downloads them again
/// in the background with SteamCMD, checking every file. Follow it with
/// `steamcmd_download_status`.
#[tauri::command]
#[specta::specta]
pub async fn redownload_steamcmd_mods(
    state: State<'_, AppState>,
    game_id: String,
    workshop_ids: Vec<String>,
) -> Result<(), CommandError> {
    ensure_download_possible(&state)?;
    let keep_dds = keeps_dds(&state, &game_id)?;
    let targets = installed_copies(&state, &game_id, &workshop_ids)?;
    let cleared = blocking(move || mod_actions::clear_out(&targets, keep_dds)).await?;
    if let Some(failure) = cleared.failed.first() {
        return Err(CommandError::Unavailable(format!(
            "{}: {}",
            failure.mod_id, failure.reason
        )));
    }
    let download = Download {
        validate: true,
        replaces: Vec::new(),
    };
    begin_download(&state, &game_id, &workshop_ids, download)
}

/// The scanned mods SteamCMD downloaded for these items; items never downloaded have none.
fn installed_copies(
    state: &AppState,
    game_id: &str,
    workshop_ids: &[String],
) -> Result<Vec<Target>, CommandError> {
    let Some(content) = steamcmd_content(state, game_id)? else {
        return Ok(Vec::new());
    };
    state.with_game(game_id, |game| {
        kind::steamcmd_targets(&game.mods, &content, workshop_ids)
    })
}

/// Fails before anything is removed if SteamCMD can't download right now.
fn ensure_download_possible(state: &AppState) -> Result<(), CommandError> {
    if !layout_of(state).is_installed() {
        return Err(CommandError::Unavailable(
            "SteamCMD isn't installed. Install it in Settings first.".into(),
        ));
    }
    if state.steamcmd.status().phase == Phase::Running {
        return Err(CommandError::Unavailable(
            "A SteamCMD download is already running".into(),
        ));
    }
    Ok(())
}

fn install_dir_of(state: &AppState, game_id: &str) -> Result<PathBuf, CommandError> {
    let adapter = state.adapter(game_id)?;
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    adapter.install_dir(&paths).ok_or_else(|| {
        CommandError::Unavailable(format!(
            "{} has no folder to install mods into",
            adapter.display_name()
        ))
    })
}

/// The scanned mods that SteamCMD downloaded and their Workshop items, which the
/// UI can't tell from local mods.
#[tauri::command]
#[specta::specta]
pub fn steamcmd_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<SteamCmdMod>, CommandError> {
    let Some(content): Option<PathBuf> = steamcmd_content(&state, &game_id)? else {
        return Ok(Vec::new());
    };
    state.with_game(&game_id, |game| kind::steamcmd_mods(&game.mods, &content))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn local(mod_id: &str, folder: &str, item: Option<&str>) -> Target {
        Target {
            mod_id: mod_id.into(),
            name: mod_id.into(),
            path: Path::new("Mods").join(folder),
            kind: Kind::Local,
            workshop_id: item.map(str::to_string),
        }
    }

    #[test]
    fn each_local_mod_replaces_the_item_it_comes_from() {
        let targets = [
            local("a", "a-folder", Some("11")),
            local("b", "b", Some("22")),
        ];
        let (ids, replaces) = replacements(&targets).expect("planned");
        assert_eq!(ids, ["11", "22"]);
        assert_eq!(
            replaces[0],
            ("11".to_string(), Path::new("Mods").join("a-folder"))
        );
    }

    #[test]
    fn refuses_mods_without_an_item_or_already_named_after_it() {
        let nameless = replacements(&[local("a", "a", None)]);
        assert!(matches!(nameless, Err(CommandError::Unavailable(_))));
        let named = replacements(&[local("a", "11", Some("11"))]);
        assert!(matches!(named, Err(CommandError::Unavailable(_))));
    }
}
