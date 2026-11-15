//! Daily backup of a game's saves: the first time the game is launched on a
//! day, the newest saves are compressed into `Saves_<YYYY-MM-DD>.zip` in
//! `<config dir>/<game_id>/backups/` and the oldest backups are deleted.
//!
//! Adapted from RimSort app/utils/files.py `create_saves_backup` and
//! `cleanup_old_backups` (GPL-3.0)

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use oxisort_core::{GameAdapter, GamePaths};

use crate::dates::civil_date;
use crate::error::CommandError;
use crate::process::create_zip;
use crate::saves::{newest_files, newest_folders};
use crate::settings::GameSettings;

/// Saves backed up each day unless the user picks another number.
pub const DEFAULT_SAVES: u32 = 5;
/// Backups kept unless the user picks another number; older ones are deleted.
pub const DEFAULT_KEEP: u32 = 7;
/// The most saves a backup can hold, so the `tar` command line stays short.
pub const MAX_SAVES: u32 = 200;
/// The most backups the user can ask to keep.
pub const MAX_KEEP: u32 = 365;

const PREFIX: &str = "Saves_";
const EXTENSION: &str = ".zip";
const DATE_LEN: usize = "YYYY-MM-DD".len();

/// Everything a backup needs, owned so it can move to a background thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupJob {
    pub saves_dir: PathBuf,
    /// Folder levels to each save, for games that keep a save per folder.
    pub save_depth: Option<usize>,
    pub backups_dir: PathBuf,
    pub saves: usize,
    pub keep: usize,
}

pub fn backups_dir(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("backups")
}

/// Today's date (UTC) as `YYYY-MM-DD`.
pub fn today() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    civil_date(seconds)
}

pub fn backup_name(date: &str) -> String {
    format!("{PREFIX}{date}{EXTENSION}")
}

/// The date in a backup's file name; `None` for any other file.
fn backup_date(name: &str) -> Option<&str> {
    let date = name.strip_prefix(PREFIX)?.strip_suffix(EXTENSION)?;
    let shaped = date.len() == DATE_LEN
        && date.char_indices().all(|(index, char)| match index {
            4 | 7 => char == '-',
            _ => char.is_ascii_digit(),
        });
    shaped.then_some(date)
}

/// The backups in `dir`, oldest first. A missing folder has none.
fn backups(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && file_date(path).is_some())
        .collect();
    found.sort();
    found
}

fn file_date(path: &Path) -> Option<&str> {
    backup_date(path.file_name()?.to_str()?)
}

/// Whether the backup of `date` already exists, i.e. it isn't the first launch of the day.
pub fn has_backup_for(dir: &Path, date: &str) -> bool {
    dir.join(backup_name(date)).is_file()
}

/// The backups to delete so that only the newest `keep` stay; `ordered` is oldest first.
fn expired(ordered: &[PathBuf], keep: usize) -> &[PathBuf] {
    &ordered[..ordered.len().saturating_sub(keep)]
}

fn prune(dir: &Path, keep: usize) {
    for path in expired(&backups(dir), keep) {
        if let Err(error) = fs::remove_file(path) {
            log::warn!("saves backup: can't delete {}: {error}", path.display());
        }
    }
}

/// Backs up the newest files of the saves folder (like RimSort, whatever their
/// extension) as the backup of `date`, then applies the retention.
/// Returns the new backup, or `None` when there was nothing to do: the day already
/// has one, or the game has no saves.
pub fn run(job: &BackupJob, date: &str) -> Result<Option<PathBuf>, CommandError> {
    if has_backup_for(&job.backups_dir, date) {
        return Ok(None);
    }
    let saves = match job.save_depth {
        Some(depth) => newest_folders(&job.saves_dir, depth, job.saves),
        None => newest_files(&job.saves_dir, job.saves, |_| true),
    };
    let names: Vec<OsString> = saves
        .iter()
        .filter_map(|path| path.strip_prefix(&job.saves_dir).ok())
        .map(OsString::from)
        .collect();
    if names.is_empty() {
        return Ok(None);
    }
    fs::create_dir_all(&job.backups_dir)
        .map_err(|error| CommandError::File(format!("{}: {error}", job.backups_dir.display())))?;
    let archive = job.backups_dir.join(backup_name(date));
    write_archive(&archive, &job.saves_dir, &names)?;
    prune(&job.backups_dir, job.keep);
    Ok(Some(archive))
}

/// Writes to a side file first, so an interrupted run never leaves a backup that
/// would count as the day's.
fn write_archive(archive: &Path, saves_dir: &Path, names: &[OsString]) -> Result<(), CommandError> {
    let partial = archive.with_extension("partial.zip");
    let result = create_zip(&partial, saves_dir, names).and_then(|()| {
        fs::rename(&partial, archive)
            .map_err(|error| CommandError::File(format!("{}: {error}", archive.display())))
    });
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result
}

/// The backup job for a game, if the user turned the backup on and the game
/// has a saves folder.
pub fn job_for(
    base: &Path,
    game_id: &str,
    options: &GameSettings,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
) -> Option<BackupJob> {
    if !options.backup_saves {
        return None;
    }
    let saves = options.backup_saves_count.unwrap_or(DEFAULT_SAVES);
    let keep = options.backup_saves_keep.unwrap_or(DEFAULT_KEEP);
    Some(BackupJob {
        saves_dir: adapter.saves_dir(paths)?,
        save_depth: adapter.save_folders().map(|folders| folders.depth),
        backups_dir: backups_dir(base, game_id),
        saves: saves as usize,
        keep: keep as usize,
    })
}

/// Backs up in a background thread: the launch never waits for it, and a
/// failure only reaches the log.
pub fn start(job: BackupJob) {
    let spawned = thread::Builder::new()
        .name("saves-backup".into())
        .spawn(move || {
            if let Err(error) = run(&job, &today()) {
                log::error!("saves backup failed: {error:?}");
            }
        });
    if let Err(error) = spawned {
        log::error!("saves backup can't start: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn a_backup_is_named_after_its_day() {
        assert_eq!(backup_name("2026-10-28"), "Saves_2026-10-28.zip");
        assert_eq!(backup_date("Saves_2026-10-28.zip"), Some("2026-10-28"));
    }

    #[test]
    fn other_files_are_not_backups() {
        for name in [
            "Saves_2026-10-28.partial.zip",
            "Saves_2026-10-28.zip.bak",
            "Saves_26-10-28.zip",
            "Saves_2026_10_28.zip",
            "saves_2026-10-28.zip",
            "Other_2026-10-28.zip",
            "Saves_.zip",
        ] {
            assert_eq!(backup_date(name), None, "{name}");
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("oxisort-backup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn touch(dir: &Path, names: &[&str]) {
        for name in names {
            fs::write(dir.join(name), name).expect("write file");
        }
    }

    fn listed(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .expect("read dir")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn pruning_keeps_the_newest_backups_and_leaves_other_files_alone() {
        let dir = temp_dir("prune");
        touch(
            &dir,
            &[
                "Saves_2026-10-01.zip",
                "Saves_2026-10-03.zip",
                "Saves_2026-10-02.zip",
                "Saves_2026-10-04.zip",
                "notes.txt",
            ],
        );
        prune(&dir, 2);
        assert_eq!(
            listed(&dir),
            ["Saves_2026-10-03.zip", "Saves_2026-10-04.zip", "notes.txt"]
        );
        let _ = fs::remove_dir_all(dir);
    }

    fn job(root: &Path, saves: usize) -> BackupJob {
        BackupJob {
            saves_dir: root.join("Saves"),
            save_depth: None,
            backups_dir: root.join("backups"),
            saves,
            keep: 3,
        }
    }

    #[test]
    fn games_with_a_folder_per_save_back_up_those_folders() {
        let root = temp_dir("folders");
        let job = BackupJob {
            save_depth: Some(2),
            ..job(&root, 5)
        };
        let save = job.saves_dir.join("Sandbox").join("Test save");
        fs::create_dir_all(&save).expect("create save");
        touch(&save, &["map_0_0.bin"]);
        let archive = run(&job, "2026-10-28")
            .expect("backed up")
            .expect("a save to back up");
        assert!(archive.is_file());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zomboid_saves_are_folders_two_levels_down() {
        let paths = GamePaths {
            game_dir: "game".into(),
            mod_roots: Vec::new(),
            config_dir: Some("home/Zomboid".into()),
        };
        let adapter = oxisort_zomboid::Zomboid;
        let job = job_for(
            Path::new("config"),
            "zomboid",
            &settings(true),
            &adapter,
            &paths,
        )
        .expect("enabled backup has a job");
        assert_eq!(job.saves_dir, Path::new("home/Zomboid").join("Saves"));
        assert_eq!(job.save_depth, Some(2));
    }

    #[test]
    fn the_first_launch_of_the_day_is_when_its_backup_is_missing() {
        let root = temp_dir("first-launch");
        let job = job(&root, 5);
        fs::create_dir_all(&job.backups_dir).expect("create backups dir");
        touch(&job.backups_dir, &["Saves_2026-10-27.zip"]);
        assert!(has_backup_for(&job.backups_dir, "2026-10-27"));
        assert!(!has_backup_for(&job.backups_dir, "2026-10-28"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn nothing_is_backed_up_twice_a_day_or_without_saves() {
        let root = temp_dir("skip");
        let job = job(&root, 5);
        assert_eq!(run(&job, "2026-10-28").expect("no saves is fine"), None);
        assert!(!job.backups_dir.exists(), "no empty backups folder");

        fs::create_dir_all(&job.backups_dir).expect("create backups dir");
        fs::create_dir_all(&job.saves_dir).expect("create saves dir");
        touch(&job.saves_dir, &["a.rws"]);
        touch(&job.backups_dir, &["Saves_2026-10-28.zip"]);
        assert_eq!(run(&job, "2026-10-28").expect("already done"), None);
        assert_eq!(listed(&job.backups_dir), ["Saves_2026-10-28.zip"]);
        let _ = fs::remove_dir_all(root);
    }

    fn settings(enabled: bool) -> GameSettings {
        GameSettings {
            backup_saves: enabled,
            ..GameSettings::default()
        }
    }

    fn rimworld_paths() -> GamePaths {
        GamePaths {
            game_dir: "game".into(),
            mod_roots: Vec::new(),
            config_dir: Some("user/Config".into()),
        }
    }

    #[test]
    fn the_backup_is_off_by_default_and_uses_the_adapter_saves_folder() {
        let adapter = oxisort_rimworld::RimWorld;
        let base = Path::new("config");
        assert_eq!(
            job_for(
                base,
                "rimworld",
                &settings(false),
                &adapter,
                &rimworld_paths()
            ),
            None
        );
        let job = job_for(
            base,
            "rimworld",
            &settings(true),
            &adapter,
            &rimworld_paths(),
        )
        .expect("enabled backup has a job");
        assert_eq!(job.saves_dir, Path::new("user").join("Saves"));
        assert_eq!(job.backups_dir, base.join("rimworld").join("backups"));
        assert_eq!((job.saves, job.keep), (5, 7));
    }

    #[test]
    fn a_game_without_a_saves_folder_has_no_backup() {
        let mut paths = rimworld_paths();
        paths.config_dir = None;
        let job = job_for(
            Path::new("config"),
            "rimworld",
            &settings(true),
            &oxisort_rimworld::RimWorld,
            &paths,
        );
        assert_eq!(job, None);
    }

    #[test]
    fn retention_deletes_the_oldest_beyond_the_kept_ones() {
        let all = paths(&["a.zip", "b.zip", "c.zip", "d.zip"]);
        assert_eq!(expired(&all, 2), paths(&["a.zip", "b.zip"]));
        assert_eq!(expired(&all, 4), Vec::<PathBuf>::new());
        assert_eq!(expired(&all, 9), Vec::<PathBuf>::new());
        assert_eq!(expired(&all, 0), all);
    }
}
