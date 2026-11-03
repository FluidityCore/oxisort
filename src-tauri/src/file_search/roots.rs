//! Search roots come exclusively from scanned mods and configured game paths.

use std::collections::HashSet;

use super::{Root, SearchScope};
use crate::error::CommandError;
use crate::folders::{self, FolderId};
use crate::state::{AppState, LoadedGame};

pub fn resolve_roots(
    state: &AppState,
    game_id: &str,
    scope: &SearchScope,
) -> Result<Vec<Root>, CommandError> {
    match scope {
        SearchScope::Config => Ok(vec![Root {
            mod_id: None,
            folder: folders::path(state, game_id, &FolderId::Config)?,
        }]),
        SearchScope::Mods { mod_ids } => state.with_game(game_id, |game| mod_roots(game, mod_ids)),
    }
}

/// First scanned copy of each requested id; unknown ids are skipped.
fn mod_roots(game: &LoadedGame, ids: &[String]) -> Vec<Root> {
    let mut seen = HashSet::new();
    ids.iter()
        .filter(|id| seen.insert(id.as_str()))
        .filter_map(|id| {
            let folder = game.mod_folder(id).filter(|folder| folder.is_dir())?;
            Some(Root {
                mod_id: Some(id.clone()),
                folder,
            })
        })
        .collect()
}
