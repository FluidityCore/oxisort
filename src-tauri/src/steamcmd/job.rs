//! A SteamCMD download running in the background. The UI polls
//! [`DownloadJob::status`] for the live log and each item's result, and can
//! cancel. One item failing never stops the others.

use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use serde::Serialize;

use super::Layout;
use super::link::{self, Action, Planned};
use super::script::{self, LineSplitter, Outcome};
use crate::error::CommandError;
use crate::process::hide_console;

/// Oldest lines are dropped past this, so a long download can't grow without bound.
const MAX_LOG_LINES: usize = 2000;
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const PROGRESS_MARK: &str = "progress:";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, specta::Type)]
pub enum Phase {
    /// No download was started yet.
    #[default]
    Idle,
    Running,
    Finished,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
pub enum ItemState {
    Pending,
    /// Downloaded, and linked where the game loads mods from.
    Downloaded,
    Failed,
    /// Not tried: the download was cancelled first.
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ItemStatus {
    pub id: String,
    pub state: ItemState,
    /// Why it failed, or a note about what was done.
    pub detail: Option<String>,
}

/// A snapshot of the latest download.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct DownloadStatus {
    pub phase: Phase,
    pub items: Vec<ItemStatus>,
    /// SteamCMD's output (progress lines collapsed) and what Oxisort did after it.
    pub log: Vec<String>,
    /// Set when the download couldn't run at all (SteamCMD wouldn't start…).
    pub error: Option<String>,
}

/// Everything a download needs, resolved before it starts.
pub struct Plan {
    pub program: PathBuf,
    pub layout: Layout,
    pub app_id: u32,
    pub ids: Vec<String>,
    pub validate: bool,
    /// Where the game loads mods from; downloaded items are linked here.
    pub install_dir: PathBuf,
}

#[derive(Default)]
pub struct DownloadJob {
    cancel: AtomicBool,
    status: Mutex<DownloadStatus>,
}

impl DownloadJob {
    /// Starts tracking a download of `ids`, unless one is still running.
    pub fn begin(&self, ids: &[String]) -> Result<(), CommandError> {
        let mut status = self.lock();
        if status.phase == Phase::Running {
            return Err(CommandError::Unavailable(
                "A SteamCMD download is already running".into(),
            ));
        }
        self.cancel.store(false, Ordering::SeqCst);
        *status = DownloadStatus {
            phase: Phase::Running,
            items: ids
                .iter()
                .map(|id| item(id, ItemState::Pending, None))
                .collect(),
            log: Vec::new(),
            error: None,
        };
        Ok(())
    }

    pub fn status(&self) -> DownloadStatus {
        self.lock().clone()
    }

    /// Stops the running download by killing SteamCMD. Does nothing if none runs.
    pub fn cancel(&self) {
        if self.lock().phase == Phase::Running {
            self.cancel.store(true, Ordering::SeqCst);
        }
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    fn lock(&self) -> MutexGuard<'_, DownloadStatus> {
        self.status
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn log(&self, line: String) {
        let mut status = self.lock();
        let log = &mut status.log;
        // SteamCMD redraws its progress many times a second: keep the latest only.
        let redraw = line.contains(PROGRESS_MARK)
            && log.last().is_some_and(|last| last.contains(PROGRESS_MARK));
        if redraw {
            log.pop();
        }
        log.push(line);
        if log.len() > MAX_LOG_LINES {
            log.remove(0);
        }
    }

    fn mark(&self, id: &str, state: ItemState, detail: Option<String>) {
        let mut status = self.lock();
        if let Some(found) = status.items.iter_mut().find(|found| found.id == id) {
            *found = item(id, state, detail);
        }
    }

    fn downloaded(&self) -> Vec<String> {
        let status = self.lock();
        let done = status
            .items
            .iter()
            .filter(|found| found.state == ItemState::Downloaded);
        done.map(|found| found.id.clone()).collect()
    }

    /// Ends the download: items SteamCMD never reported on didn't make it.
    fn finish(&self, error: Option<String>) {
        let cancelled = self.cancelled();
        let reason = error
            .clone()
            .unwrap_or_else(|| "SteamCMD didn't report on it".into());
        let mut status = self.lock();
        let pending = status
            .items
            .iter_mut()
            .filter(|found| found.state == ItemState::Pending);
        for found in pending {
            found.state = if cancelled {
                ItemState::Skipped
            } else {
                ItemState::Failed
            };
            found.detail = (!cancelled).then(|| reason.clone());
        }
        status.error = error;
        status.phase = if cancelled {
            Phase::Cancelled
        } else {
            Phase::Finished
        };
    }
}

fn item(id: &str, state: ItemState, detail: Option<String>) -> ItemStatus {
    ItemStatus {
        id: id.to_string(),
        state,
        detail,
    }
}

/// Runs the download described by `plan` to the end. Blocks: run it on its own thread.
pub fn run(job: &DownloadJob, plan: &Plan) {
    let error = download_all(job, plan).err();
    link_downloaded(job, plan);
    job.finish(error);
}

fn download_all(job: &DownloadJob, plan: &Plan) -> Result<(), String> {
    for batch in plan.ids.chunks(script::BATCH_SIZE) {
        if job.cancelled() {
            break;
        }
        run_batch(job, plan, batch)?;
    }
    Ok(())
}

fn detail(error: CommandError) -> String {
    match error {
        CommandError::Unavailable(text)
        | CommandError::File(text)
        | CommandError::Internal(text) => text,
        other => format!("{other:?}"),
    }
}

fn run_batch(job: &DownloadJob, plan: &Plan, batch: &[String]) -> Result<(), String> {
    let download_dir = plan.layout.download_dir();
    let text =
        script::build_script(&download_dir, plan.app_id, batch, plan.validate).map_err(detail)?;
    let script_path = plan.layout.script_path();
    fs::create_dir_all(plan.layout.root())
        .and_then(|()| fs::write(&script_path, text))
        .map_err(|error| format!("{}: {error}", script_path.display()))?;
    job.log(format!("Downloading {} item(s)…", batch.len()));
    let mut command = Command::new(&plan.program);
    command
        .arg("+runscript")
        .arg(&script_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| format!("{}: {error}", plan.program.display()))?;
    let lines = read_lines(&mut child);
    watch(job, &mut child, &lines);
    Ok(())
}

/// The lines SteamCMD prints on stdout and stderr, as they come.
fn read_lines(child: &mut Child) -> Receiver<String> {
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

/// Records SteamCMD's output until it exits, or kills it if the user cancels.
fn watch(job: &DownloadJob, child: &mut Child, lines: &Receiver<String>) {
    loop {
        if job.cancelled() {
            let _ = child.kill();
            break;
        }
        match lines.recv_timeout(POLL_INTERVAL) {
            Ok(line) => handle_line(job, line),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let _ = child.wait();
}

fn handle_line(job: &DownloadJob, line: String) {
    if let Some(report) = script::parse_line(&line) {
        match report.outcome {
            Outcome::Downloaded => job.mark(&report.id, ItemState::Downloaded, None),
            Outcome::Failed(reason) => job.mark(&report.id, ItemState::Failed, Some(reason)),
        }
    }
    job.log(line);
}

/// Links every item downloaded so far into the game's mods folder.
fn link_downloaded(job: &DownloadJob, plan: &Plan) {
    let done = job.downloaded();
    if done.is_empty() {
        return;
    }
    if let Err(error) = fs::create_dir_all(&plan.install_dir) {
        let reason = format!("couldn't create {}: {error}", plan.install_dir.display());
        for id in &done {
            job.mark(id, ItemState::Failed, Some(reason.clone()));
        }
        return;
    }
    let content = plan.layout.content_dir(plan.app_id);
    for planned in link::plan(&content, &plan.install_dir, &done) {
        apply(job, &planned);
    }
}

fn apply(job: &DownloadJob, planned: &Planned) {
    let id = planned.id.as_str();
    match planned.action {
        Action::Link => match link::create(&planned.link, &planned.target) {
            Ok(()) => job.log(format!("Linked {id} into {}", planned.link.display())),
            Err(error) => {
                let reason = format!("downloaded, but couldn't be linked: {error}");
                job.mark(id, ItemState::Failed, Some(reason));
            }
        },
        Action::AlreadyThere => {
            let note = "already in the mods folder".to_string();
            job.mark(id, ItemState::Downloaded, Some(note));
        }
        Action::NoContent => {
            let reason = "SteamCMD reported success but its folder is missing".to_string();
            job.mark(id, ItemState::Failed, Some(reason));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOWNLOADED_1: &str = "Success. Downloaded item 1 to \"x\" (1 bytes)";

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    fn started(items: &[&str]) -> DownloadJob {
        let job = DownloadJob::default();
        job.begin(&ids(items)).expect("begin");
        job
    }

    fn states(job: &DownloadJob) -> Vec<ItemState> {
        job.status().items.iter().map(|found| found.state).collect()
    }

    #[test]
    fn a_second_download_waits_for_the_first() {
        let job = started(&["1"]);
        assert!(matches!(
            job.begin(&ids(&["2"])),
            Err(CommandError::Unavailable(_))
        ));
        job.finish(None);
        assert!(job.begin(&ids(&["2"])).is_ok());
        assert_eq!(job.status().items[0].id, "2");
    }

    #[test]
    fn what_steamcmd_reports_marks_each_item() {
        let job = started(&["1", "2", "3"]);
        handle_line(&job, DOWNLOADED_1.into());
        handle_line(&job, "ERROR! Download item 2 failed (Failure).".into());
        handle_line(&job, "ERROR! Download item 99 failed (Failure).".into());
        job.finish(None);
        let status = job.status();
        assert_eq!(
            states(&job),
            [ItemState::Downloaded, ItemState::Failed, ItemState::Failed]
        );
        assert_eq!(status.items[1].detail.as_deref(), Some("Failure"));
        assert_eq!(
            status.items[2].detail.as_deref(),
            Some("SteamCMD didn't report on it")
        );
        assert_eq!(status.phase, Phase::Finished);
        assert_eq!(status.log.len(), 3);
    }

    #[test]
    fn cancelling_skips_what_was_not_tried() {
        let job = started(&["1", "2"]);
        handle_line(&job, DOWNLOADED_1.into());
        job.cancel();
        assert!(job.cancelled());
        job.finish(None);
        assert_eq!(states(&job), [ItemState::Downloaded, ItemState::Skipped]);
        assert_eq!(job.status().phase, Phase::Cancelled);
    }

    #[test]
    fn cancelling_with_nothing_running_does_nothing() {
        let job = DownloadJob::default();
        job.cancel();
        assert!(!job.cancelled());
    }

    #[test]
    fn a_failure_to_start_is_the_reason_for_every_pending_item() {
        let job = started(&["1"]);
        job.finish(Some("steamcmd.exe: not found".into()));
        let status = job.status();
        assert_eq!(status.error.as_deref(), Some("steamcmd.exe: not found"));
        let reason = status.items[0].detail.as_deref();
        assert_eq!(reason, Some("steamcmd.exe: not found"));
    }

    #[test]
    fn progress_redraws_replace_each_other_in_the_log() {
        let job = started(&[]);
        let lines = [
            "Logging in",
            "State: progress: 1",
            "State: progress: 2",
            "Done",
        ];
        for line in lines {
            job.log(line.into());
        }
        let expected = ids(&["Logging in", "State: progress: 2", "Done"]);
        assert_eq!(job.status().log, expected);
    }

    #[test]
    fn the_log_keeps_only_the_latest_lines() {
        let job = started(&[]);
        for number in 0..MAX_LOG_LINES + 5 {
            job.log(number.to_string());
        }
        let log = job.status().log;
        assert_eq!(log.len(), MAX_LOG_LINES);
        assert_eq!(log[0], "5");
    }
}
