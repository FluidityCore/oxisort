//! A new instance whose own list comes from a shared link, a Workshop
//! collection, a mod list file or a saved game.
//!
//! The list is read first and the instance made after, so a link that can't be
//! read never creates one. If saving the list fails, the instance is deleted.
//! What the list brings besides its mods (notes, tags) waits in the instance as a
//! [`PendingImport`] until the app opens it and reviews it.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxisort_core::{GameAdapter, GamePaths};
use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::error::CommandError;
use crate::instances::{self, Instance, Seed};
use crate::list_notes::ListNotes;
use crate::mod_lists::{self, ImportedList};
use crate::mod_patches::Context as PatchContext;
use crate::patch_sharing::{self, PatchImport};
use crate::settings::write_json;
use crate::shared_lists::{self, LinkedList, NoteConflict};
use crate::{active_list, link_lists, saves, separate_version};

/// Holds a list's notes until the new instance is first opened.
pub const PENDING: &str = "pending-import.json";

/// Where a new instance's list comes from, as the dialog asks for it.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "kind")]
pub enum ListOrigin {
    /// A Rentry or PrivateBin link.
    Link { link: String },
    /// A Steam Workshop collection, by URL or id.
    Collection { link: String },
    /// A mod list file the user picks.
    File,
    /// A saved game the user picks.
    Save,
}

/// An origin once any file has been picked.
#[derive(Debug, Clone)]
pub enum Source {
    Link(String),
    Collection(String),
    File(PathBuf),
    Save(PathBuf),
}

/// What a list is matched against: the instance the new one takes its folders from.
pub struct Context<'a> {
    pub adapter: &'a dyn GameAdapter,
    pub base: &'a Path,
    pub from: &'a str,
    pub paths: &'a GamePaths,
    pub installed: &'a HashSet<String>,
    pub catalog: Option<Arc<Catalog>>,
}

/// What the imported list left to review when its instance is first opened.
#[derive(Debug, Serialize, Deserialize, specta::Type)]
pub struct PendingImport {
    pub active_count: u32,
    pub missing_count: u32,
    pub notes: ListNotes,
    pub conflicts: Vec<NoteConflict>,
    /// What installing the list's mod patches did; lists from before they were shared have none.
    #[serde(default)]
    pub patch_import: PatchImport,
}

/// Reads the list `source` names, matching it with the installed mods.
pub fn read(source: &Source, context: &Context) -> Result<LinkedList, CommandError> {
    let is_installed = |id: &str| context.installed.contains(id);
    let adapter = context.adapter;
    match source {
        Source::Link(link) => {
            shared_lists::import_link(link, adapter, &ListNotes::default(), is_installed)
        }
        Source::Collection(link) => link_lists::read_collection(
            link,
            adapter,
            context.paths,
            context.base,
            context.from,
            context.catalog.clone(),
            is_installed,
        )
        .map(plain),
        Source::File(path) => mod_lists::import(path, adapter, is_installed).map(plain),
        Source::Save(path) => saves::read_save_list(path, adapter)
            .map(|ids| plain(mod_lists::resolve(ids, adapter, is_installed))),
    }
}

fn plain(list: ImportedList) -> LinkedList {
    LinkedList {
        list,
        notes: ListNotes::default(),
        conflicts: Vec::new(),
        patches: Vec::new(),
        patch_import: None,
    }
}

/// Makes the instance `name` with the folders of `from` and `imported` as its
/// list. The list's patches go into the new instance's patch mod, matched
/// against the mods in `source`, the scan of `from`.
pub fn create(
    base: &Path,
    adapter: &dyn GameAdapter,
    name: &str,
    from: &str,
    imported: &LinkedList,
    source: &PatchContext,
) -> Result<Instance, CommandError> {
    let seed = Seed::Paths { from: from.into() };
    let instance = separate_version::create(base, adapter, name, &seed)?;
    if let Err(error) = save_list(base, adapter, &instance.key, imported, source) {
        let _ = instances::delete(base, &instance.key);
        return Err(error);
    }
    Ok(instance)
}

fn save_list(
    base: &Path,
    adapter: &dyn GameAdapter,
    key: &str,
    imported: &LinkedList,
    source: &PatchContext,
) -> Result<(), CommandError> {
    let mut entries = entries(adapter, &imported.list);
    if entries.is_empty() {
        return Err(CommandError::Unavailable("the list has no mods".into()));
    }
    active_list::assign(base, key, entries.clone())?;
    let patch_import = patch_sharing::install(adapter, base, key, source, &imported.patches);
    if let Some(id) = &patch_import.patch_mod_id {
        entries.push(id.clone());
        active_list::assign(base, key, entries)?;
    }
    let list = &imported.list;
    write_json(
        &base.join(key).join(PENDING),
        &PendingImport {
            active_count: count(&list.active),
            missing_count: count(&list.missing),
            notes: imported.notes.clone(),
            conflicts: imported.conflicts.clone(),
            patch_import,
        },
    )
}

/// The list's entries in file order, missing mods included, each mod once.
/// Entries keep the selector of the copy they name when the list had one.
fn entries(adapter: &dyn GameAdapter, list: &ImportedList) -> Vec<String> {
    if list.copy_ids.is_empty() {
        return list.active.iter().chain(&list.missing).cloned().collect();
    }
    let mut seen = HashSet::new();
    list.copy_ids
        .iter()
        .filter(|id| seen.insert(adapter.canonical_mod_id(id)))
        .cloned()
        .collect()
}

fn count(ids: &[String]) -> u32 {
    u32::try_from(ids.len()).unwrap_or(u32::MAX)
}

/// The import `key` is waiting to have reviewed, which is then forgotten.
pub fn take_pending(base: &Path, key: &str) -> Result<Option<PendingImport>, CommandError> {
    let path = base.join(key).join(PENDING);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(CommandError::File(format!("{}: {error}", path.display()))),
    };
    let _ = fs::remove_file(&path);
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
}

#[cfg(test)]
mod tests {
    use oxisort_rimworld::RimWorld;

    use super::*;
    use crate::list_notes::ModNote;
    use crate::settings::{GameSettings, save};

    const GAME: &str = "rimworld";
    const SHARED: &str = r#"{"version":1,"game_id":"rimworld","mods":[
        {"id":"Ludeon.RimWorld","note":{"tags":["core"],"color":null,"comment":"base"}},
        {"id":"test.gone"}]}"#;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-instance-import-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn installed() -> HashSet<String> {
        ["ludeon.rimworld".to_string()].into()
    }

    fn shared(text: &str) -> LinkedList {
        shared_lists::import(text, &RimWorld, &ListNotes::default(), |id| {
            installed().contains(id)
        })
        .unwrap()
    }

    /// A scan of the source instance that found no mods.
    fn no_mods() -> PatchContext {
        PatchContext {
            paths: GamePaths {
                game_dir: PathBuf::new(),
                mod_roots: vec![],
                config_dir: None,
            },
            mods: vec![],
            version: None,
        }
    }

    fn keys(base: &Path) -> Vec<String> {
        instances::list(base, GAME)
            .into_iter()
            .map(|instance| instance.key)
            .collect()
    }

    #[test]
    fn a_shared_list_becomes_the_instances_own_list_with_its_missing_mods() {
        let base = temp("shared");
        let source = GameSettings {
            game_dir: Some("game".into()),
            ..GameSettings::default()
        };
        save(&base, GAME, &source).unwrap();
        let made = create(
            &base,
            &RimWorld,
            "Shared",
            GAME,
            &shared(SHARED),
            &no_mods(),
        )
        .unwrap();
        let own = active_list::saved(&base, &made.key).unwrap().unwrap();
        assert_eq!(own.ids.unwrap(), ["Ludeon.RimWorld", "test.gone"]);
        assert_eq!(
            crate::settings::load(&base, &made.key).game_dir,
            source.game_dir
        );
        assert!(active_list::saved(&base, GAME).unwrap().is_none());
    }

    #[test]
    fn notes_wait_in_the_instance_until_they_are_taken_once() {
        let base = temp("pending");
        let made = create(
            &base,
            &RimWorld,
            "Shared",
            GAME,
            &shared(SHARED),
            &no_mods(),
        )
        .unwrap();
        let pending = take_pending(&base, &made.key).unwrap().unwrap();
        assert_eq!((pending.active_count, pending.missing_count), (1, 1));
        assert_eq!(
            pending.notes.mods["ludeon.rimworld"],
            ModNote {
                tags: vec!["core".into()],
                color: None,
                comment: "base".into()
            }
        );
        assert!(pending.conflicts.is_empty());
        assert!(take_pending(&base, &made.key).unwrap().is_none());
    }

    #[test]
    fn a_plain_list_keeps_its_order_and_collection_ids() {
        let base = temp("plain");
        let list = plain(ImportedList {
            active: vec!["ludeon.rimworld".into()],
            missing: vec!["Workshop 7".into()],
            copy_ids: vec![],
        });
        let made = create(&base, &RimWorld, "Collection", GAME, &list, &no_mods()).unwrap();
        let own = active_list::saved(&base, &made.key).unwrap().unwrap();
        assert_eq!(own.ids.unwrap(), ["ludeon.rimworld", "Workshop 7"]);
    }

    #[test]
    fn repeated_entries_count_once() {
        let list = ImportedList {
            active: vec!["ludeon.rimworld".into()],
            missing: vec![],
            copy_ids: vec!["Ludeon.RimWorld".into(), "ludeon.rimworld".into()],
        };
        assert_eq!(entries(&RimWorld, &list), ["Ludeon.RimWorld"]);
    }

    #[test]
    fn an_unreadable_link_reads_nothing_and_leaves_no_instance() {
        let base = temp("invalid-link");
        let paths = GamePaths {
            game_dir: base.join("game"),
            mod_roots: vec![],
            config_dir: None,
        };
        let installed = installed();
        let context = Context {
            adapter: &RimWorld,
            base: &base,
            from: GAME,
            paths: &paths,
            installed: &installed,
            catalog: None,
        };
        for source in [
            Source::Link("not a link".into()),
            Source::Collection("https://evil.test/?id=1".into()),
            Source::File(base.join("missing.xml")),
        ] {
            assert!(read(&source, &context).is_err(), "{source:?}");
        }
        assert_eq!(keys(&base), [GAME]);
    }

    #[test]
    fn an_empty_list_is_refused_and_its_instance_deleted() {
        let base = temp("empty");
        let empty = plain(ImportedList {
            active: vec![],
            missing: vec![],
            copy_ids: vec![],
        });
        assert!(create(&base, &RimWorld, "Empty", GAME, &empty, &no_mods()).is_err());
        assert_eq!(keys(&base), [GAME]);
        assert!(!base.join("rimworld@empty").exists());
    }

    #[test]
    fn a_taken_name_or_unknown_source_instance_creates_nothing() {
        let base = temp("refused");
        instances::create(&base, GAME, "Taken", &Seed::Empty).unwrap();
        let list = shared(SHARED);
        assert!(create(&base, &RimWorld, "taken", GAME, &list, &no_mods()).is_err());
        assert!(
            create(
                &base,
                &RimWorld,
                "Other",
                "rimworld@missing",
                &list,
                &no_mods()
            )
            .is_err()
        );
        assert_eq!(keys(&base), [GAME, "rimworld@taken"]);
    }

    #[test]
    fn a_clone_of_a_new_instance_does_not_copy_the_pending_review() {
        let base = temp("clone");
        let made = create(
            &base,
            &RimWorld,
            "Shared",
            GAME,
            &shared(SHARED),
            &no_mods(),
        )
        .unwrap();
        let seed = Seed::Clone {
            from: made.key.clone(),
        };
        let copy = instances::create(&base, GAME, "Copy", &seed).unwrap();
        assert!(!base.join(&copy.key).join(PENDING).exists());
        assert!(take_pending(&base, &made.key).unwrap().is_some());
    }
}
