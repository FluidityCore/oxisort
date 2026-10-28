//! Helpers for running external programs.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use serde::Serialize;

use crate::error::CommandError;

const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Where a background program run (a SteamCMD download, todds…) is at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, specta::Type)]
pub enum Phase {
    /// Nothing was started yet.
    #[default]
    Idle,
    Running,
    Finished,
    Cancelled,
}

/// Console programs shouldn't flash a console window when the app starts them.
#[cfg(windows)]
pub fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub fn hide_console(_command: &mut Command) {}

/// The `tar` that reads zip archives too.
///
/// On Windows that is bsdtar in System32; a `tar` earlier in `PATH` (e.g. GNU
/// tar from Git Bash) can't read zips. Elsewhere the `tar` in `PATH` is used.
pub fn tar_program() -> PathBuf {
    let system_root = std::env::var_os("SystemRoot");
    let system_tar = choose_tar(cfg!(windows), system_root.as_deref());
    if system_tar.is_file() {
        system_tar
    } else {
        PathBuf::from("tar")
    }
}

fn choose_tar(windows: bool, system_root: Option<&OsStr>) -> PathBuf {
    match system_root {
        Some(root) if windows => Path::new(root).join("System32").join("tar.exe"),
        _ => PathBuf::from("tar"),
    }
}

/// Unpacks `archive` into `into` with the system's `tar`. `what` names the
/// program being installed, for error messages.
pub fn extract_archive(archive: &Path, into: &Path, what: &str) -> Result<(), CommandError> {
    let program = tar_program();
    let mut command = Command::new(&program);
    command.arg("-xf").arg(archive).arg("-C").arg(into);
    hide_console(&mut command);
    let output = command.output().map_err(|error| {
        CommandError::Unavailable(format!(
            "{what} can't be unpacked: {} isn't available ({error})",
            program.display()
        ))
    })?;
    if output.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    Err(CommandError::File(format!(
        "unpacking {} failed: {}",
        archive.display(),
        reason.trim()
    )))
}

/// Packs the files `names` (relative to `base`) into the zip `archive` with the
/// system's `tar` (bsdtar picks the zip format from the extension).
pub fn create_zip(archive: &Path, base: &Path, names: &[OsString]) -> Result<(), CommandError> {
    let program = tar_program();
    let mut command = Command::new(&program);
    command.args(["-a", "-cf"]).arg(archive).arg("-C").arg(base);
    command.arg("--").args(names);
    hide_console(&mut command);
    let output = command.output().map_err(|error| {
        CommandError::Unavailable(format!("{} isn't available ({error})", program.display()))
    })?;
    if output.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    Err(CommandError::File(format!(
        "creating {} failed: {}",
        archive.display(),
        reason.trim()
    )))
}

/// Appends `line` to a run's log. Programs redraw their progress many times a
/// second: a line with `redraw_mark` replaces the previous one that has it.
/// The oldest lines are dropped past `max_lines`.
pub fn push_log(log: &mut Vec<String>, line: String, redraw_mark: &str, max_lines: usize) {
    let redraw =
        line.contains(redraw_mark) && log.last().is_some_and(|last| last.contains(redraw_mark));
    if redraw {
        log.pop();
    }
    log.push(line);
    if log.len() > max_lines {
        log.remove(0);
    }
}

/// Cuts a program's raw output into lines. Programs redraw their progress with
/// a lone carriage return, so both `\r` and `\n` end a line.
#[derive(Debug, Default)]
pub struct LineSplitter {
    pending: Vec<u8>,
}

impl LineSplitter {
    /// The lines completed by `bytes`; the rest waits for more.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        let mut lines = Vec::new();
        for &byte in bytes {
            if byte == b'\r' || byte == b'\n' {
                lines.extend(self.take());
            } else {
                self.pending.push(byte);
            }
        }
        lines
    }

    /// The last line, if the output ended without a line break.
    pub fn finish(&mut self) -> Option<String> {
        self.take()
    }

    fn take(&mut self) -> Option<String> {
        let line = String::from_utf8_lossy(&self.pending).trim().to_string();
        self.pending.clear();
        (!line.is_empty()).then_some(line)
    }
}

/// The lines a started program prints on stdout and stderr, as they come.
/// Its output must have been piped.
pub fn read_lines(child: &mut Child) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    if let Some(stdout) = child.stdout.take() {
        pipe_lines(stdout, sender.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        pipe_lines(stderr, sender);
    }
    receiver
}

fn pipe_lines(mut stream: impl Read + Send + 'static, sender: Sender<String>) {
    thread::spawn(move || {
        let mut splitter = LineSplitter::default();
        let mut buffer = [0u8; 4096];
        while let Ok(count) = stream.read(&mut buffer) {
            if count == 0 {
                break;
            }
            for line in splitter.push(&buffer[..count]) {
                if sender.send(line).is_err() {
                    return;
                }
            }
        }
        if let Some(line) = splitter.finish() {
            let _ = sender.send(line);
        }
    });
}

/// Hands each output line to `on_line` until the program exits, killing it if
/// `cancelled` turns true. Returns the program's exit status when it ended by
/// itself, `None` if it was killed.
pub fn watch(
    child: &mut Child,
    lines: &Receiver<String>,
    cancelled: impl Fn() -> bool,
    mut on_line: impl FnMut(String),
) -> Option<std::process::ExitStatus> {
    let mut killed = false;
    loop {
        if cancelled() {
            let _ = child.kill();
            killed = true;
            break;
        }
        match lines.recv_timeout(POLL_INTERVAL) {
            Ok(line) => on_line(line),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = child.wait().ok();
    status.filter(|_| !killed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_uses_the_system32_tar() {
        let tar = choose_tar(true, Some(OsStr::new(r"C:\Windows")));
        assert_eq!(
            tar,
            Path::new(r"C:\Windows").join("System32").join("tar.exe")
        );
    }

    #[test]
    fn other_systems_use_tar_from_path() {
        assert_eq!(
            choose_tar(false, Some(OsStr::new("/root"))),
            Path::new("tar")
        );
    }

    #[test]
    fn windows_without_system_root_uses_tar_from_path() {
        assert_eq!(choose_tar(true, None), Path::new("tar"));
    }

    fn lines(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| text.to_string()).collect()
    }

    #[test]
    fn splits_on_carriage_returns_and_keeps_partial_lines() {
        let mut splitter = LineSplitter::default();
        let first = splitter.push(b"progress 1\rprogress 2\r\nSucc");
        assert_eq!(first, lines(&["progress 1", "progress 2"]));
        assert_eq!(splitter.push(b"ess.\n"), lines(&["Success."]));
        assert_eq!(splitter.push(b"no line break"), Vec::<String>::new());
        assert_eq!(splitter.finish().as_deref(), Some("no line break"));
        assert_eq!(splitter.finish(), None);
    }
}
