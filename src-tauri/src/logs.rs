//! Lists and reads a game's log files. The UI names a file from the listing,
//! never a path.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use oxisort_core::{ArchivedLogs, CrashFiles, GameAdapter, GamePaths};
use serde::Serialize;

use crate::error::CommandError;
use crate::log_analysis::insensitive;

/// The most a log read returns: the end of the file, where the latest errors are.
pub const MAX_LOG_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct LogFile {
    pub name: String,
    /// Bytes.
    pub size: u64,
    /// Seconds since the Unix epoch.
    pub modified: u64,
    /// Milliseconds since the Unix epoch, for comparing against a launch time.
    pub modified_ms: u64,
    /// A crash report from outside the log folder (see [`CrashFiles`]).
    pub crash: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct LogContent {
    pub text: String,
    /// Size of the whole file in bytes.
    pub size: u64,
    /// The text is only the end of the file.
    pub truncated: bool,
    /// Where in the file the text ends: where watching for new lines starts.
    pub offset: u64,
    /// Original, one-based number of the first returned line.
    pub first_line: u64,
}

/// A game's log folder and the extensions its log files use.
pub struct LogDir {
    pub path: PathBuf,
    /// Without the dot, e.g. `log`.
    pub extensions: &'static [&'static str],
    /// Case-insensitive regular expression for the names of the logs in
    /// `path`; `None` lists every file with one of the extensions.
    pub names: Option<&'static str>,
    /// Crash reports listed with the logs, from another folder.
    pub crashes: Option<CrashFiles>,
    /// Older sessions' logs, named by their path inside its folder.
    pub archived: Option<ArchivedLogs>,
}

impl LogDir {
    /// Where the game of `adapter` keeps its logs; `None` without a log folder.
    pub fn of(adapter: &dyn GameAdapter, paths: &GamePaths) -> Option<Self> {
        Some(Self {
            path: adapter.log_dir(paths)?,
            extensions: adapter.log_extensions(),
            names: adapter.log_names(),
            crashes: adapter.crash_files(paths),
            archived: adapter.archived_logs(paths),
        })
    }
}

/// A listed log and where it is.
type Listed = (LogFile, PathBuf);

/// The log files directly inside `dir`, its crash reports and its archived
/// logs, newest first.
pub fn list(dir: &LogDir) -> Vec<LogFile> {
    listed(dir).into_iter().map(|(log, _)| log).collect()
}

/// [`list`] with each log's path. A crash report or archived log named like
/// a log before it is left out. Empty if nothing can be read.
fn listed(dir: &LogDir) -> Vec<Listed> {
    let mut logs = files_in(&dir.path, dir.extensions, &names_matching(dir.names), false);
    let crashes = dir.crashes.iter().flat_map(|crashes| {
        let prefix = crashes.prefix.to_lowercase();
        let wanted = move |name: &str| name.to_lowercase().starts_with(&prefix);
        files_in(&crashes.dir, dir.extensions, &wanted, true)
    });
    let archived = dir
        .archived
        .iter()
        .flat_map(|archive| archived(archive, dir.extensions));
    for (log, path) in crashes.chain(archived) {
        if !logs.iter().any(|(listed, _)| listed.name == log.name) {
            logs.push((log, path));
        }
    }
    logs.sort_by(|(a, _), (b, _)| {
        b.modified_ms
            .cmp(&a.modified_ms)
            .then_with(|| a.name.cmp(&b.name))
    });
    logs
}

/// Whether a file name matches `pattern`, any case. Every name does without
/// one; none does if it isn't a valid regular expression.
fn names_matching(pattern: Option<&str>) -> impl Fn(&str) -> bool {
    let regex = pattern.map(insensitive);
    move |name| match &regex {
        None => true,
        Some(regex) => regex.as_ref().is_some_and(|regex| regex.is_match(name)),
    }
}

/// The logs `archive.depth` folder levels below its folder, named by their
/// path from it with `/`, e.g. `logs_2026-11-18/2026-11-18_09-20_DebugLog.txt`.
fn archived(archive: &ArchivedLogs, extensions: &[&str]) -> Vec<Listed> {
    let wanted = names_matching(Some(archive.names));
    let mut folders = vec![(archive.dir.clone(), String::new())];
    for _ in 1..archive.depth {
        folders = folders
            .iter()
            .flat_map(|(folder, prefix)| subfolders(folder, prefix))
            .collect();
    }
    let mut logs = Vec::new();
    for (folder, prefix) in folders {
        for (mut log, path) in files_in(&folder, extensions, &wanted, false) {
            log.name.insert_str(0, &prefix);
            logs.push((log, path));
        }
    }
    logs
}

/// The folders inside `folder`, each with `prefix`, its name and `/`.
fn subfolders(folder: &Path, prefix: &str) -> Vec<(PathBuf, String)> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            Some((entry.path(), format!("{prefix}{name}/")))
        })
        .collect()
}

/// The files of `folder` with one of `extensions` whose names it `accepts`,
/// marked as crash reports with `crash`.
fn files_in(
    folder: &Path,
    extensions: &[&str],
    accepts: &dyn Fn(&str) -> bool,
    crash: bool,
) -> Vec<Listed> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| log_file(&entry, extensions, accepts, crash))
        .collect()
}

fn log_file(
    entry: &fs::DirEntry,
    extensions: &[&str],
    accepts: &dyn Fn(&str) -> bool,
    crash: bool,
) -> Option<Listed> {
    let name = entry.file_name().into_string().ok()?;
    let extension = Path::new(&name).extension()?.to_str()?;
    if !extensions
        .iter()
        .any(|wanted| wanted.eq_ignore_ascii_case(extension))
        || !accepts(&name)
    {
        return None;
    }
    let meta = entry.metadata().ok().filter(fs::Metadata::is_file)?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let log = LogFile {
        name,
        size: meta.len(),
        modified: modified.as_secs(),
        modified_ms: modified.as_millis() as u64,
        crash,
    };
    Some((log, entry.path()))
}

/// Reads the listed log `name` in `dir` (the last [`MAX_LOG_BYTES`] if it's larger).
pub fn read(dir: &LogDir, name: &str) -> Result<LogContent, CommandError> {
    let path = resolve(dir, name)?;
    let io = |error: std::io::Error| CommandError::File(format!("{}: {error}", path.display()));
    let mut file = File::open(&path).map_err(io)?;
    let size = file.metadata().map_err(io)?.len();
    let skipped = size.saturating_sub(MAX_LOG_BYTES);
    let skipped_lines = count_newlines(&mut file, skipped).map_err(io)?;
    let mut bytes = Vec::new();
    file.take(MAX_LOG_BYTES)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    Ok(LogContent {
        text: decode(&bytes, skipped > 0),
        size,
        truncated: skipped > 0,
        offset: skipped + bytes.len() as u64,
        first_line: 1 + skipped_lines + u64::from(skipped > 0 && bytes.contains(&b'\n')),
    })
}

/// Count the omitted prefix in fixed-size blocks, never allocating the whole log.
fn count_newlines(file: &mut File, bytes: u64) -> std::io::Result<u64> {
    let mut prefix = file.take(bytes);
    let mut buffer = [0_u8; 64 * 1024];
    let mut lines = 0;
    loop {
        let read = prefix.read(&mut buffer)?;
        if read == 0 {
            return Ok(lines);
        }
        lines += buffer[..read].iter().filter(|&&byte| byte == b'\n').count() as u64;
    }
}

/// The path of the listed log `name` in `dir`. Never a path outside it.
pub fn resolve(dir: &LogDir, name: &str) -> Result<PathBuf, CommandError> {
    listed(dir)
        .into_iter()
        .find(|(log, _)| log.name == name)
        .map(|(_, path)| path)
        .ok_or_else(|| CommandError::Unavailable(format!("{name} is not a log file")))
}

/// Lossy UTF-8. A cut start drops its partial first line.
fn decode(bytes: &[u8], cut_start: bool) -> String {
    let bytes = match (cut_start, bytes.iter().position(|byte| *byte == b'\n')) {
        (true, Some(newline)) => &bytes[newline + 1..],
        _ => bytes,
    };
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    use super::*;

    fn log_dir(dir: &Path) -> LogDir {
        LogDir {
            path: dir.to_path_buf(),
            extensions: &["log"],
            names: None,
            crashes: None,
            archived: None,
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-logs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn write(dir: &Path, name: &str, content: &[u8], age_secs: u64) {
        let path = dir.join(name);
        fs::write(&path, content).expect("write log");
        let time = SystemTime::now() - Duration::from_secs(age_secs);
        File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(time))
            .expect("set modified");
    }

    #[test]
    fn lists_only_log_files_newest_first() {
        let dir = temp_dir("list");
        write(&dir, "Player-prev.log", b"old", 100);
        write(&dir, "Player.log", b"new!", 10);
        write(&dir, "notes.txt", b"x", 1);
        fs::create_dir(dir.join("folder.log")).expect("create folder");
        let logs = list(&log_dir(&dir));
        let names: Vec<&str> = logs.iter().map(|log| log.name.as_str()).collect();
        assert_eq!(names, ["Player.log", "Player-prev.log"]);
        assert_eq!(logs[0].size, 4);
        assert!(list(&log_dir(&dir.join("missing"))).is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn lists_the_extensions_the_game_uses() {
        let dir = temp_dir("extensions");
        write(&dir, "console.txt", b"new", 10);
        write(&dir, "ItemTracker.LOG", b"old", 100);
        write(&dir, "notes.md", b"x", 1);
        let txt_and_log = LogDir {
            path: dir.clone(),
            extensions: &["txt", "log"],
            names: None,
            crashes: None,
            archived: None,
        };
        let names: Vec<String> = list(&txt_and_log).into_iter().map(|log| log.name).collect();
        assert_eq!(names, ["console.txt", "ItemTracker.LOG"]);
        assert!(resolve(&txt_and_log, "notes.md").is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn reads_a_listed_log_with_lossy_decoding() {
        let dir = temp_dir("read");
        write(&dir, "Player.log", b"ok \xff line\n", 1);
        let content = read(&log_dir(&dir), "Player.log").expect("listed log is readable");
        assert_eq!(content.text, "ok \u{fffd} line\n");
        assert!(!content.truncated);
        assert_eq!(content.offset, 10);
        assert_eq!(content.first_line, 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn refuses_names_that_are_not_in_the_listing() {
        let dir = temp_dir("refuse");
        write(&dir, "Player.log", b"x", 1);
        write(&dir, "secret.txt", b"x", 1);
        for name in ["../Player.log", "secret.txt", "missing.log", ""] {
            assert!(matches!(
                read(&log_dir(&dir), name),
                Err(CommandError::Unavailable(_))
            ));
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn keeps_only_the_end_of_a_large_log() {
        let dir = temp_dir("large");
        let line = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n";
        let lines = (MAX_LOG_BYTES as usize / line.len()) + 2000;
        write(&dir, "Player.log", line.repeat(lines).as_bytes(), 1);
        let content = read(&log_dir(&dir), "Player.log").expect("large log is readable");
        assert!(content.truncated);
        assert_eq!(content.size, (line.len() * lines) as u64);
        assert!(content.text.len() as u64 <= MAX_LOG_BYTES);
        assert_eq!(
            content.first_line as usize,
            lines - content.text.lines().count() + 1
        );
        assert!(
            content
                .text
                .lines()
                .all(|text| text.len() == line.len() - 1)
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_cut_start_drops_the_partial_first_line() {
        assert_eq!(decode(b"tial\nwhole\n", true), "whole\n");
        assert_eq!(decode(b"whole\n", false), "whole\n");
        assert_eq!(decode(b"no newline", true), "no newline");
    }

    #[test]
    fn listing_preserves_subsecond_modification_times() {
        let dir = temp_dir("subseconds");
        for (name, millis) in [("Player-prev.log", 100_250), ("Player.log", 100_750)] {
            write(&dir, name, b"Error: failed", 1);
            File::options()
                .write(true)
                .open(dir.join(name))
                .and_then(|file| file.set_modified(UNIX_EPOCH + Duration::from_millis(millis)))
                .expect("set subsecond timestamp");
        }
        assert_eq!(list(&log_dir(&dir))[0].name, "Player.log");
        assert_eq!(list(&log_dir(&dir))[0].modified_ms, 100_750);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn crash_reports_from_another_folder_are_listed_and_read_there() {
        let dir = temp_dir("crashes");
        let game = dir.join("game");
        fs::create_dir_all(&game).expect("create game folder");
        write(&dir, "console.txt", b"log", 10);
        write(&game, "hs_err_pid123.log", b"crash", 5);
        write(&game, "ProjectZomboid64.exe.log", b"not a crash", 1);
        let logs = LogDir {
            path: dir.clone(),
            extensions: &["txt", "log"],
            names: None,
            crashes: Some(CrashFiles {
                dir: game.clone(),
                prefix: "hs_err_pid",
            }),
            archived: None,
        };
        let listed: Vec<(String, bool)> = list(&logs)
            .into_iter()
            .map(|log| (log.name, log.crash))
            .collect();
        assert_eq!(
            listed,
            [
                ("hs_err_pid123.log".to_string(), true),
                ("console.txt".to_string(), false)
            ]
        );
        assert_eq!(
            resolve(&logs, "hs_err_pid123.log").expect("listed crash"),
            game.join("hs_err_pid123.log")
        );
        assert!(resolve(&logs, "ProjectZomboid64.exe.log").is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn archived_logs_are_listed_from_their_folders_and_read_there() {
        let dir = temp_dir("archived");
        let archive = dir.join("Logs");
        for folder in ["logs_b", "logs_a"] {
            fs::create_dir_all(archive.join(folder)).expect("create archive folder");
        }
        write(&dir, "console.txt", b"now", 10);
        write(&archive, "3_DebugLog.txt", b"current", 10);
        write(&archive.join("logs_b"), "2_DebugLog.txt", b"older", 100);
        write(&archive.join("logs_b"), "2_chat.txt", b"chat", 100);
        write(
            &archive.join("logs_a"),
            "1_debuglog-server.txt",
            b"oldest",
            1000,
        );
        let logs = LogDir {
            extensions: &["txt"],
            archived: Some(ArchivedLogs {
                dir: archive,
                depth: 2,
                names: "_DebugLog",
            }),
            ..log_dir(&dir)
        };
        let names: Vec<String> = list(&logs).into_iter().map(|log| log.name).collect();
        assert_eq!(
            names,
            [
                "console.txt",
                "logs_b/2_DebugLog.txt",
                "logs_a/1_debuglog-server.txt"
            ]
        );
        let older = read(&logs, "logs_b/2_DebugLog.txt").expect("archived log is readable");
        assert_eq!(older.text, "older");
        for name in [
            "logs_b/2_chat.txt",
            "3_DebugLog.txt",
            "../Logs/logs_b/2_DebugLog.txt",
        ] {
            assert!(resolve(&logs, name).is_err(), "{name} is not listed");
        }
        let _ = fs::remove_dir_all(dir);
    }

    /// A `~/Zomboid` laid out like build 42.22's, with fake contents.
    #[test]
    fn zomboid_lists_older_sessions_but_not_other_text_files() {
        let dir = temp_dir("zomboid");
        let user = dir.join("Zomboid");
        let session = user.join("Logs").join("logs_2026-11-18_09-26");
        let day = user.join("Logs").join("logs_2026-07-29");
        for folder in [&session, &day] {
            fs::create_dir_all(folder).expect("create Logs folder");
        }
        write(&user, "console.txt", b"LOG  : General      f:0> now", 10);
        write(&user, "ItemTracker.log", b"a mod's log", 20);
        write(&user, "coop-console.txt", b"hosted", 500);
        write(&user, "version.txt", b"42.22.2", 1);
        write(&user, "viewpoint-classes.txt", b"not a log", 1);
        write(
            &user.join("Logs"),
            "2026-11-18_11-26_DebugLog.txt",
            b"as console.txt",
            10,
        );
        write(&session, "2026-11-18_09-20_DebugLog.txt", b"crashed", 100);
        write(
            &session,
            "2026-11-18_09-20_client chat Test.txt",
            b"chat",
            100,
        );
        write(
            &day,
            "2026-07-29_12-01_DebugLog-server.txt",
            b"hosted",
            1000,
        );
        let paths = GamePaths {
            game_dir: dir.join("game"),
            mod_roots: Vec::new(),
            config_dir: Some(user),
        };
        let logs = LogDir::of(&oxisort_zomboid::Zomboid, &paths).expect("Zomboid has logs");
        let names: Vec<String> = list(&logs).into_iter().map(|log| log.name).collect();
        assert_eq!(
            names,
            [
                "console.txt",
                "ItemTracker.log",
                "logs_2026-11-18_09-26/2026-11-18_09-20_DebugLog.txt",
                "coop-console.txt",
                "logs_2026-07-29/2026-07-29_12-01_DebugLog-server.txt"
            ]
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// Bannerlord's `rgl_log` folder and `Configs/ModLogs`, with fake contents.
    #[test]
    fn bannerlord_lists_mod_logs_beside_its_own() {
        let dir = temp_dir("bannerlord");
        let configs = dir.join("Configs");
        let mod_logs = configs.join("ModLogs");
        fs::create_dir_all(mod_logs.join("old")).expect("create ModLogs");
        write(&dir, "rgl_log_1234.txt", b"[12:00:00.000] game", 10);
        write(&mod_logs, "testlib20261117.txt", b"a library's log", 100);
        write(&mod_logs, "TestMod20261008.log", b"a mod's log", 1000);
        write(&mod_logs, "settings.json", b"{}", 1);
        write(&mod_logs.join("old"), "testlib20261001.txt", b"older", 1);
        let paths = oxisort_bannerlord::paths_for_game(dir.join("game"), Some(configs));
        let logs = LogDir {
            extensions: oxisort_bannerlord::Bannerlord.log_extensions(),
            archived: oxisort_bannerlord::Bannerlord.archived_logs(&paths),
            ..log_dir(&dir)
        };
        let names: Vec<String> = list(&logs).into_iter().map(|log| log.name).collect();
        assert_eq!(
            names,
            [
                "rgl_log_1234.txt",
                "testlib20261117.txt",
                "TestMod20261008.log"
            ]
        );
        let text = read(&logs, "TestMod20261008.log").expect("a mod log is readable");
        assert_eq!(text.text, "a mod's log");
        let _ = fs::remove_dir_all(dir);
    }
}
