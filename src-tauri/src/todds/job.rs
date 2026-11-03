//! A todds run in the background. The UI polls [`ToddsJob::status`] for the
//! live log and can cancel, like a SteamCMD download.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use serde::Serialize;

use super::args::Preset;
use crate::error::CommandError;
use crate::process::{Phase, hide_console, push_log, read_lines, watch};

/// Oldest lines are dropped past this, so a long run can't grow without bound.
const MAX_LOG_LINES: usize = 2000;
const PROGRESS_MARK: &str = "Progress:";

/// A snapshot of the latest run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct ToddsStatus {
    pub phase: Phase,
    /// What the run does; `None` before the first one.
    pub preset: Option<Preset>,
    pub dry_run: bool,
    /// How many mod folders it goes over.
    pub mods: u32,
    /// todds' output (progress lines collapsed).
    pub log: Vec<String>,
    /// Set when todds couldn't run, or failed.
    pub error: Option<String>,
}

/// Everything a run needs, resolved before it starts.
pub struct Plan {
    pub program: PathBuf,
    pub args: Vec<String>,
}

#[derive(Default)]
pub struct ToddsJob {
    cancel: AtomicBool,
    status: Mutex<ToddsStatus>,
}

impl ToddsJob {
    /// Fails while a run is still going.
    pub fn ensure_idle(&self) -> Result<(), CommandError> {
        if self.is_running() {
            return Err(CommandError::Unavailable("todds is already running".into()));
        }
        Ok(())
    }

    /// Starts tracking a run, unless one is still going.
    pub fn begin(&self, preset: Preset, dry_run: bool, mods: u32) -> Result<(), CommandError> {
        let mut status = self.lock();
        if status.phase == Phase::Running {
            return Err(CommandError::Unavailable("todds is already running".into()));
        }
        self.cancel.store(false, Ordering::SeqCst);
        *status = ToddsStatus {
            phase: Phase::Running,
            preset: Some(preset),
            dry_run,
            mods,
            log: Vec::new(),
            error: None,
        };
        Ok(())
    }

    pub fn status(&self) -> ToddsStatus {
        self.lock().clone()
    }

    pub fn is_running(&self) -> bool {
        self.lock().phase == Phase::Running
    }

    /// Stops the running todds by killing it. Does nothing if none runs.
    pub fn cancel(&self) {
        if self.is_running() {
            self.cancel.store(true, Ordering::SeqCst);
        }
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    fn lock(&self) -> MutexGuard<'_, ToddsStatus> {
        self.status
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn log(&self, line: String) {
        let mut status = self.lock();
        push_log(&mut status.log, line, PROGRESS_MARK, MAX_LOG_LINES);
    }

    fn finish(&self, error: Option<String>) {
        if let Some(error) = error.as_ref().filter(|_| !self.cancelled()) {
            log::error!("todds stopped: {error}");
        }
        let mut status = self.lock();
        status.phase = if self.cancelled() {
            Phase::Cancelled
        } else {
            Phase::Finished
        };
        status.error = error.filter(|_| !self.cancelled());
    }
}

/// Runs todds as `plan` says, to the end. Blocks: run it on its own thread.
pub fn run(job: &ToddsJob, plan: &Plan) {
    let error = run_program(job, plan).err();
    job.finish(error);
}

fn run_program(job: &ToddsJob, plan: &Plan) -> Result<(), String> {
    let mut command = Command::new(&plan.program);
    command
        .args(&plan.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console(&mut command);
    log::debug!("running {} {:?}", plan.program.display(), plan.args);
    let mut child = command
        .spawn()
        .map_err(|error| format!("{}: {error}", plan.program.display()))?;
    let lines = read_lines(&mut child);
    let status = watch(
        &mut child,
        &lines,
        || job.cancelled(),
        |line| {
            log::debug!("todds: {line}");
            job.log(line);
        },
    );
    match status {
        Some(status) if !status.success() => Err(format!("todds failed ({status})")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started() -> ToddsJob {
        let job = ToddsJob::default();
        job.begin(Preset::Optimize, false, 2).expect("begin");
        job
    }

    #[test]
    fn a_second_run_waits_for_the_first() {
        let job = started();
        assert!(matches!(
            job.begin(Preset::Clean, true, 1),
            Err(CommandError::Unavailable(_))
        ));
        job.finish(None);
        assert!(job.begin(Preset::Clean, true, 1).is_ok());
        let status = job.status();
        assert_eq!(status.preset, Some(Preset::Clean));
        assert!(status.dry_run);
        assert_eq!(status.mods, 1);
    }

    #[test]
    fn cancelling_ends_the_run_without_an_error() {
        let job = started();
        job.cancel();
        assert!(job.cancelled());
        job.finish(Some("todds failed (exit code: 1)".into()));
        let status = job.status();
        assert_eq!(status.phase, Phase::Cancelled);
        assert_eq!(status.error, None);
    }

    #[test]
    fn cancelling_with_nothing_running_does_nothing() {
        let job = ToddsJob::default();
        job.cancel();
        assert!(!job.cancelled());
    }

    #[test]
    fn a_failure_is_kept_as_the_reason() {
        let job = started();
        job.finish(Some("todds.exe: not found".into()));
        let status = job.status();
        assert_eq!(status.phase, Phase::Finished);
        assert_eq!(status.error.as_deref(), Some("todds.exe: not found"));
    }

    #[test]
    fn progress_redraws_replace_each_other_in_the_log() {
        let job = started();
        for line in ["Launching", "Progress: 1/9", "Progress: 5/9", "Done"] {
            job.log(line.into());
        }
        assert_eq!(job.status().log, ["Launching", "Progress: 5/9", "Done"]);
    }
}
