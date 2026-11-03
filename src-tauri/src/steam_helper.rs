//! The app's side of `oxisort-steam-helper` (`crates/tools/steam-helper`), the
//! separate MIT-licensed program that talks to Steam through Steamworks.
//!
//! The app never links Steamworks: it starts the helper, which sits next to
//! the app's exe, and reads the report it prints.
//!
//! # Wire protocol
//!
//! Kept in sync by hand with the helper (`crates/tools/steam-helper/src/main.rs`):
//!
//! - Arguments: `--steam-unsubscribe <app_id> <published_file_id>...` or
//!   `--steam-subscribe <app_id> <published_file_id>...` (see [`Request`]).
//!   `--steam-export-collection <app_id>` receives JSON on stdin and returns a
//!   `collection` report with collection_id, optional error and legal status.
//! - Stdout: one line of JSON, a [`Report`] tagged by `status`. Steamworks may
//!   log other lines before it, so read the last line.
//! - Exit code: 0 if every item was handled, 1 if some failed, 2 if Steam
//!   couldn't be used at all (or the arguments were wrong).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::error::CommandError;
use crate::process::hide_console;

/// End-to-end tests point this at a stand-in that prints a canned report, so
/// they never talk to the real Steam. Unset in normal use.
const HELPER_VAR: &str = "OXISORT_STEAM_HELPER";

/// The helper's file name, without the platform's exe suffix.
const HELPER_NAME: &str = "oxisort-steam-helper";

/// Longer than the helper's own wait for Steam, to cover starting Steamworks.
const HELPER_TIMEOUT: Duration = Duration::from_secs(30);
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// What to ask Steam to do with Workshop items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Subscribe,
    Unsubscribe,
}

impl Request {
    /// First argument of the helper, followed by the App ID and the item ids.
    const fn flag(self) -> &'static str {
        match self {
            Self::Subscribe => "--steam-subscribe",
            Self::Unsubscribe => "--steam-unsubscribe",
        }
    }
}

/// An item Steam couldn't subscribe to or unsubscribe from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Failure {
    pub id: String,
    pub reason: String,
}

/// What the helper did with each item.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Outcome {
    /// Ids Steam accepted: `unsubscribed` or `subscribed` in the report, by request.
    #[serde(rename = "unsubscribed", alias = "subscribed")]
    pub succeeded: Vec<String>,
    pub failed: Vec<Failure>,
}

/// What the helper prints on stdout, as one line of JSON.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Report {
    Collection(CollectionOutcome),
    Done(Outcome),
    /// Steamworks couldn't connect to a running Steam client.
    SteamNotRunning {
        message: String,
    },
    /// Bad arguments, or Steamworks failed to start for another reason.
    Failed {
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize, specta::Type)]
pub struct CollectionOutcome {
    pub collection_id: String,
    pub error: Option<String>,
    pub needs_legal_agreement: bool,
}

/// Collection metadata and ordered children travel on stdin, avoiding OS argument limits.
pub async fn export_collection(
    app_id: u32,
    json: String,
) -> Result<CollectionOutcome, CommandError> {
    let args = vec!["--steam-export-collection".into(), app_id.to_string()];
    let output = tauri::async_runtime::spawn_blocking(move || {
        run_with_input(&args, Some(&json), Duration::from_secs(360))
    })
    .await
    .map_err(|e| CommandError::Internal(e.to_string()))??;
    collection_outcome(parse_report(&output)?)
}

fn collection_outcome(report: Report) -> Result<CollectionOutcome, CommandError> {
    match report {
        Report::Collection(result) => Ok(result),
        Report::SteamNotRunning { .. } => Err(CommandError::SteamNotRunning),
        report => outcome(report)
            .and_then(|_| Err(CommandError::Internal("Missing collection report".into()))),
    }
}

/// Asks Steam, through the helper, to apply `request` to the Workshop items
/// of `app_id`, off the calling thread.
pub async fn run(
    request: Request,
    app_id: u32,
    item_ids: Vec<String>,
) -> Result<Outcome, CommandError> {
    tauri::async_runtime::spawn_blocking(move || run_blocking(request, app_id, &item_ids))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))?
}

/// [`run`] on the calling thread, for work that is already off the async runtime.
pub fn run_blocking(
    request: Request,
    app_id: u32,
    item_ids: &[String],
) -> Result<Outcome, CommandError> {
    let output = run_helper(&helper_args(request, app_id, item_ids))?;
    outcome(parse_report(&output)?)
}

/// The stand-in from [`HELPER_VAR`] if set, otherwise the helper next to this exe.
pub fn program() -> Result<PathBuf, CommandError> {
    if let Some(program) = std::env::var_os(HELPER_VAR).filter(|program| !program.is_empty()) {
        return Ok(program.into());
    }
    let exe = std::env::current_exe().map_err(|error| CommandError::Internal(error.to_string()))?;
    next_to(&exe)
}

/// The helper in the same folder as `exe`, or why it can't be used.
fn next_to(exe: &Path) -> Result<PathBuf, CommandError> {
    let name = format!("{HELPER_NAME}{}", std::env::consts::EXE_SUFFIX);
    let helper = exe.with_file_name(name);
    if helper.is_file() {
        return Ok(helper);
    }
    Err(CommandError::Unavailable(format!(
        "Oxisort's Steam helper is missing ({}). Reinstall Oxisort to restore it.",
        helper.display()
    )))
}

/// Arguments that start the helper for `request` on `item_ids`.
fn helper_args(request: Request, app_id: u32, item_ids: &[String]) -> Vec<String> {
    [request.flag().to_string(), app_id.to_string()]
        .into_iter()
        .chain(item_ids.iter().cloned())
        .collect()
}

/// Runs the helper and returns what it printed, killing it if it takes too long.
fn run_helper(args: &[String]) -> Result<String, CommandError> {
    run_with_input(args, None, HELPER_TIMEOUT)
}

fn run_with_input(
    args: &[String],
    input: Option<&str>,
    timeout: Duration,
) -> Result<String, CommandError> {
    let program = program()?;
    run_program(&program, args, input, timeout)
}

fn run_program(
    program: &Path,
    args: &[String],
    input: Option<&str>,
    timeout: Duration,
) -> Result<String, CommandError> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_console(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| CommandError::Internal(format!("{}: {error}", program.display())))?;
    if let (Some(input), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin
            .write_all(input.as_bytes())
            .map_err(|e| CommandError::Internal(e.to_string()))?;
    }
    read_output(child, timeout)
}

fn read_output(mut child: Child, timeout: Duration) -> Result<String, CommandError> {
    let stdout = child.stdout.take();
    let reader = thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut stdout) = stdout {
            // A partial read leaves no report, which `parse_report` rejects.
            let _ = stdout.read_to_string(&mut text);
        }
        text
    });
    wait_or_kill(&mut child, timeout)?;
    reader
        .join()
        .map_err(|_| CommandError::Internal("couldn't read the Steam helper's output".into()))
}

fn wait_or_kill(child: &mut Child, timeout: Duration) -> Result<(), CommandError> {
    let deadline = Instant::now() + timeout;
    let internal = |error: std::io::Error| CommandError::Internal(error.to_string());
    while child.try_wait().map_err(internal)?.is_none() {
        if Instant::now() >= deadline {
            child.kill().map_err(internal)?;
            child.wait().map_err(internal)?;
            return Err(CommandError::Unavailable(
                "Steam didn't answer in time".into(),
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
    Ok(())
}

/// The helper's report: its last line, since Steamworks may log to stdout too.
fn parse_report(output: &str) -> Result<Report, CommandError> {
    let line = output.lines().rev().find(|line| !line.trim().is_empty());
    line.and_then(|line| serde_json::from_str(line).ok())
        .ok_or_else(|| {
            CommandError::Internal(format!(
                "unexpected output from the Steam helper: {}",
                line.unwrap_or("nothing")
            ))
        })
}

/// What happened to each item, or why Steam couldn't be used at all.
fn outcome(report: Report) -> Result<Outcome, CommandError> {
    match report {
        Report::Collection(_) => Err(CommandError::Internal(
            "Unexpected collection report".into(),
        )),
        Report::Done(outcome) => Ok(outcome),
        Report::SteamNotRunning { .. } => Err(CommandError::Unavailable(
            "Steam isn't running. Start Steam and try again.".into(),
        )),
        Report::Failed { message } => Err(CommandError::Unavailable(format!(
            "Steam couldn't be used: {message}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_protocol_retains_partial_ids_and_reports_missing_steam() {
        let report = parse_report("Steam log\n{\"status\":\"collection\",\"collection_id\":\"33\",\"error\":\"Item 22 failed\",\"needs_legal_agreement\":true}\n").unwrap();
        let result = collection_outcome(report).unwrap();
        assert_eq!(result.collection_id, "33");
        assert_eq!(result.error.as_deref(), Some("Item 22 failed"));
        assert!(result.needs_legal_agreement);
        let no_steam =
            parse_report(r#"{"status":"steam_not_running","message":"offline"}"#).unwrap();
        assert!(matches!(
            collection_outcome(no_steam),
            Err(CommandError::SteamNotRunning)
        ));
        let wrong = Report::Done(Outcome {
            succeeded: vec![],
            failed: vec![],
        });
        assert!(collection_outcome(wrong).is_err());
    }

    #[test]
    #[cfg(windows)]
    fn fake_collection_helper_receives_json_over_stdin() {
        let dir =
            std::env::temp_dir().join(format!("oxisort-collection-wire-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("helper.cmd");
        let report = r#"{"status":"collection","collection_id":"33","error":null,"needs_legal_agreement":false}"#;
        let script = format!(
            "@echo off\r\nmore > \"{}\"\r\necho {report}\r\n",
            dir.join("input.json").display()
        );
        std::fs::write(&program, script).unwrap();
        let input = r#"{"title":"two words","description":"first\nsecond","visibility":2,"collection_id":null,"items":["22","11"]}"#;
        let args = ids(&["--steam-export-collection", "42"]);
        let output = run_program(&program, &args, Some(input), Duration::from_secs(5)).unwrap();
        let result = collection_outcome(parse_report(&output).unwrap()).unwrap();
        assert_eq!(result.collection_id, "33");
        assert!(result.error.is_none());
        let recorded = std::fs::read_to_string(dir.join("input.json")).unwrap();
        let received: serde_json::Value = serde_json::from_str(recorded.trim()).unwrap();
        assert_eq!(received["items"], serde_json::json!(["22", "11"]));
        assert_eq!(received["description"], "first\nsecond");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn a_missing_helper_is_unavailable() {
        let exe = Path::new("no-such-folder").join("oxisort.exe");
        let missing = next_to(&exe);
        assert!(
            matches!(missing, Err(CommandError::Unavailable(detail)) if detail.contains(HELPER_NAME))
        );
    }

    #[test]
    fn helper_args_name_the_request_app_and_items() {
        let items = ids(&["11", "22"]);
        let unsubscribe = helper_args(Request::Unsubscribe, 294100, &items);
        assert_eq!(
            unsubscribe,
            ids(&["--steam-unsubscribe", "294100", "11", "22"])
        );
        let subscribe = helper_args(Request::Subscribe, 294100, &items);
        assert_eq!(subscribe, ids(&["--steam-subscribe", "294100", "11", "22"]));
    }

    #[test]
    fn reads_every_report_shape() {
        let failure = || Failure {
            id: "22".into(),
            reason: "x".into(),
        };
        let expected = Report::Done(Outcome {
            succeeded: ids(&["11"]),
            failed: vec![failure()],
        });
        for key in ["unsubscribed", "subscribed"] {
            let done = format!(
                r#"{{"status":"done","{key}":["11"],"failed":[{{"id":"22","reason":"x"}}]}}"#
            );
            assert_eq!(
                serde_json::from_str::<Report>(&done).ok(),
                Some(expected.clone())
            );
        }
        let not_running = r#"{"status":"steam_not_running","message":"no"}"#;
        let expected = Report::SteamNotRunning {
            message: "no".into(),
        };
        assert_eq!(
            serde_json::from_str::<Report>(not_running).ok(),
            Some(expected)
        );
        let failed = r#"{"status":"failed","message":"bad"}"#;
        let expected = Report::Failed {
            message: "bad".into(),
        };
        assert_eq!(serde_json::from_str::<Report>(failed).ok(), Some(expected));
    }

    #[test]
    fn parses_the_last_line_of_the_output() {
        let output = "Setting breakpad minidump AppID = 294100\n\
            {\"status\":\"done\",\"subscribed\":[\"11\"],\"failed\":[]}\n\n";
        let expected = Report::Done(Outcome {
            succeeded: ids(&["11"]),
            failed: Vec::new(),
        });
        assert_eq!(parse_report(output).ok(), Some(expected));
    }

    #[test]
    fn output_without_a_report_is_an_error() {
        for output in ["", "crashed\n", "{\"status\":\"maybe\"}"] {
            assert!(matches!(
                parse_report(output),
                Err(CommandError::Internal(_))
            ));
        }
    }

    #[test]
    fn steam_not_running_is_unavailable() {
        let message = String::from("no client");
        let refused = outcome(Report::SteamNotRunning { message });
        assert!(
            matches!(refused, Err(CommandError::Unavailable(detail)) if detail.contains("isn't running"))
        );
        let message = String::from("broken");
        let refused = outcome(Report::Failed { message });
        assert!(
            matches!(refused, Err(CommandError::Unavailable(detail)) if detail.contains("broken"))
        );
    }
}
