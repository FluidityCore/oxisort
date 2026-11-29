//! The load order of games that decide it themselves (see
//! [`GameAdapter::game_decides_order`]): the user only enables and disables
//! mods, and the active list always shows the game's order.

use std::collections::{HashMap, HashSet};

use oxisort_core::{GameAdapter, Mod, sort};

/// `ids` in the game's order, or `None` when the user orders this game's
/// mods. Mods that aren't installed keep their place after the rest; a cycle
/// (which the game refuses) leaves the game's order for unrelated mods.
pub(crate) fn apply(
    adapter: &dyn GameAdapter,
    mods: &[Mod],
    ids: &[String],
) -> Option<Vec<String>> {
    let base = adapter.game_decides_order(ids)?;
    let mut by_id: HashMap<&str, &Mod> = HashMap::with_capacity(mods.len());
    for found in mods {
        by_id.entry(found.id.id.as_str()).or_insert(found);
    }
    let installed: Vec<Mod> = base
        .iter()
        .filter_map(|id| by_id.get(id.as_str()).map(|found| (*found).clone()))
        .collect();
    let Ok(order) = sort(&installed, &adapter.sort_rules()) else {
        return Some(base);
    };
    let mut ordered: Vec<String> = order.into_iter().map(|id| id.id).collect();
    let placed: HashSet<String> = ordered.iter().cloned().collect();
    ordered.extend(base.into_iter().filter(|id| !placed.contains(id)));
    Some(ordered)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_core::{Dependency, ModId};
    use oxisort_factorio::Factorio;
    use oxisort_rimworld::RimWorld;

    fn factorio_mod(id: &str, requires: &[&str]) -> Mod {
        Mod {
            id: ModId::new(Factorio.id(), id),
            name: id.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: id.into(),
            source: "local".into(),
            supported_versions: Vec::new(),
            requires: requires
                .iter()
                .map(|id| Dependency::required(*id))
                .collect(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::Value::Null,
        }
    }

    fn ids(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn the_game_order_puts_dependencies_first_then_names() {
        let mods = [
            factorio_mod("base", &[]),
            factorio_mod("test-a", &["base", "test-b"]),
            factorio_mod("test-b", &["base"]),
            factorio_mod("test-c", &["base"]),
        ];
        let newly_enabled = ids(&["test-c", "base", "test-missing", "test-a", "test-b"]);
        assert_eq!(
            apply(&Factorio, &mods, &newly_enabled),
            Some(ids(&["base", "test-b", "test-a", "test-c", "test-missing"]))
        );
    }

    #[test]
    fn games_the_user_orders_are_left_alone() {
        let mods = [factorio_mod("base", &[])];
        assert_eq!(apply(&RimWorld, &mods, &ids(&["b", "a"])), None);
    }
}
