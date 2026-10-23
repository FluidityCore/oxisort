use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use oxisort_core::{GameAdapter, GamePaths, Mod, RuleSet, SortRules};
use oxisort_rimworld::RimWorld;

use crate::error::CommandError;
use crate::running::RunningGames;

/// The last scan of a game, kept so sort and validate only need mod ids.
pub struct LoadedGame {
    pub paths: GamePaths,
    pub mods: Vec<Mod>,
    pub version: Option<String>,
    /// Downloaded community rules, applied when sorting and validating.
    pub rules: Option<RuleSet>,
}

impl LoadedGame {
    /// The scanned mods matching `ids`, in that order. Unknown ids are skipped.
    /// For an id installed more than once, the first copy scanned is used, as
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

    /// [`Self::select`] with the community rules' extra relations applied.
    pub fn select_with_rules(&self, ids: &[String]) -> Vec<Mod> {
        let selected = self.select(ids);
        match &self.rules {
            Some(rules) => rules.apply_to_mods(&selected),
            None => selected,
        }
    }

    /// The game's tiers plus the community rules' extra tier members.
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
        self.mods
            .iter()
            .find(|found| found.id.id == id)
            .map(|found| found.path.clone())
    }
}

pub struct AppState {
    adapters: HashMap<String, Arc<dyn GameAdapter>>,
    games: Mutex<HashMap<String, LoadedGame>>,
    /// Oxisort's own config folder, holding per-game settings.
    pub config_dir: PathBuf,
    pub running: RunningGames,
}

impl AppState {
    pub fn new(config_dir: PathBuf) -> Self {
        let rimworld: Arc<dyn GameAdapter> = Arc::new(RimWorld);
        let adapters = HashMap::from([(rimworld.id().as_str().to_string(), rimworld)]);
        Self {
            adapters,
            games: Mutex::new(HashMap::new()),
            config_dir,
            running: RunningGames::default(),
        }
    }

    pub fn adapter(&self, game_id: &str) -> Result<Arc<dyn GameAdapter>, CommandError> {
        self.adapters
            .get(game_id)
            .cloned()
            .ok_or_else(|| CommandError::UnknownGame(game_id.to_string()))
    }

    pub fn store(&self, game_id: &str, game: LoadedGame) -> Result<(), CommandError> {
        self.lock()?.insert(game_id.to_string(), game);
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

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, LoadedGame>>, CommandError> {
        self.games
            .lock()
            .map_err(|_| CommandError::Internal("game state lock poisoned".into()))
    }
}
