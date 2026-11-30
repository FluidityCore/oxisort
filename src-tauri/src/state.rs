use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use oxisort_bannerlord::Bannerlord;
use oxisort_core::{GameAdapter, GamePaths, Mod, RuleSet, SortRules};
use oxisort_factorio::Factorio;
use oxisort_rimworld::RimWorld;
use oxisort_zomboid::Zomboid;

use crate::catalog::Catalog;
use crate::error::CommandError;
use crate::file_search::FileSearches;
use crate::folder_stats::FolderStats;
use crate::instances;
use crate::memory::{self, Emitter};
use crate::running::RunningGames;
use crate::steamcmd::job::DownloadJob;
use crate::todds::job::ToddsJob;
use tauri::AppHandle;

/// The last scan of a game, kept so sort and validate only need mod ids.
pub struct LoadedGame {
    pub paths: GamePaths,
    pub mods: Vec<Mod>,
    pub version: Option<String>,
    /// Community rules overridden by the user's own (see
    /// [`crate::user_rules::effective`]), applied when sorting and validating.
    pub rules: Option<RuleSet>,
}

impl LoadedGame {
    /// The scanned mods matching `ids`, in that order. Unknown ids are skipped.
    /// For an id installed more than once, the selected copy is first, as
    /// in the UI and the load-order graph.
    pub fn select(&self, ids: &[String]) -> Vec<Mod> {
        let mut by_id: HashMap<&str, &Mod> = HashMap::with_capacity(self.mods.len());
        for found in &self.mods {
            by_id.entry(found.id.id.as_str()).or_insert(found);
        }
        ids.iter()
            .filter_map(|id| by_id.get(id.as_str()).map(|m| (*m).clone()))
            .collect()
    }

    /// [`Self::select`] with the rules' extra relations applied.
    pub fn select_with_rules(&self, ids: &[String]) -> Vec<Mod> {
        let selected = self.select(ids);
        match &self.rules {
            Some(rules) => rules.apply_to_mods(&selected),
            None => selected,
        }
    }

    /// The game's tiers plus the rules' extra tier members.
    pub fn sort_rules(&self, base: SortRules) -> SortRules {
        match &self.rules {
            Some(rules) => rules.apply_to_sort_rules(&base),
            None => base,
        }
    }

    /// Ids of every scanned mod.
    pub fn installed_ids(&self) -> HashSet<String> {
        self.mods.iter().map(|found| found.id.id.clone()).collect()
    }

    /// Folder of the scanned mod `id` (its first copy). Only scanned mods can
    /// be opened, so the UI can't ask to open an arbitrary path.
    pub fn mod_folder(&self, id: &str) -> Option<PathBuf> {
        Some(self.first_copy(id)?.path.clone())
    }

    /// Preview image of the scanned mod `id` (its first copy). The UI can only
    /// ask for the path the scan found, never name one.
    pub fn mod_preview(&self, id: &str) -> Option<PathBuf> {
        self.first_copy(id)?.preview.clone()
    }

    /// Web page the scanned mod `id` (its first copy) declares.
    pub fn mod_url(&self, id: &str) -> Option<String> {
        self.first_copy(id)?.url.clone()
    }

    /// Id and folder of every scanned mod, using the first copy of each id.
    pub fn folders_by_id(&self) -> Vec<(String, PathBuf)> {
        let mut seen = HashSet::with_capacity(self.mods.len());
        self.mods
            .iter()
            .filter(|found| seen.insert(found.id.id.as_str()))
            .map(|found| (found.id.id.clone(), found.path.clone()))
            .collect()
    }

    fn first_copy(&self, id: &str) -> Option<&Mod> {
        self.mods.iter().find(|found| found.id.id == id)
    }
}

/// Folder stats of a game's mods, valid for one scan.
#[derive(Default)]
struct StatsCache {
    /// Bumped by every scan, so a computation started before it isn't kept.
    scan: u64,
    stats: Option<Arc<StatsById>>,
}

/// Folder stats by mod id.
pub type StatsById = HashMap<String, FolderStats>;

/// Mod id to Steam page, per game id.
type UpdatePages = HashMap<String, HashMap<String, String>>;

/// Result of [`AppState::cached_stats`].
pub enum StatsLookup {
    Cached(Arc<StatsById>),
    Missing { scan: u64 },
}

/// Every compiled game adapter, in the order the UI lists them. Adding a game
/// is one line here.
fn registry() -> Vec<Arc<dyn GameAdapter>> {
    vec![
        Arc::new(RimWorld),
        Arc::new(Zomboid),
        Arc::new(Bannerlord),
        Arc::new(Factorio),
    ]
}

pub struct AppState {
    adapters: HashMap<String, Arc<dyn GameAdapter>>,
    /// Ids of `adapters` in registry order.
    game_ids: Vec<String>,
    games: Mutex<HashMap<String, LoadedGame>>,
    /// Steam page of each mod with an update, by game and mod id, from the last
    /// update check. The UI opens pages by mod id, never by URL.
    update_pages: Mutex<UpdatePages>,
    app_release_page: Mutex<Option<String>>,
    /// Folder stats per game id, dropped whenever the game is scanned again.
    stats: Mutex<HashMap<String, StatsCache>>,
    /// Parsed remote mod catalog per game id, loaded from the cache on first use.
    catalogs: Mutex<HashMap<String, Arc<Catalog>>>,
    /// Oxisort's own config folder, holding per-game settings.
    pub config_dir: PathBuf,
    pub running: RunningGames,
    /// The latest SteamCMD download, running or finished.
    pub steamcmd: Arc<DownloadJob>,
    /// The latest todds run, running or finished.
    pub todds: Arc<ToddsJob>,
    /// The text searches in mod files running now.
    pub file_searches: Arc<FileSearches>,
}

impl AppState {
    pub fn new(config_dir: PathBuf) -> Self {
        Self::build(config_dir, registry(), None)
    }

    /// A state whose running games report their memory use through `app`.
    pub fn with_app(config_dir: PathBuf, app: AppHandle) -> Self {
        Self::build(config_dir, registry(), Some(memory::tauri_emitter(app)))
    }

    /// A state with the given adapters instead of the registry's.
    #[cfg(test)]
    pub fn with_adapters(config_dir: PathBuf, adapters: Vec<Arc<dyn GameAdapter>>) -> Self {
        Self::build(config_dir, adapters, None)
    }

    fn build(
        config_dir: PathBuf,
        registered: Vec<Arc<dyn GameAdapter>>,
        emit: Option<Emitter>,
    ) -> Self {
        let running = RunningGames::new(&config_dir, emit);
        let game_ids = registered
            .iter()
            .map(|adapter| adapter.id().as_str().to_string())
            .collect();
        let adapters = registered
            .into_iter()
            .map(|adapter| (adapter.id().as_str().to_string(), adapter))
            .collect();
        Self {
            adapters,
            game_ids,
            games: Mutex::new(HashMap::new()),
            update_pages: Mutex::new(HashMap::new()),
            app_release_page: Mutex::new(None),
            stats: Mutex::new(HashMap::new()),
            catalogs: Mutex::new(HashMap::new()),
            config_dir,
            running,
            steamcmd: Arc::new(DownloadJob::default()),
            todds: Arc::new(ToddsJob::default()),
            file_searches: Arc::new(FileSearches::default()),
        }
    }

    /// Every registered adapter, in registry order.
    pub fn adapters(&self) -> Vec<Arc<dyn GameAdapter>> {
        self.game_ids
            .iter()
            .filter_map(|id| self.adapters.get(id).cloned())
            .collect()
    }

    /// The adapter of the game `game_id` names. `game_id` is an instance key
    /// (see [`instances`]): the game's id, or the id of one of its instances.
    pub fn adapter(&self, game_id: &str) -> Result<Arc<dyn GameAdapter>, CommandError> {
        let unknown = || CommandError::UnknownGame(game_id.to_string());
        let (game, _) = instances::split_key(game_id).ok_or_else(unknown)?;
        if !instances::exists(&self.config_dir, game_id) {
            return Err(unknown());
        }
        self.adapters.get(game).cloned().ok_or_else(unknown)
    }

    /// Drops everything kept in memory for the instance `key`, e.g. once it was deleted.
    pub fn forget(&self, key: &str) -> Result<(), CommandError> {
        self.lock()?.remove(key);
        self.lock_stats()?.remove(key);
        self.lock_pages()?.remove(key);
        self.lock_catalogs()?.remove(key);
        Ok(())
    }

    /// Keeps the new scan of `game_id` and forgets its folder stats.
    pub fn store(&self, game_id: &str, game: LoadedGame) -> Result<(), CommandError> {
        self.lock()?.insert(game_id.to_string(), game);
        let mut stats = self.lock_stats()?;
        let cache = stats.entry(game_id.to_string()).or_default();
        cache.scan += 1;
        cache.stats = None;
        Ok(())
    }

    /// Changes copy selection without discarding the scan's paths, version or rules.
    pub fn replace_mod_copies(&self, game_id: &str, mods: Vec<Mod>) -> Result<(), CommandError> {
        let mut games = self.lock()?;
        let game = games
            .get_mut(game_id)
            .ok_or_else(|| CommandError::NotScanned(game_id.into()))?;
        game.mods = mods;
        let mut stats = self.lock_stats()?;
        let cache = stats.entry(game_id.into()).or_default();
        cache.scan += 1;
        cache.stats = None;
        Ok(())
    }

    /// The cached folder stats of `game_id`, or `None` plus the scan to hand to
    /// [`Self::store_stats`] once they are computed.
    pub fn cached_stats(&self, game_id: &str) -> Result<StatsLookup, CommandError> {
        let mut stats = self.lock_stats()?;
        let cache = stats.entry(game_id.to_string()).or_default();
        Ok(match &cache.stats {
            Some(found) => StatsLookup::Cached(Arc::clone(found)),
            None => StatsLookup::Missing { scan: cache.scan },
        })
    }

    /// Caches `stats` unless the game was scanned again since `scan`.
    pub fn store_stats(
        &self,
        game_id: &str,
        scan: u64,
        stats: Arc<StatsById>,
    ) -> Result<(), CommandError> {
        let mut all = self.lock_stats()?;
        let cache = all.entry(game_id.to_string()).or_default();
        if cache.scan == scan {
            cache.stats = Some(stats);
        }
        Ok(())
    }

    /// Runs `action` on the scanned game, or fails if it wasn't scanned yet.
    pub fn with_game<T>(
        &self,
        game_id: &str,
        action: impl FnOnce(&LoadedGame) -> T,
    ) -> Result<T, CommandError> {
        let games = self.lock()?;
        let game = games
            .get(game_id)
            .ok_or_else(|| CommandError::NotScanned(game_id.to_string()))?;
        Ok(action(game))
    }

    /// Replaces the rules applied when sorting and validating `game_id`. Does
    /// nothing if the game wasn't scanned yet: the scan will load them.
    pub fn set_rules(&self, game_id: &str, rules: Option<RuleSet>) -> Result<(), CommandError> {
        if let Some(game) = self.lock()?.get_mut(game_id) {
            game.rules = rules;
        }
        Ok(())
    }

    /// Replaces the pages the last update check found for `game_id`.
    pub fn store_update_pages(
        &self,
        game_id: &str,
        pages: HashMap<String, String>,
    ) -> Result<(), CommandError> {
        self.lock_pages()?.insert(game_id.to_string(), pages);
        Ok(())
    }

    /// The page of mod `mod_id` found by the last update check of `game_id`.
    pub fn update_page(&self, game_id: &str, mod_id: &str) -> Result<Option<String>, CommandError> {
        Ok(self
            .lock_pages()?
            .get(game_id)
            .and_then(|pages| pages.get(mod_id).cloned()))
    }

    pub fn set_app_release_page(&self, url: String) -> Result<(), CommandError> {
        *self
            .app_release_page
            .lock()
            .map_err(|_| CommandError::Internal("release page lock poisoned".into()))? = Some(url);
        Ok(())
    }

    pub fn app_release_page(&self) -> Result<Option<String>, CommandError> {
        Ok(self
            .app_release_page
            .lock()
            .map_err(|_| CommandError::Internal("release page lock poisoned".into()))?
            .clone())
    }

    /// The catalog of `game_id` if it is already loaded.
    pub fn catalog(&self, game_id: &str) -> Result<Option<Arc<Catalog>>, CommandError> {
        Ok(self.lock_catalogs()?.get(game_id).cloned())
    }

    /// Keeps `catalog` as the catalog of `game_id`.
    pub fn store_catalog(&self, game_id: &str, catalog: Arc<Catalog>) -> Result<(), CommandError> {
        self.lock_catalogs()?.insert(game_id.to_string(), catalog);
        Ok(())
    }

    fn lock_catalogs(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, HashMap<String, Arc<Catalog>>>, CommandError> {
        self.catalogs
            .lock()
            .map_err(|_| CommandError::Internal("catalog lock poisoned".into()))
    }

    fn lock_stats(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, HashMap<String, StatsCache>>, CommandError> {
        self.stats
            .lock()
            .map_err(|_| CommandError::Internal("folder stats lock poisoned".into()))
    }

    fn lock_pages(&self) -> Result<std::sync::MutexGuard<'_, UpdatePages>, CommandError> {
        self.update_pages
            .lock()
            .map_err(|_| CommandError::Internal("update pages lock poisoned".into()))
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, LoadedGame>>, CommandError> {
        self.games
            .lock()
            .map_err(|_| CommandError::Internal("game state lock poisoned".into()))
    }
}
