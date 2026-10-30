//! The Workshop download list: items the user picked in the Workshop browser
//! (or typed by id) to download later, kept per game in
//! `<config dir>/<game_id>/workshop-downloads.json` so it survives closing the
//! browser window and the app.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use oxisort_core::Mod;
use serde::{Deserialize, Serialize};

use crate::commands::unsubscribe::WORKSHOP_ID_KEY;
use crate::error::CommandError;
use crate::link_lists;
use crate::settings::{read_json, write_json};
use crate::state::AppState;
use crate::steam_workshop;
use crate::workshop_browser::is_item_id;

/// Serializes the read-modify-write of the list file.
static FILE_LOCK: Mutex<()> = Mutex::new(());

/// A Workshop item waiting to be downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct DownloadItem {
    pub id: String,
    /// Title Steam gave the item when it was added; empty when unknown.
    pub name: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct StoredList {
    items: Vec<DownloadItem>,
}

fn list_path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("workshop-downloads.json")
}

/// Missing or unreadable lists fall back to an empty one.
pub fn load(base: &Path, game_id: &str) -> Vec<DownloadItem> {
    read_json::<StoredList>(&list_path(base, game_id)).items
}

/// Applies `change` to the list and saves it.
fn update(
    base: &Path,
    game_id: &str,
    change: impl FnOnce(&mut Vec<DownloadItem>),
) -> Result<(), CommandError> {
    let _guard = FILE_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let mut items = load(base, game_id);
    change(&mut items);
    write_json(&list_path(base, game_id), &StoredList { items })
}

/// Appends the items that aren't listed yet, in order. Anything whose id isn't
/// a published file id is ignored, whoever asked.
pub fn add(base: &Path, game_id: &str, items: Vec<DownloadItem>) -> Result<(), CommandError> {
    update(base, game_id, |list| {
        let mut seen: HashSet<String> = list.iter().map(|item| item.id.clone()).collect();
        let fresh = items
            .into_iter()
            .filter(|item| is_item_id(&item.id) && seen.insert(item.id.clone()));
        list.extend(fresh);
    })
}

pub fn remove(base: &Path, game_id: &str, ids: &[String]) -> Result<(), CommandError> {
    update(base, game_id, |list| {
        list.retain(|item| !ids.contains(&item.id));
    })
}

pub fn clear(base: &Path, game_id: &str) -> Result<(), CommandError> {
    update(base, game_id, Vec::clear)
}

/// The Workshop ids of the installed mods of `game_id` (none while it isn't
/// scanned) and of the items on its download list.
pub fn marks(state: &AppState, game_id: &str) -> (HashSet<String>, HashSet<String>) {
    let installed = state
        .with_game(game_id, |game| installed_workshop_ids(&game.mods))
        .unwrap_or_default();
    let listed = load(&state.config_dir, game_id)
        .into_iter()
        .map(|item| item.id)
        .collect();
    (installed, listed)
}

/// Workshop ids of the scanned mods.
pub fn installed_workshop_ids(mods: &[Mod]) -> HashSet<String> {
    mods.iter()
        .filter_map(|found| found.extra.get(WORKSHOP_ID_KEY)?.as_str())
        .map(str::to_string)
        .collect()
}

/// What a Workshop page stands for: one item, or the children of a collection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub ids: Vec<String>,
    pub collection: bool,
}

/// Reads `input` (an id or a Workshop page URL) and asks Steam what it is.
pub fn resolve(input: &str) -> Result<Resolved, CommandError> {
    let id = link_lists::collection_id(input)?;
    let children = link_lists::fetch_collection(&id);
    resolve_children(id, children)
}

/// Steam answers "unavailable" for ids that aren't collections, which are
/// then the single item itself.
fn resolve_children(
    item_id: String,
    children: Result<Vec<String>, CommandError>,
) -> Result<Resolved, CommandError> {
    match children {
        Ok(children) if !children.is_empty() => Ok(Resolved {
            ids: children,
            collection: true,
        }),
        Ok(_) | Err(CommandError::Unavailable(_)) => Ok(Resolved {
            ids: vec![item_id],
            collection: false,
        }),
        Err(error) => Err(error),
    }
}

/// What adding a set of items does to the list.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub to_add: Vec<String>,
    /// Items that were on the list already.
    pub listed: usize,
    /// Installed items left out because only the missing ones were asked for.
    pub installed: usize,
}

/// The items of `ids` to put on the list, each once.
pub fn select(
    ids: &[String],
    installed: &HashSet<String>,
    listed: &HashSet<String>,
    only_missing: bool,
) -> Selection {
    let mut selection = Selection::default();
    let mut seen = HashSet::new();
    for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
        if listed.contains(id) {
            selection.listed += 1;
        } else if only_missing && installed.contains(id) {
            selection.installed += 1;
        } else {
            selection.to_add.push(id.clone());
        }
    }
    selection
}

/// Titles Steam gives the items, by id. Best effort: with Steam out of reach
/// the items are listed by id alone.
pub fn names_of(ids: &[String]) -> HashMap<String, String> {
    steam_workshop::fetch_items(ids)
        .unwrap_or_default()
        .into_iter()
        .map(|item| (item.id, item.title))
        .collect()
}

/// What the Workshop browser shows for the page being viewed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageStatus {
    pub collection: bool,
    /// Every item of the page is installed.
    pub installed: bool,
    /// The page's items that aren't installed are all on the list (and some are).
    pub added: bool,
    /// Items "Add all" would put on the list.
    pub addable: usize,
    /// Items "Add missing" would put on the list.
    pub addable_missing: usize,
}

pub fn page_status(
    page: &Resolved,
    installed: &HashSet<String>,
    listed: &HashSet<String>,
) -> PageStatus {
    let all = select(&page.ids, installed, listed, false);
    let missing = select(&page.ids, installed, listed, true);
    let missing_ids: Vec<&String> = page
        .ids
        .iter()
        .filter(|id| !installed.contains(*id))
        .collect();
    PageStatus {
        collection: page.collection,
        installed: !page.ids.is_empty() && missing_ids.is_empty(),
        added: page.ids.iter().any(|id| listed.contains(id))
            && missing_ids.iter().all(|id| listed.contains(*id)),
        addable: all.to_add.len(),
        addable_missing: missing.to_add.len(),
    }
}

#[cfg(test)]
mod tests {
    use oxisort_core::{GameId, ModId};

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("oxisort-downloads-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create dir");
        dir
    }

    fn installed(id: &str, workshop_id: Option<&str>) -> Mod {
        Mod {
            id: ModId::new(GameId::new("testgame"), id),
            name: format!("Name of {id}"),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: PathBuf::from("mods").join(id),
            source: "test".into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::json!({ "workshop_id": workshop_id }),
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    fn set(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    fn item(id: &str, name: &str) -> DownloadItem {
        DownloadItem {
            id: id.into(),
            name: name.into(),
        }
    }

    fn page(page_ids: &[&str], collection: bool) -> Resolved {
        Resolved {
            ids: ids(page_ids),
            collection,
        }
    }

    #[test]
    fn the_list_is_kept_per_game_between_runs() {
        let dir = temp_dir("kept");
        add(&dir, "rimworld", vec![item("1", "One"), item("2", "")]).expect("add");
        assert_eq!(
            load(&dir, "rimworld"),
            vec![item("1", "One"), item("2", "")]
        );
        assert!(load(&dir, "other").is_empty());
        assert!(dir.join("rimworld/workshop-downloads.json").is_file());
    }

    #[test]
    fn adding_skips_listed_items_and_anything_that_is_not_an_id() {
        let dir = temp_dir("adds-skip");
        add(&dir, "g", vec![item("1", "One")]).expect("add");
        let more = vec![
            item("1", "Again"),
            item("x", ""),
            item("../2", ""),
            item("3", ""),
        ];
        add(&dir, "g", more).expect("add");
        assert_eq!(load(&dir, "g"), vec![item("1", "One"), item("3", "")]);
    }

    #[test]
    fn items_can_be_removed_and_the_list_cleared() {
        let dir = temp_dir("remove-clear");
        add(&dir, "g", vec![item("1", ""), item("2", ""), item("3", "")]).expect("add");
        remove(&dir, "g", &ids(&["2", "9"])).expect("remove");
        assert_eq!(load(&dir, "g"), vec![item("1", ""), item("3", "")]);
        clear(&dir, "g").expect("clear");
        assert!(load(&dir, "g").is_empty());
    }

    #[test]
    fn a_damaged_file_is_an_empty_list() {
        let dir = temp_dir("damaged");
        std::fs::create_dir_all(dir.join("g")).expect("game dir");
        std::fs::write(dir.join("g/workshop-downloads.json"), "{nope").expect("file");
        assert!(load(&dir, "g").is_empty());
    }

    #[test]
    fn a_collection_resolves_to_its_children() {
        let resolved = resolve_children("9".into(), Ok(ids(&["1", "2"]))).ok();
        assert_eq!(resolved, Some(page(&["1", "2"], true)));
    }

    #[test]
    fn anything_that_is_not_a_collection_is_one_item() {
        let unavailable = Err(CommandError::Unavailable("not a collection".into()));
        let resolved = resolve_children("9".into(), unavailable).ok();
        assert_eq!(resolved, Some(page(&["9"], false)));
        let empty = resolve_children("9".into(), Ok(Vec::new())).ok();
        assert_eq!(empty, Some(page(&["9"], false)));
    }

    #[test]
    fn network_errors_are_not_hidden() {
        let offline = Err(CommandError::Network("offline".into()));
        assert!(matches!(
            resolve_children("9".into(), offline),
            Err(CommandError::Network(_))
        ));
    }

    #[test]
    fn selecting_counts_what_is_left_out() {
        let installed = set(&["2"]);
        let listed = set(&["1"]);
        let all = ids(&["1", "2", "3", "3"]);
        let everything = select(&all, &installed, &listed, false);
        assert_eq!(everything.to_add, ids(&["2", "3"]));
        assert_eq!(everything.listed, 1);
        let missing = select(&all, &installed, &listed, true);
        assert_eq!(missing.to_add, ids(&["3"]));
        assert_eq!((missing.listed, missing.installed), (1, 1));
    }

    #[test]
    fn reads_the_workshop_ids_of_installed_mods() {
        let mods = [installed("a", Some("111")), installed("local", None)];
        assert_eq!(installed_workshop_ids(&mods), set(&["111"]));
    }

    #[test]
    fn badges_follow_the_install_and_the_list() {
        let item_page = page(&["1"], false);
        let plain = page_status(&item_page, &set(&[]), &set(&[]));
        assert!(!plain.installed && !plain.added);
        assert_eq!((plain.addable, plain.addable_missing), (1, 1));

        let listed = page_status(&item_page, &set(&[]), &set(&["1"]));
        assert!(listed.added && !listed.installed);
        assert_eq!(listed.addable, 0);

        let installed = page_status(&item_page, &set(&["1"]), &set(&[]));
        assert!(installed.installed && !installed.added);
        assert_eq!((installed.addable, installed.addable_missing), (1, 0));
    }

    #[test]
    fn a_collection_is_added_once_its_missing_items_are_listed() {
        let collection = page(&["1", "2", "3"], true);
        let some = page_status(&collection, &set(&["1"]), &set(&["2"]));
        assert!(!some.added && !some.installed);
        assert_eq!((some.addable, some.addable_missing), (2, 1));

        let all_missing = page_status(&collection, &set(&["1"]), &set(&["2", "3"]));
        assert!(all_missing.added && !all_missing.installed);
        assert_eq!(all_missing.addable_missing, 0);
    }
}
