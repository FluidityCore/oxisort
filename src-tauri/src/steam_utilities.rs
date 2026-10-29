//! The Steam fixes of the Troubleshooting dialog. Each one is planned from the
//! game's folders first (what it deletes, what it asks Steam to do), so the
//! user can be shown exactly that before anything is touched.
//!
//! Adapted from RimSort app/controllers/troubleshooting_controller.py and
//! app/utils/acf_utils.py (GPL-3.0).

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use oxisort_core::{GameAdapter, GamePaths};
use oxisort_steam::{acf, appworkshop_acf_path, installed_app_ids, libraries, steamapps_dir};
use serde::{Deserialize, Serialize};

use crate::commands::troubleshooting::ResetFailure;
use crate::commands::unsubscribe::WORKSHOP_SOURCE;
use crate::error::CommandError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum SteamUtility {
    /// Deletes the game's files, except the folder with the user's mods, and has Steam download them again.
    ResetGameFiles,
    /// Deletes every downloaded Workshop mod and has Steam download them again.
    ResetWorkshopMods,
    /// Deletes Steam's folder of unfinished downloads.
    ClearDownloadCache,
    /// Has Steam verify every game installed in the game's Steam libraries.
    RepairLibrary,
    /// Drops the Workshop items that have no folder from Steam's `.acf`.
    CleanOrphanEntries,
}

/// What a utility needs to know about the game.
#[derive(Debug, Clone)]
pub struct Context {
    pub app_id: u32,
    pub game_dir: PathBuf,
    /// The folder with the mods the user owns, which a reset of the game's files keeps.
    pub user_mods: Option<PathBuf>,
    /// The folder where Steam downloads the Workshop mods, if the game has one.
    pub workshop_dir: Option<PathBuf>,
}

/// Entries to drop from a Steam `.acf`, once its backup is made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcfCleanup {
    pub path: PathBuf,
    pub ids: Vec<String>,
}

/// What a utility does. Nothing has been done until [`apply`] and the opening of `urls`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// What the confirmation lists: the names deleted, or the ids Steam is asked about.
    pub items: Vec<String>,
    /// Paths deleted for good.
    pub delete: Vec<PathBuf>,
    /// `steam://` URLs opened afterwards, in order.
    pub urls: Vec<String>,
    pub acf: Option<AcfCleanup>,
}

/// What [`apply`] did.
#[derive(Debug)]
pub struct Outcome {
    pub removed: u32,
    pub failed: Vec<ResetFailure>,
}

pub fn validate_url(app_id: u32) -> String {
    format!("steam://validate/{app_id}")
}

pub fn workshop_download_url(app_id: u32, item_id: &str) -> String {
    format!("steam://workshop_download_item/{app_id}/{item_id}")
}

/// The context of a game that is on Steam.
pub fn context(adapter: &dyn GameAdapter, paths: &GamePaths) -> Result<Context, CommandError> {
    let app_id = adapter.steam_app_id().ok_or_else(|| {
        CommandError::Unavailable(format!("{} isn't on Steam", adapter.display_name()))
    })?;
    Ok(Context {
        app_id,
        game_dir: paths.game_dir.clone(),
        user_mods: adapter.install_dir(paths),
        workshop_dir: paths
            .mod_roots
            .iter()
            .find(|root| root.label == WORKSHOP_SOURCE)
            .map(|root| root.path.clone()),
    })
}

pub fn plan(utility: SteamUtility, context: &Context) -> Result<Plan, CommandError> {
    match utility {
        SteamUtility::ResetGameFiles => reset_game_files(context),
        SteamUtility::ResetWorkshopMods => reset_workshop_mods(context),
        SteamUtility::ClearDownloadCache => clear_download_cache(context),
        SteamUtility::RepairLibrary => repair_library(context),
        SteamUtility::CleanOrphanEntries => clean_orphan_entries(context),
    }
}

/// Deletes what a plan deletes and cleans its `.acf`. A path that can't be
/// deleted is reported and the rest still goes.
pub fn apply(plan: &Plan) -> Result<Outcome, CommandError> {
    let mut outcome = Outcome {
        removed: 0,
        failed: Vec::new(),
    };
    for path in &plan.delete {
        match delete(path) {
            Ok(()) => outcome.removed += 1,
            Err(error) => outcome.failed.push(ResetFailure {
                file: file_name(path),
                reason: error.to_string(),
            }),
        }
    }
    if let Some(cleanup) = &plan.acf {
        clean_acf(cleanup)?;
        outcome.removed += u32::try_from(cleanup.ids.len()).unwrap_or(u32::MAX);
    }
    Ok(outcome)
}

fn reset_game_files(context: &Context) -> Result<Plan, CommandError> {
    steamapps_of(&context.game_dir)?;
    let user_mods = context.user_mods.as_deref().ok_or_else(|| {
        CommandError::Unavailable("the game doesn't say where your mods are".into())
    })?;
    let kept = kept_entry(&context.game_dir, user_mods);
    let delete: Vec<PathBuf> = entries(&context.game_dir)?
        .into_iter()
        .filter(|entry| !is_named(entry, kept.as_deref()))
        .collect();
    Ok(Plan {
        items: names(&delete),
        delete,
        urls: vec![validate_url(context.app_id)],
        acf: None,
    })
}

fn reset_workshop_mods(context: &Context) -> Result<Plan, CommandError> {
    let delete = workshop_folders(workshop_dir_of(context)?)?;
    let items = names(&delete);
    let downloads = items
        .iter()
        .map(|id| workshop_download_url(context.app_id, id));
    Ok(Plan {
        urls: std::iter::once(validate_url(context.app_id))
            .chain(downloads)
            .collect(),
        items,
        delete,
        acf: None,
    })
}

fn clear_download_cache(context: &Context) -> Result<Plan, CommandError> {
    let downloading = steamapps_of(&context.game_dir)?.join("downloading");
    let delete = if downloading.is_dir() {
        vec![downloading]
    } else {
        Vec::new()
    };
    Ok(Plan {
        items: delete
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
        delete,
        urls: Vec::new(),
        acf: None,
    })
}

fn repair_library(context: &Context) -> Result<Plan, CommandError> {
    let steamapps = steamapps_of(&context.game_dir)?;
    let root = steamapps.parent().unwrap_or(&steamapps);
    let ids = installed_app_ids(&libraries(root));
    Ok(Plan {
        items: ids.iter().map(u32::to_string).collect(),
        delete: Vec::new(),
        urls: ids.into_iter().map(validate_url).collect(),
        acf: None,
    })
}

fn clean_orphan_entries(context: &Context) -> Result<Plan, CommandError> {
    let dir = workshop_dir_of(context)?;
    let path = appworkshop_acf_path(dir, context.app_id)
        .ok_or_else(|| CommandError::Unavailable("the Workshop folder has no .acf".into()))?;
    let text = fs::read_to_string(&path).map_err(|error| file_error(&path, &error))?;
    let present: HashSet<String> = names(&workshop_folders(dir)?).into_iter().collect();
    let ids = acf::orphaned_items(&text, &present)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))?;
    Ok(Plan {
        items: ids.clone(),
        delete: Vec::new(),
        urls: Vec::new(),
        acf: Some(AcfCleanup { path, ids }).filter(|cleanup| !cleanup.ids.is_empty()),
    })
}

fn steamapps_of(game_dir: &Path) -> Result<PathBuf, CommandError> {
    steamapps_dir(game_dir).ok_or_else(|| {
        CommandError::Unavailable(format!(
            "{} isn't in a Steam library (steamapps/common)",
            game_dir.display()
        ))
    })
}

fn workshop_dir_of(context: &Context) -> Result<&Path, CommandError> {
    context
        .workshop_dir
        .as_deref()
        .ok_or_else(|| CommandError::Unavailable("the game has no Steam Workshop folder".into()))
}

/// The entry of `game_dir` that holds `user_mods`, if it does.
fn kept_entry(game_dir: &Path, user_mods: &Path) -> Option<OsString> {
    let relative = user_mods.strip_prefix(game_dir).ok()?;
    let first = relative.components().next()?;
    Some(first.as_os_str().to_os_string())
}

fn is_named(path: &Path, name: Option<&std::ffi::OsStr>) -> bool {
    name.is_some_and(|name| {
        path.file_name()
            .is_some_and(|found| found.eq_ignore_ascii_case(name))
    })
}

/// The folders of a Workshop content folder, each named by its item id.
fn workshop_folders(dir: &Path) -> Result<Vec<PathBuf>, CommandError> {
    Ok(entries(dir)?
        .into_iter()
        .filter(|path| path.is_dir() && file_name(path).bytes().all(|byte| byte.is_ascii_digit()))
        .collect())
}

/// What is directly inside `dir`, sorted by name; nothing if `dir` doesn't exist.
fn entries(dir: &Path) -> Result<Vec<PathBuf>, CommandError> {
    let read = match fs::read_dir(dir) {
        Ok(read) => read,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(file_error(dir, &error)),
    };
    let mut paths: Vec<PathBuf> = read.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();
    Ok(paths)
}

fn delete(path: &Path) -> std::io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// Rewrites the `.acf` without the ids, after copying it to `<name>.backup`. The
/// copy goes back if the write fails.
fn clean_acf(cleanup: &AcfCleanup) -> Result<(), CommandError> {
    let path = &cleanup.path;
    let text = fs::read_to_string(path).map_err(|error| file_error(path, &error))?;
    let cleaned = acf::without_items(&text, &cleanup.ids)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))?;
    let mut backup = path.clone().into_os_string();
    backup.push(".backup");
    fs::copy(path, &backup).map_err(|error| file_error(path, &error))?;
    fs::write(path, cleaned).map_err(|error| {
        // The original is still on disk if the write never started.
        let _ = fs::copy(&backup, path);
        file_error(path, &error)
    })
}

fn names(paths: &[PathBuf]) -> Vec<String> {
    paths.iter().map(|path| file_name(path)).collect()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn file_error(path: &Path, error: &std::io::Error) -> CommandError {
    CommandError::File(format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP_ID: u32 = 12345;

    /// A Steam library with a game, a Workshop folder and the user's mods.
    struct Library {
        root: PathBuf,
        context: Context,
    }

    impl Library {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("oxisort-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let game_dir = root.join("steamapps").join("common").join("Game");
            let workshop = root
                .join("steamapps/workshop/content")
                .join(APP_ID.to_string());
            for dir in [game_dir.join("Mods").join("mine"), game_dir.join("Data")] {
                fs::create_dir_all(dir).expect("create game folders");
            }
            for item in ["111", "222"] {
                fs::create_dir_all(workshop.join(item)).expect("create item");
            }
            fs::create_dir_all(workshop.join("notes")).expect("create other folder");
            fs::write(game_dir.join("Game.exe"), "").expect("write exe");
            let context = Context {
                app_id: APP_ID,
                user_mods: Some(game_dir.join("Mods")),
                workshop_dir: Some(workshop),
                game_dir,
            };
            Self { root, context }
        }

        fn steamapps(&self) -> PathBuf {
            self.root.join("steamapps")
        }
    }

    impl Drop for Library {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn urls_use_the_app_id() {
        assert_eq!(validate_url(294_100), "steam://validate/294100");
        assert_eq!(
            workshop_download_url(294_100, "42"),
            "steam://workshop_download_item/294100/42"
        );
    }

    #[test]
    fn game_files_reset_deletes_all_but_the_users_mods() {
        let library = Library::new("reset-game");
        let plan = reset_game_files(&library.context).expect("plan");
        assert_eq!(plan.items, ["Data", "Game.exe"]);
        assert_eq!(plan.urls, [format!("steam://validate/{APP_ID}")]);
        let outcome = apply(&plan).expect("apply");
        assert_eq!(outcome.removed, 2);
        let left = names(&entries(&library.context.game_dir).expect("entries"));
        assert_eq!(left, ["Mods"]);
        assert!(library.context.game_dir.join("Mods/mine").is_dir());
    }

    #[test]
    fn game_files_reset_keeps_the_mods_folder_whatever_its_case() {
        let library = Library::new("reset-case");
        let mut context = library.context.clone();
        context.user_mods = Some(context.game_dir.join("mods"));
        let plan = reset_game_files(&context).expect("plan");
        assert_eq!(plan.items, ["Data", "Game.exe"]);
    }

    #[test]
    fn game_files_reset_refuses_when_it_cannot_tell_where_the_mods_are() {
        let library = Library::new("reset-unknown");
        let mut context = library.context.clone();
        context.user_mods = None;
        assert!(matches!(
            reset_game_files(&context),
            Err(CommandError::Unavailable(_))
        ));
    }

    #[test]
    fn game_files_reset_refuses_a_game_outside_a_steam_library() {
        let library = Library::new("reset-outside");
        let outside = library.root.join("elsewhere");
        fs::create_dir_all(&outside).expect("create folder");
        let context = Context {
            game_dir: outside,
            ..library.context.clone()
        };
        for utility in [
            SteamUtility::ResetGameFiles,
            SteamUtility::ClearDownloadCache,
        ] {
            assert!(matches!(
                plan(utility, &context),
                Err(CommandError::Unavailable(_))
            ));
        }
    }

    #[test]
    fn workshop_reset_deletes_item_folders_and_downloads_them_again() {
        let library = Library::new("reset-workshop");
        let plan = reset_workshop_mods(&library.context).expect("plan");
        assert_eq!(plan.items, ["111", "222"]);
        assert_eq!(
            plan.urls,
            [
                format!("steam://validate/{APP_ID}"),
                format!("steam://workshop_download_item/{APP_ID}/111"),
                format!("steam://workshop_download_item/{APP_ID}/222"),
            ]
        );
        apply(&plan).expect("apply");
        let workshop = library.context.workshop_dir.clone().expect("workshop");
        assert_eq!(names(&entries(&workshop).expect("entries")), ["notes"]);
    }

    #[test]
    fn download_cache_is_the_libraries_downloading_folder() {
        let library = Library::new("cache");
        let downloading = library.steamapps().join("downloading");
        assert!(
            clear_download_cache(&library.context)
                .expect("plan")
                .delete
                .is_empty()
        );
        fs::create_dir_all(downloading.join("294100")).expect("create cache");
        let plan = clear_download_cache(&library.context).expect("plan");
        assert_eq!(plan.delete, std::slice::from_ref(&downloading));
        apply(&plan).expect("apply");
        assert!(!downloading.exists());
        assert!(library.steamapps().join("common").is_dir());
    }

    #[test]
    fn library_repair_verifies_every_installed_game() {
        let library = Library::new("repair");
        for id in [400, 12] {
            fs::write(
                library.steamapps().join(format!("appmanifest_{id}.acf")),
                "",
            )
            .expect("write manifest");
        }
        let plan = repair_library(&library.context).expect("plan");
        assert_eq!(plan.items, ["12", "400"]);
        assert_eq!(plan.urls, ["steam://validate/12", "steam://validate/400"]);
        assert!(plan.delete.is_empty());
    }

    fn write_acf(library: &Library, ids: &[&str]) -> PathBuf {
        let item = |id: &&str| format!("\t\t\"{id}\"\n\t\t{{\n\t\t\t\"size\"\t\t\"1\"\n\t\t}}\n");
        let body: String = ids.iter().map(item).collect();
        let text = format!(
            "\"AppWorkshop\"\n{{\n\t\"appid\"\t\t\"{APP_ID}\"\n\t\"WorkshopItemsInstalled\"\n\t{{\n{body}\t}}\n}}\n"
        );
        let path = library
            .steamapps()
            .join(format!("workshop/appworkshop_{APP_ID}.acf"));
        fs::write(&path, text).expect("write acf");
        path
    }

    #[test]
    fn orphan_cleanup_drops_items_without_a_folder_and_keeps_a_backup() {
        let library = Library::new("orphans");
        let path = write_acf(&library, &["111", "999", "222"]);
        let plan = clean_orphan_entries(&library.context).expect("plan");
        assert_eq!(plan.items, ["999"]);
        let outcome = apply(&plan).expect("apply");
        assert_eq!(outcome.removed, 1);
        let cleaned = fs::read_to_string(&path).expect("read acf");
        assert!(cleaned.contains("111") && cleaned.contains("222") && !cleaned.contains("999"));
        let backup = fs::read_to_string(format!("{}.backup", path.display())).expect("backup");
        assert!(backup.contains("999"));
    }

    #[test]
    fn orphan_cleanup_without_orphans_plans_nothing() {
        let library = Library::new("no-orphans");
        let path = write_acf(&library, &["111"]);
        let plan = clean_orphan_entries(&library.context).expect("plan");
        assert!(plan.items.is_empty() && plan.acf.is_none());
        apply(&plan).expect("apply");
        assert!(!PathBuf::from(format!("{}.backup", path.display())).exists());
    }

    #[test]
    fn orphan_cleanup_needs_the_acf() {
        let library = Library::new("no-acf");
        assert!(matches!(
            clean_orphan_entries(&library.context),
            Err(CommandError::File(_))
        ));
    }

    #[test]
    fn a_path_that_cannot_be_deleted_is_reported() {
        let library = Library::new("failed");
        let plan = Plan {
            items: Vec::new(),
            delete: vec![library.root.join("missing")],
            urls: Vec::new(),
            acf: None,
        };
        let outcome = apply(&plan).expect("apply");
        assert_eq!(outcome.removed, 0);
        assert_eq!(outcome.failed[0].file, "missing");
    }
}
