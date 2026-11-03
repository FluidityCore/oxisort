use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use oxisort_core::{GameAdapter, Mod};
use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::state::{AppState, LoadedGame};
use crate::todds::args::{self, Preset};
use crate::todds::job::{self, Plan, ToddsJob, ToddsStatus};
use crate::todds::orphans::{self, Sweep};
use crate::todds::{self, Layout, ToddsSettings, install};

/// todds' state and options, for Settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ToddsInfo {
    pub installed: bool,
    /// The release that was installed, if known.
    pub version: Option<String>,
    pub settings: ToddsSettings,
}

fn info_of(state: &AppState) -> ToddsInfo {
    let settings = todds::load_settings(&state.config_dir);
    let layout = Layout::new(&state.config_dir);
    ToddsInfo {
        installed: layout.is_installed(),
        version: layout.version(),
        settings,
    }
}

#[tauri::command]
#[specta::specta]
pub fn todds_info(state: State<'_, AppState>) -> ToddsInfo {
    info_of(&state)
}

/// Downloads the latest todds from GitHub and unpacks it, replacing the copy
/// already there.
#[tauri::command]
#[specta::specta]
pub async fn install_todds(state: State<'_, AppState>) -> Result<ToddsInfo, CommandError> {
    if state.todds.is_running() {
        return Err(CommandError::Unavailable(
            "todds can't be installed while it is running".into(),
        ));
    }
    let layout = Layout::new(&state.config_dir);
    tauri::async_runtime::spawn_blocking(move || {
        install::install(&layout)
            .inspect_err(|error| log::error!("couldn't install todds: {error:?}"))
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))??;
    Ok(info_of(&state))
}

#[tauri::command]
#[specta::specta]
pub fn set_todds_options(
    state: State<'_, AppState>,
    settings: ToddsSettings,
) -> Result<ToddsInfo, CommandError> {
    let settings = ToddsSettings {
        custom_args: settings.custom_args.trim().to_string(),
        ..settings
    };
    settings.custom_preset()?;
    todds::save_settings(&state.config_dir, &settings)?;
    Ok(info_of(&state))
}

/// Starts todds over the folders of the scanned mods `mod_ids`, in the
/// background, with the saved options. Follow it with [`todds_status`]. Needs
/// todds installed and a game whose textures can be optimized.
#[tauri::command]
#[specta::specta]
pub fn start_todds(
    state: State<'_, AppState>,
    game_id: String,
    preset: Preset,
    mod_ids: Vec<String>,
) -> Result<(), CommandError> {
    let adapter = state.adapter(&game_id)?;
    let folder = texture_folder(adapter.as_ref())?;
    // Before the folder list is rewritten under a run that is still reading it.
    state.todds.ensure_idle()?;
    let layout = Layout::new(&state.config_dir);
    if !layout.is_installed() {
        return Err(CommandError::Unavailable(
            "todds isn't installed. Install it in Settings first.".into(),
        ));
    }
    let folders = state.with_game(&game_id, |game| mod_folders(game, &mod_ids))??;
    let settings = todds::load_settings(&state.config_dir);
    let plan = prepare(&layout, preset, folder, &settings, &folders)?;
    let count = u32::try_from(folders.len()).unwrap_or(u32::MAX);
    state.todds.begin(preset, settings.dry_run, count)?;
    spawn_run(Arc::clone(&state.todds), plan);
    Ok(())
}

/// The folder todds is limited to, or why the game's textures can't be optimized.
fn texture_folder(adapter: &dyn GameAdapter) -> Result<&'static str, CommandError> {
    adapter.texture_folder().ok_or_else(|| {
        CommandError::Unavailable(format!(
            "{} textures can't be optimized",
            adapter.display_name()
        ))
    })
}

/// The folder of each scanned mod in `ids`, once each (the first copy scanned,
/// as everywhere else), or why one of them can't be used.
fn mod_folders(game: &LoadedGame, ids: &[String]) -> Result<Vec<PathBuf>, CommandError> {
    let mut seen = HashSet::new();
    let mut folders = Vec::new();
    for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
        let folder = game
            .mod_folder(id)
            .ok_or_else(|| CommandError::UnknownMod(id.clone()))?;
        if folder.is_dir() {
            folders.push(folder);
        }
    }
    if folders.is_empty() {
        return Err(CommandError::Unavailable(
            "None of the mods has a folder to process".into(),
        ));
    }
    Ok(folders)
}

/// Writes the list of folders todds reads and the arguments to run it with.
fn prepare(
    layout: &Layout,
    preset: Preset,
    texture_folder: &str,
    settings: &ToddsSettings,
    folders: &[PathBuf],
) -> Result<Plan, CommandError> {
    let list: String = folders
        .iter()
        .map(|folder| format!("{}\n", folder.display()))
        .collect();
    let file = layout.paths_file();
    let file_error =
        |error: std::io::Error| CommandError::File(format!("{}: {error}", file.display()));
    fs::create_dir_all(layout.install_dir()).map_err(file_error)?;
    fs::write(&file, list).map_err(file_error)?;
    Ok(Plan {
        program: layout.program(),
        args: run_args(preset, texture_folder, settings, &file)?,
    })
}

/// The built-in preset's arguments, or the user's own when Optimize is set to
/// use them.
fn run_args(
    preset: Preset,
    texture_folder: &str,
    settings: &ToddsSettings,
    input: &Path,
) -> Result<Vec<String>, CommandError> {
    let custom = settings
        .custom_preset()?
        .filter(|_| preset == Preset::Optimize);
    Ok(match custom {
        Some(custom) => args::build_custom(&custom, settings.dry_run, input),
        None => args::build(
            preset,
            texture_folder,
            settings.overwrite,
            settings.dry_run,
            input,
        ),
    })
}

fn spawn_run(job: Arc<ToddsJob>, plan: Plan) {
    thread::spawn(move || job::run(&job, &plan));
}

/// Mod sources whose folders are cleaned of orphan textures: never the game's own.
const ORPHAN_SOURCES: [&str; 2] = ["local", "workshop"];

/// Deletes the DDS files without a PNG next to them from the local and
/// Workshop mods of the scanned game, if the user asked for it in Settings.
/// Does nothing for a game whose textures can't be optimized, or while todds runs.
#[tauri::command]
#[specta::specta]
pub async fn delete_orphan_textures(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Sweep, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let enabled = todds::load_settings(&state.config_dir).delete_orphans_on_start;
    if !enabled || adapter.texture_folder().is_none() || state.todds.is_running() {
        return Ok(Sweep::default());
    }
    let folders = state.with_game(&game_id, |game| orphan_folders(&game.mods))?;
    tauri::async_runtime::spawn_blocking(move || orphans::sweep(&folders))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// The folder of every scanned mod from [`ORPHAN_SOURCES`].
fn orphan_folders(mods: &[Mod]) -> Vec<PathBuf> {
    let from_user = |source: &str| ORPHAN_SOURCES.contains(&source);
    mods.iter()
        .filter(|found| from_user(&found.source))
        .map(|found| found.path.clone())
        .collect()
}

/// The latest todds run's live log.
#[tauri::command]
#[specta::specta]
pub fn todds_status(state: State<'_, AppState>) -> ToddsStatus {
    state.todds.status()
}

/// Stops the running todds.
#[tauri::command]
#[specta::specta]
pub fn cancel_todds(state: State<'_, AppState>) {
    state.todds.cancel();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::ExampleGame;
    use oxisort_core::{GameId, ModId};

    #[test]
    fn a_game_without_a_texture_folder_cannot_be_optimized() {
        assert!(matches!(
            texture_folder(&ExampleGame),
            Err(CommandError::Unavailable(_))
        ));
    }

    #[test]
    fn the_run_reads_the_mod_folders_from_a_list_file() {
        let config = std::env::temp_dir().join(format!("oxisort-todds-{}", std::process::id()));
        let layout = Layout::new(&config);
        let folders = [PathBuf::from("mods/a"), PathBuf::from("mods/b")];
        let settings = ToddsSettings {
            overwrite: true,
            ..ToddsSettings::default()
        };
        let plan =
            prepare(&layout, Preset::Optimize, "Textures", &settings, &folders).expect("plan");
        let list = fs::read_to_string(layout.paths_file()).expect("list");
        let _ = fs::remove_dir_all(&config);
        let expected: String = folders
            .iter()
            .map(|folder| format!("{}\n", folder.display()))
            .collect();
        assert_eq!(list, expected);
        assert!(plan.args.contains(&"-o".to_string()));
        let input = layout.paths_file().display().to_string();
        assert_eq!(plan.args.last(), Some(&input));
    }

    fn mod_from(source: &str, path: &str) -> Mod {
        Mod {
            id: ModId::new(GameId::new("testgame"), path),
            name: path.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: PathBuf::from(path),
            source: source.into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::Value::Null,
        }
    }

    #[test]
    fn only_local_and_workshop_mods_are_cleaned_of_orphans() {
        let mods = [
            mod_from("official", "data/core"),
            mod_from("local", "mods/mine"),
            mod_from("workshop", "steam/123"),
        ];
        assert_eq!(
            orphan_folders(&mods),
            [PathBuf::from("mods/mine"), PathBuf::from("steam/123")]
        );
    }

    #[test]
    fn optimizing_can_use_the_custom_preset_but_cleaning_cannot() {
        let settings = ToddsSettings {
            use_custom_preset: true,
            custom_args: "-f BC7 -ss Sprites".into(),
            ..ToddsSettings::default()
        };
        let input = Path::new("paths.txt");
        let optimize = run_args(Preset::Optimize, "Textures", &settings, input).expect("args");
        assert_eq!(optimize.join(" "), "-f BC7 -ss Sprites -p paths.txt");
        let clean = run_args(Preset::Clean, "Textures", &settings, input).expect("args");
        assert_eq!(clean.join(" "), "-cl -o -ss Textures -t -p paths.txt");
    }

    #[test]
    fn a_custom_preset_with_no_arguments_does_not_run() {
        let settings = ToddsSettings {
            use_custom_preset: true,
            ..ToddsSettings::default()
        };
        let input = Path::new("paths.txt");
        assert!(matches!(
            run_args(Preset::Optimize, "Textures", &settings, input),
            Err(CommandError::Unavailable(_))
        ));
    }
}
