//! Browsing and installing from a game's mod portal (Factorio's), and
//! installing dropped zips: reads the scanned game, runs the logic of
//! `oxisort_factorio::portal`, moves replaced copies to the recycle bin and
//! enables what was installed.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use oxisort_core::{GameAdapter, GamePaths, Mod};
use oxisort_factorio::portal::{
    self, DropReport, DroppedFile, InstallPlan, InstalledMod, LocalMods, MissingDependency, Placed,
    PlanConflict, PortalError, PortalModFull, PortalRelease, PortalSearchPage, PortalUpdate,
    Session,
};
use serde::Serialize;

use crate::active_list;
use crate::error::CommandError;
use crate::portal::ReqwestPortal;
use crate::state::AppState;

const PAGE_SIZE: u32 = 50;
const CACHE_FILE: &str = "portal-mods.json";

/// A portal mod with the release that fits the game and what installing it takes.
#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct PortalModDetails {
    pub info: PortalModFull,
    /// The newest release that fits the installed game, if any.
    pub release: Option<PortalRelease>,
    pub plan: InstallPlan,
    pub page_url: String,
    /// The mod's thumbnail; the portal's list has none, only a mod's own page.
    pub thumbnail_url: Option<String>,
}

/// The result of installing from the portal.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "kind")]
pub enum PortalInstall {
    /// Installed and enabled; `missing` and `conflicts` are what the plan
    /// couldn't solve.
    Installed {
        mods: Vec<InstalledMod>,
        missing: Vec<MissingDependency>,
        conflicts: Vec<PlanConflict>,
    },
    /// The game holds no portal session (or the portal refused it): the
    /// user downloads the plan's files by hand and drops them.
    NeedsSession { installed: Vec<InstalledMod> },
}

impl From<PortalError> for CommandError {
    fn from(error: PortalError) -> Self {
        match error {
            PortalError::Network(_) | PortalError::Malformed(_) => Self::Network(error.to_string()),
            PortalError::File(_) => Self::File(error.to_string()),
            _ => Self::Unavailable(error.to_string()),
        }
    }
}

/// A scanned game that has a mod portal.
pub(crate) struct PortalGame {
    adapter: Arc<dyn GameAdapter>,
    paths: GamePaths,
    mods: Vec<Mod>,
    version: Option<String>,
    mods_dir: PathBuf,
}

impl PortalGame {
    pub fn load(state: &AppState, game_id: &str) -> Result<Self, CommandError> {
        let adapter = state.adapter(game_id)?;
        if !adapter.has_mod_portal() || adapter.id() != oxisort_factorio::game_id() {
            return Err(CommandError::Unavailable(format!(
                "{} has no mod portal",
                adapter.display_name()
            )));
        }
        let (paths, mods, version) = state.with_game(game_id, |game| {
            (game.paths.clone(), game.mods.clone(), game.version.clone())
        })?;
        let mods_dir = adapter
            .install_dir(&paths)
            .ok_or_else(|| CommandError::GameNotFound("the game's mod folder is unknown".into()))?;
        Ok(Self {
            adapter,
            paths,
            mods,
            version,
            mods_dir,
        })
    }

    fn installed_versions(&self) -> LocalMods {
        LocalMods::from_mods(&self.mods, &[])
    }

    /// An unreadable active list only leaves conflicts with active mods unknown.
    fn local(&self, base: &Path, game_id: &str) -> LocalMods {
        let active = active_list::load(base, game_id, self.adapter.as_ref(), &self.paths)
            .ok()
            .flatten()
            .unwrap_or_default();
        LocalMods::from_mods(&self.mods, &active)
    }

    /// The session the game saved, read when needed and never kept.
    fn session(&self) -> Option<Session> {
        self.paths
            .config_dir
            .as_deref()
            .and_then(portal::read_session)
    }

    pub fn has_session(&self) -> bool {
        self.session().is_some()
    }
}

/// Searches the cached portal list (fetched again when older than a day or
/// when `refresh`), cached in Oxisort's data folder of the game.
pub(crate) fn search(
    base: &Path,
    game: &PortalGame,
    query: &str,
    page: u32,
    refresh: bool,
) -> Result<PortalSearchPage, CommandError> {
    let cache = base.join(game.adapter.id().as_str()).join(CACHE_FILE);
    let mods = portal::portal_list(&ReqwestPortal::new()?, &cache, now(), refresh)?;
    let installed = game.installed_versions().installed;
    let version = game.version.as_deref();
    Ok(portal::search(
        &mods, query, page, PAGE_SIZE, &installed, version,
    ))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

pub(crate) fn details(
    base: &Path,
    game_id: &str,
    game: &PortalGame,
    name: &str,
) -> Result<PortalModDetails, CommandError> {
    let http = ReqwestPortal::new()?;
    let info = portal::fetch_full(&http, name)?;
    let version = game.version.as_deref();
    let plan = portal::resolve_plan(&http, &info, version, &game.local(base, game_id))?;
    Ok(PortalModDetails {
        release: portal::newest_release(&info.releases, version, None).cloned(),
        page_url: portal::page_url(&info.summary.name),
        thumbnail_url: info.summary.thumbnail_url(),
        info,
        plan,
    })
}

/// Downloads and installs `name` and its required dependencies with the
/// session the game saved, then enables them.
pub(crate) fn install(
    base: &Path,
    game_id: &str,
    game: &PortalGame,
    name: &str,
) -> Result<PortalInstall, CommandError> {
    let Some(session) = game.session() else {
        return Ok(PortalInstall::NeedsSession {
            installed: Vec::new(),
        });
    };
    let http = ReqwestPortal::new()?;
    let info = portal::fetch_full(&http, name)?;
    let local = game.local(base, game_id);
    let plan = portal::resolve_plan(&http, &info, game.version.as_deref(), &local)?;
    run_plan(base, game_id, game, (&http, &session), plan)
}

/// The installed mods (not the game's own) with a newer release for the game.
pub(crate) fn updates(game: &PortalGame) -> Result<Vec<PortalUpdate>, CommandError> {
    let found = portal::find_updates(
        &ReqwestPortal::new()?,
        &game.installed_versions(),
        game.version.as_deref(),
    )?;
    Ok(found)
}

/// The zips updating `names` takes, with the dependencies they add.
pub(crate) fn update_plan(
    base: &Path,
    game_id: &str,
    game: &PortalGame,
    names: &[String],
) -> Result<InstallPlan, CommandError> {
    let local = game.local(base, game_id);
    let plan = portal::plan_updates(
        &ReqwestPortal::new()?,
        names,
        game.version.as_deref(),
        &local,
    )?;
    Ok(plan)
}

/// Updates `names` with the game's portal session, like [`install`].
pub(crate) fn update(
    base: &Path,
    game_id: &str,
    game: &PortalGame,
    names: &[String],
) -> Result<PortalInstall, CommandError> {
    let Some(session) = game.session() else {
        return Ok(PortalInstall::NeedsSession {
            installed: Vec::new(),
        });
    };
    let plan = update_plan(base, game_id, game, names)?;
    run_plan(
        base,
        game_id,
        game,
        (&ReqwestPortal::new()?, &session),
        plan,
    )
}

/// Downloads and installs the plan's zips, then enables what is new.
fn run_plan(
    base: &Path,
    game_id: &str,
    game: &PortalGame,
    (http, session): (&ReqwestPortal, &Session),
    plan: InstallPlan,
) -> Result<PortalInstall, CommandError> {
    let (placed, failure) = download_all(http, &plan, session, &game.mods_dir);
    let installed = finish(base, game_id, game, placed)?;
    match failure {
        None => Ok(PortalInstall::Installed {
            mods: installed,
            missing: plan.missing,
            conflicts: plan.conflicts,
        }),
        Some(PortalError::NeedsSession) => Ok(PortalInstall::NeedsSession { installed }),
        Some(error) => Err(error.into()),
    }
}

/// Installs the plan's mods in order, stopping at the first failure.
fn download_all(
    http: &ReqwestPortal,
    plan: &InstallPlan,
    session: &Session,
    mods_dir: &Path,
) -> (Vec<Placed>, Option<PortalError>) {
    let mut placed = Vec::new();
    for planned in &plan.mods {
        match portal::download_release(http, planned, session, mods_dir) {
            Ok(done) => placed.push(done),
            Err(error) => return (placed, Some(error)),
        }
    }
    (placed, None)
}

/// The mod zips that appeared in `downloads` since `since` and aren't in the
/// game's `mods` folder yet.
pub(crate) fn downloaded(
    game: &PortalGame,
    downloads: &Path,
    since: u64,
) -> Vec<portal::DownloadedMod> {
    portal::new_mod_zips(downloads, since, &game.mods_dir)
}

/// Installs the dropped `files` that are Factorio mod zips and enables them.
/// `expected` are file names the user still had to bring (a plan's).
pub(crate) fn install_dropped(
    base: &Path,
    game_id: &str,
    game: &PortalGame,
    files: &[String],
    expected: &[String],
) -> Result<DropReport, CommandError> {
    let mut placed = Vec::new();
    let mut reports = Vec::new();
    for path in files {
        let result = portal::install_dropped(Path::new(path), &game.mods_dir);
        reports.push(DroppedFile {
            path: path.clone(),
            installed: result.as_ref().ok().map(|done| done.installed.clone()),
            error: result.as_ref().err().cloned(),
        });
        placed.extend(result.ok());
    }
    finish(base, game_id, game, placed)?;
    Ok(DropReport {
        files: reports,
        still_missing: portal::still_missing(&game.mods_dir, expected),
    })
}

/// Moves the replaced copies to the recycle bin and enables the mods that
/// are new; one that was already installed keeps being active or not.
fn finish(
    base: &Path,
    game_id: &str,
    game: &PortalGame,
    placed: Vec<Placed>,
) -> Result<Vec<InstalledMod>, CommandError> {
    for old in placed.iter().flat_map(|done| &done.replaced) {
        // A copy left behind is only an older duplicate the user can remove.
        if let Err(error) = trash::delete(old) {
            log::warn!(
                "couldn't move {} to the recycle bin: {error}",
                old.display()
            );
        }
    }
    let installed: Vec<InstalledMod> = placed.into_iter().map(|done| done.installed).collect();
    let is_new = |name: &String| !game.mods.iter().any(|found| &found.id.id == name);
    let names: Vec<String> = installed
        .iter()
        .map(|m| m.name.clone())
        .filter(is_new)
        .collect();
    enable(base, game_id, game, &names)?;
    Ok(installed)
}

/// Adds `names` to the active list, keeping it otherwise as it is.
fn enable(
    base: &Path,
    game_id: &str,
    game: &PortalGame,
    names: &[String],
) -> Result<(), CommandError> {
    if names.is_empty() {
        return Ok(());
    }
    let adapter = game.adapter.as_ref();
    let _lock = active_list::lock(&game.paths)?;
    let mut ids =
        active_list::load_unlocked(base, game_id, adapter, &game.paths)?.unwrap_or_default();
    for name in names {
        if !ids.contains(name) {
            ids.push(name.clone());
        }
    }
    let entries = adapter.mod_list_ids(&ids, &game.mods);
    active_list::write_unlocked(base, game_id, adapter, &game.paths, &entries)
}
