//! Follows the folders a game's mods live in, and the Steam files that record
//! Workshop installs, and says when they changed so the UI can scan again.
//!
//! Adapted from RimSort app/utils/watchdog.py (GPL-3.0): the same idea of
//! watching the mod folders and the `.acf` files and waiting for a burst of
//! events to end, with one rescan instead of RimSort's per-mod updates.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use notify::{Event, RecursiveMode, Watcher};
use oxisort_core::GamePaths;
use serde::Serialize;

/// How long the folders stay quiet before a burst of events counts as over
/// (a Workshop download writes many files in a row).
pub const QUIET: Duration = Duration::from_millis(1500);
/// How often the cancel flag is looked at while nothing happens.
const POLL: Duration = Duration::from_millis(100);
/// How deep inside a mod root an event matters: the mod's folder (1), its
/// manifest folder (2) and the manifest file (3). Deeper files are the mod's
/// content, which doesn't change what a scan reads.
const MAX_DEPTH: usize = 3;

/// What a watch sends to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind")]
pub enum ModWatchEvent {
    /// The mods changed on disk and have been quiet since: scan again.
    Changed,
    /// The watch could not start. It ends.
    Failed { message: String },
}

/// What is watched: the folders mods are installed in, and files outside them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Targets {
    roots: Vec<PathBuf>,
    files: Vec<PathBuf>,
    config_dir: Option<PathBuf>,
}

impl Targets {
    /// The mod roots the game reports, plus `files` (Steam's `.acf` files).
    pub fn new(paths: &GamePaths, files: Vec<PathBuf>) -> Self {
        Self {
            roots: paths
                .mod_roots
                .iter()
                .map(|root| root.path.clone())
                .collect(),
            files,
            config_dir: paths.config_dir.clone(),
        }
    }

    /// Whether a change at `path` can alter what a scan finds.
    pub fn is_relevant(&self, path: &Path) -> bool {
        if self
            .config_dir
            .as_ref()
            .is_some_and(|dir| path.starts_with(dir))
        {
            return false;
        }
        self.files.iter().any(|file| file == path)
            || self.roots.iter().any(|root| {
                path.strip_prefix(root)
                    .is_ok_and(|inside| (1..=MAX_DEPTH).contains(&inside.components().count()))
            })
    }

    /// Existing folders to ask the OS to watch. A file is found through its
    /// folder, since it may not exist yet or be replaced rather than edited.
    fn watches(&self) -> Vec<(PathBuf, RecursiveMode)> {
        let roots = self
            .roots
            .iter()
            .map(|root| (root.clone(), RecursiveMode::Recursive));
        let parents = self
            .files
            .iter()
            .filter_map(|file| file.parent())
            .map(|parent| (parent.to_path_buf(), RecursiveMode::NonRecursive));
        let mut seen = HashSet::new();
        roots
            .chain(parents)
            .filter(|(path, _)| path.is_dir() && seen.insert(path.clone()))
            .collect()
    }
}

/// Waits for events to stop: a burst counts as one change, reported once
/// `quiet` has passed since its last event.
#[derive(Debug)]
pub struct Debounce {
    quiet: Duration,
    last_event: Option<Instant>,
}

impl Debounce {
    pub fn new(quiet: Duration) -> Self {
        Self {
            quiet,
            last_event: None,
        }
    }

    pub fn record(&mut self, at: Instant) {
        self.last_event = Some(at);
    }

    /// `true` once for each burst, when it has been quiet since its last event.
    pub fn take_due(&mut self, now: Instant) -> bool {
        match self.last_event {
            Some(last) if now.saturating_duration_since(last) >= self.quiet => {
                self.last_event = None;
                true
            }
            _ => false,
        }
    }
}

/// Watches `targets` until `cancel` is set or `on_change` returns `false`
/// (nobody is listening any more), calling it after each burst of changes.
pub fn watch(
    targets: &Targets,
    cancel: &AtomicBool,
    on_change: &mut dyn FnMut() -> bool,
) -> notify::Result<()> {
    let (sender, events) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(sender)?;
    for (path, mode) in targets.watches() {
        watcher.watch(&path, mode)?;
    }
    run(&events, targets, QUIET, cancel, on_change);
    Ok(())
}

fn run(
    events: &Receiver<notify::Result<Event>>,
    targets: &Targets,
    quiet: Duration,
    cancel: &AtomicBool,
    on_change: &mut dyn FnMut() -> bool,
) {
    let mut debounce = Debounce::new(quiet);
    while !cancel.load(Ordering::SeqCst) {
        match events.recv_timeout(POLL) {
            Ok(result) if matters(&result, targets) => debounce.record(Instant::now()),
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if debounce.take_due(Instant::now()) && !on_change() {
            return;
        }
    }
}

/// Reading a file isn't a change. A watch error may mean events were lost, so
/// it counts as one.
fn matters(result: &notify::Result<Event>, targets: &Targets) -> bool {
    match result {
        Ok(event) => {
            !event.kind.is_access() && event.paths.iter().any(|path| targets.is_relevant(path))
        }
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::Sender;
    use std::thread;

    use notify::EventKind;
    use notify::event::{AccessKind, CreateKind, ModifyKind};
    use oxisort_core::ModRoot;

    use super::*;

    fn targets() -> Targets {
        let paths = GamePaths {
            game_dir: PathBuf::from("game"),
            mod_roots: vec![
                ModRoot {
                    label: "local".into(),
                    path: PathBuf::from("game/Mods"),
                },
                ModRoot {
                    label: "workshop".into(),
                    path: PathBuf::from("steam/content/1"),
                },
            ],
            config_dir: None,
        };
        Targets::new(&paths, vec![PathBuf::from("steam/appworkshop_1.acf")])
    }

    fn relevant(path: &str) -> bool {
        targets().is_relevant(Path::new(path))
    }

    #[test]
    fn a_mod_folder_and_its_manifest_in_a_root_matter() {
        assert!(relevant("game/Mods/NewMod"));
        assert!(relevant("game/Mods/NewMod/About"));
        assert!(relevant("steam/content/1/123/About/About.xml"));
    }

    #[test]
    fn the_roots_themselves_and_deep_content_do_not_matter() {
        assert!(!relevant("game/Mods"));
        assert!(!relevant("game/Mods/NewMod/Defs/Things/Weapons.xml"));
    }

    #[test]
    fn only_the_tracked_files_outside_the_roots_matter() {
        assert!(relevant("steam/appworkshop_1.acf"));
        assert!(!relevant("steam/appworkshop_2.acf"));
        assert!(!relevant("elsewhere/Mod"));
    }

    #[test]
    fn publishing_active_lists_and_receipts_does_not_trigger_a_rescan() {
        for path in [
            "game/Config/ModsConfig.xml",
            "game/Config/.oxisort-active.json",
            "game/Config/.oxisort-active.lock",
            "oxisort/example/active-list.json",
        ] {
            assert!(!relevant(path));
        }
    }

    #[test]
    fn a_config_folder_inside_a_mod_root_is_excluded_from_the_watch() {
        let mut targets = targets();
        targets.config_dir = Some(PathBuf::from("game/Mods/Config"));
        assert!(!targets.is_relevant(Path::new("game/Mods/Config/active-list")));
        assert!(!targets.is_relevant(Path::new("game/Mods/Config/.oxisort-active.json")));
        assert!(targets.is_relevant(Path::new("game/Mods/NewMod/About")));
    }

    #[test]
    fn a_file_is_watched_through_its_existing_folder_once() {
        let dir = std::env::temp_dir().join(format!("oxisort-mod-watch-{}", std::process::id()));
        let root = dir.join("Mods");
        std::fs::create_dir_all(&root).expect("create root");
        let paths = GamePaths {
            game_dir: dir.clone(),
            mod_roots: vec![
                ModRoot {
                    label: "a".into(),
                    path: root.clone(),
                },
                ModRoot {
                    label: "missing".into(),
                    path: dir.join("Gone"),
                },
            ],
            config_dir: None,
        };
        let files = vec![dir.join("one.acf"), dir.join("two.acf")];
        let watches = Targets::new(&paths, files).watches();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            watches,
            [
                (root, RecursiveMode::Recursive),
                (dir, RecursiveMode::NonRecursive)
            ]
        );
    }

    #[test]
    fn a_burst_is_due_once_after_its_last_event() {
        let start = Instant::now();
        let mut debounce = Debounce::new(Duration::from_secs(2));
        assert!(!debounce.take_due(start));
        debounce.record(start);
        debounce.record(start + Duration::from_secs(1));
        assert!(!debounce.take_due(start + Duration::from_secs(2)));
        assert!(debounce.take_due(start + Duration::from_secs(3)));
        assert!(!debounce.take_due(start + Duration::from_secs(9)));
    }

    fn event(kind: EventKind, path: &str) -> notify::Result<Event> {
        Ok(Event::new(kind).add_path(PathBuf::from(path)))
    }

    #[test]
    fn reading_a_file_or_touching_something_else_is_ignored() {
        let read = event(EventKind::Access(AccessKind::Any), "game/Mods/Mod");
        let other = event(EventKind::Create(CreateKind::Folder), "elsewhere/Mod");
        let made = event(EventKind::Create(CreateKind::Folder), "game/Mods/Mod");
        let edited = event(EventKind::Modify(ModifyKind::Any), "game/Mods/Mod/About");
        assert!(!matters(&read, &targets()));
        assert!(!matters(&other, &targets()));
        assert!(matters(&made, &targets()));
        assert!(matters(&edited, &targets()));
        assert!(matters(&Err(notify::Error::generic("lost")), &targets()));
    }

    fn report(send: impl FnOnce(&Sender<notify::Result<Event>>) + Send, wait: Duration) -> usize {
        let (sender, events) = mpsc::channel();
        let cancel = AtomicBool::new(false);
        let mut changes = 0;
        thread::scope(|scope| {
            scope.spawn(|| {
                let events = events;
                run(
                    &events,
                    &targets(),
                    Duration::from_millis(150),
                    &cancel,
                    &mut || {
                        changes += 1;
                        true
                    },
                );
            });
            send(&sender);
            thread::sleep(wait);
            cancel.store(true, Ordering::SeqCst);
        });
        changes
    }

    #[test]
    fn a_burst_of_events_reports_one_change() {
        let changes = report(
            |sender| {
                for name in ["a", "b", "c"] {
                    let path = format!("game/Mods/{name}");
                    sender
                        .send(event(EventKind::Create(CreateKind::Folder), &path))
                        .expect("send");
                    thread::sleep(Duration::from_millis(30));
                }
            },
            Duration::from_millis(700),
        );
        assert_eq!(changes, 1);
    }

    #[test]
    fn events_that_do_not_matter_report_nothing() {
        let changes = report(
            |sender| {
                sender
                    .send(event(EventKind::Access(AccessKind::Any), "game/Mods/Mod"))
                    .expect("send");
            },
            Duration::from_millis(500),
        );
        assert_eq!(changes, 0);
    }
}
