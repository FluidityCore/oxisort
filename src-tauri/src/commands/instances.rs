use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use oxisort_core::{FileFilter, GameAdapter, GamePaths};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

use super::lists::{Dialog, ask_path, ask_path_in};
use crate::error::CommandError;
use crate::instance_import::{self, Context, ListOrigin, PendingImport, Source};
use crate::instances::{self, Instance, InstanceSummary, Seed};
use crate::mod_patches::Context as PatchContext;
use crate::settings::{self, GameSettings};
use crate::state::AppState;

const BACKUP_FILTER: FileFilter = FileFilter {
    name: "Instance backup",
    extensions: &["zip"],
    default_file_name: "instance-backup.zip",
};

const COVER_FILTER: FileFilter = FileFilter {
    name: "Instance cover",
    extensions: &["png", "jpg", "jpeg", "webp"],
    default_file_name: "cover.png",
};

#[tauri::command]
#[specta::specta]
pub async fn set_instance_cover(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<bool, CommandError> {
    game_of(&state, &game_id)?;
    let Some(path) = ask_path(app, COVER_FILTER, Dialog::Open).await? else {
        return Ok(false);
    };
    let base = state.config_dir.clone();
    blocking(move || instances::set_cover(&base, &game_id, &path)).await?;
    Ok(true)
}

#[tauri::command]
#[specta::specta]
pub async fn clear_instance_cover(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), CommandError> {
    game_of(&state, &game_id)?;
    let base = state.config_dir.clone();
    blocking(move || instances::clear_cover(&base, &game_id)).await
}

#[tauri::command]
#[specta::specta]
pub async fn instance_cover(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<super::details::RawBytes, CommandError> {
    game_of(&state, &game_id)?;
    let base = state.config_dir.clone();
    blocking(move || instances::read_cover(&base, &game_id).map(super::details::RawBytes)).await
}

/// The game of `key`, once it is known to be a registered one.
fn game_of<'a>(state: &AppState, key: &'a str) -> Result<&'a str, CommandError> {
    let (game, _) =
        instances::split_key(key).ok_or_else(|| CommandError::UnknownGame(key.to_string()))?;
    state.adapter(game)?;
    Ok(game)
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// The instances of the game `game_id` names (an instance key works too).
#[tauri::command]
#[specta::specta]
pub async fn list_instances(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<Instance>, CommandError> {
    let game = game_of(&state, &game_id)?.to_string();
    let base = state.config_dir.clone();
    blocking(move || Ok(instances::list(&base, &game))).await
}

#[tauri::command]
#[specta::specta]
pub async fn reorder_instances(
    state: State<'_, AppState>,
    game_id: String,
    keys: Vec<String>,
) -> Result<(), CommandError> {
    let game = game_of(&state, &game_id)?.to_string();
    let base = state.config_dir.clone();
    blocking(move || instances::reorder(&base, &game, &keys)).await
}

/// Card details from each instance's resolved paths; unavailable fields stay null.
#[tauri::command]
#[specta::specta]
pub async fn list_instance_summaries(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<InstanceSummary>, CommandError> {
    let adapter = state.adapter(game_of(&state, &game_id)?)?;
    let base = state.config_dir.clone();
    blocking(move || Ok(instances::summaries(&base, adapter.as_ref()))).await
}

/// Makes an instance of the game `game_id` names, started as `seed` says.
#[tauri::command]
#[specta::specta]
pub async fn create_instance(
    state: State<'_, AppState>,
    game_id: String,
    name: String,
    seed: Seed,
) -> Result<Instance, CommandError> {
    let adapter = state.adapter(game_of(&state, &game_id)?)?;
    let base = state.config_dir.clone();
    blocking(move || crate::separate_version::create(&base, adapter.as_ref(), &name, &seed)).await
}

/// Makes an instance of the game `game_id` names with the folders of `from` and
/// the list `origin` names as its own. A file or saved game is asked for first;
/// `None` if the user cancelled. If the list can't be read, nothing is created.
#[tauri::command]
#[specta::specta]
pub async fn create_instance_from_list(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    name: String,
    from: String,
    origin: ListOrigin,
) -> Result<Option<Instance>, CommandError> {
    let game = game_of(&state, &game_id)?;
    let adapter = state.adapter(game)?;
    if game_of(&state, &from)? != game || !instances::exists(&state.config_dir, &from) {
        return Err(CommandError::UnknownGame(from));
    }
    let scanned = source_mods(&state, adapter.clone(), &from).await?;
    let Some(source) = pick_source(app, adapter.as_ref(), &scanned.paths, origin).await? else {
        return Ok(None);
    };
    let (base, catalog) = (state.config_dir.clone(), state.catalog(&from)?);
    blocking(move || {
        let installed: HashSet<String> = scanned
            .mods
            .iter()
            .map(|found| found.id.id.clone())
            .collect();
        let context = Context {
            adapter: adapter.as_ref(),
            base: &base,
            from: &from,
            paths: &scanned.paths,
            installed: &installed,
            catalog,
        };
        let imported = instance_import::read(&source, &context)?;
        instance_import::create(&base, adapter.as_ref(), &name, &from, &imported, &scanned)
    })
    .await
    .map(Some)
}

/// The paths, mods and game version of `from`, scanning it if the app hasn't yet.
async fn source_mods(
    state: &AppState,
    adapter: Arc<dyn GameAdapter>,
    from: &str,
) -> Result<PatchContext, CommandError> {
    let known = state.with_game(from, |game| PatchContext {
        paths: game.paths.clone(),
        mods: game.mods.clone(),
        version: game.version.clone(),
    });
    match known {
        Err(CommandError::NotScanned(_)) => {
            let found = settings::load(&state.config_dir, from);
            blocking(move || {
                let paths = settings::resolve_paths(adapter.as_ref(), &found)?;
                let mods = adapter.scan_mods(&paths).mods;
                let version = adapter.game_version(&paths);
                Ok(PatchContext {
                    paths,
                    mods,
                    version,
                })
            })
            .await
        }
        known => known,
    }
}

async fn pick_source(
    app: AppHandle,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    origin: ListOrigin,
) -> Result<Option<Source>, CommandError> {
    match origin {
        ListOrigin::Link { link } => Ok(Some(Source::Link(link.trim().into()))),
        ListOrigin::Collection { link } => Ok(Some(Source::Collection(link.trim().into()))),
        ListOrigin::File => {
            let picked = ask_path(app, adapter.mod_list_filter(), Dialog::Open).await?;
            Ok(picked.map(Source::File))
        }
        ListOrigin::Save => {
            let start = adapter.saves_dir(paths);
            let picked = ask_path_in(app, adapter.save_filter(), Dialog::Open, start).await?;
            Ok(picked.map(Source::Save))
        }
    }
}

/// What the instance `game_id` imported from a list still has to review, once.
#[tauri::command]
#[specta::specta]
pub async fn take_pending_import(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<PendingImport>, CommandError> {
    game_of(&state, &game_id)?;
    let base = state.config_dir.clone();
    blocking(move || instance_import::take_pending(&base, &game_id)).await
}

/// Converts an existing instance to a separate installation with its own data.
#[tauri::command]
#[specta::specta]
pub async fn separate_instance(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    game_dir: String,
    copy_config: bool,
) -> Result<(), CommandError> {
    let adapter = state.adapter(game_of(&state, &game_id)?)?;
    let base = state.config_dir.clone();
    let key = game_id.clone();
    blocking(move || {
        crate::separate_version::configure(
            &base,
            adapter.as_ref(),
            &key,
            &key,
            &PathBuf::from(game_dir),
            copy_config,
        )
    })
    .await?;
    state.forget(&game_id)?;
    app.emit("instance-paths-changed", &game_id)
        .map_err(|error| CommandError::Internal(error.to_string()))
}

#[tauri::command]
#[specta::specta]
pub async fn pick_instance_game_dir(app: AppHandle) -> Result<Option<String>, CommandError> {
    blocking(move || {
        if let Some(path) = std::env::var_os("OXISORT_DIALOG_PATH").filter(|p| !p.is_empty()) {
            return Ok(Some(path.to_string_lossy().into_owned()));
        }
        Ok(app
            .dialog()
            .file()
            .blocking_pick_folder()
            .and_then(|file| file.into_path().ok())
            .map(|path| path.display().to_string()))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub fn rename_instance(
    state: State<'_, AppState>,
    game_id: String,
    name: String,
) -> Result<Instance, CommandError> {
    game_of(&state, &game_id)?;
    instances::rename(&state.config_dir, &game_id, &name)
}

/// Deletes the instance `game_id` with its settings, history and lists. The
/// Default instance can't be deleted, and the game's own files are never touched.
#[tauri::command]
#[specta::specta]
pub async fn delete_instance(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), CommandError> {
    game_of(&state, &game_id)?;
    let base = state.config_dir.clone();
    let key = game_id.clone();
    blocking(move || instances::delete(&base, &key)).await?;
    state.forget(&game_id)
}

/// Asks where to save, then packs the instance into a zip there. Returns the
/// file's path, or `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn backup_instance(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<String>, CommandError> {
    game_of(&state, &game_id)?;
    let Some(archive) = ask_path(app, BACKUP_FILTER, Dialog::Save).await? else {
        return Ok(None);
    };
    let base = state.config_dir.clone();
    let shown = archive.display().to_string();
    blocking(move || instances::backup(&base, &game_id, &archive)).await?;
    Ok(Some(shown))
}

/// Asks for a backup made by [`backup_instance`] and makes an instance of
/// the game `game_id` names from it. `None` if the user cancelled.
#[tauri::command]
#[specta::specta]
pub async fn restore_instance(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Option<Instance>, CommandError> {
    game_of(&state, &game_id)?;
    let Some(archive) = ask_path(app, BACKUP_FILTER, Dialog::Open).await? else {
        return Ok(None);
    };
    let base = state.config_dir.clone();
    let adapters = state.adapters();
    let restored = blocking(move || {
        let restored = instances::restore(&base, &archive, |game| {
            adapters.iter().any(|adapter| adapter.id().as_str() == game)
        })?;
        if let Some(adapter) = adapters.iter().find(|adapter| {
            instances::split_key(&restored.key)
                .is_some_and(|(game, _)| game == adapter.id().as_str())
        }) {
            crate::separate_version::rebind(&base, adapter.as_ref(), &restored.key)?;
        }
        Ok(restored)
    })
    .await?;
    Ok(Some(restored))
}

/// Sets or clears the folder with the game's config the instance uses.
#[tauri::command]
#[specta::specta]
pub fn set_config_dir(
    state: State<'_, AppState>,
    game_id: String,
    config_dir: Option<String>,
) -> Result<GameSettings, CommandError> {
    state.adapter(&game_id)?;
    let mut current = settings::load(&state.config_dir, &game_id);
    if current.private_data_dir.is_some() {
        return Err(CommandError::Unavailable(
            "this instance manages its config folder".into(),
        ));
    }
    current.config_dir = config_dir
        .map(|dir| PathBuf::from(dir.trim()))
        .filter(|dir| !dir.as_os_str().is_empty());
    settings::save(&state.config_dir, &game_id, &current)?;
    Ok(current)
}
