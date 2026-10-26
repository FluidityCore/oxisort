//! `oxisort-steam-helper`: a short-lived program that talks to Steam through
//! Steamworks for Oxisort.
//!
//! It is the only program of Oxisort that links Valve's Steamworks SDK
//! (`steam_api64.dll`), and it's MIT-licensed so the GPL app never links it:
//! the app only starts this program and reads what it prints.
//!
//! Initializing Steamworks with a game's App ID also makes Steam treat the
//! process as that game running, which would block launching it while Oxisort
//! is open, so this runs in its own process that exits right away.
//!
//! Independent implementation. The separate short-lived process approach
//! follows RimSort (which uses SteamworksPy) and icculus/steamshim; no RimSort
//! code is used.
//!
//! # Wire protocol
//!
//! Kept in sync by hand with the app (`src-tauri/src/steam_helper.rs`):
//!
//! - Arguments: `--steam-unsubscribe <app_id> <published_file_id>...`
//! - Stdout: one line of JSON, a [`Report`] tagged by `status`. Steamworks may
//!   log other lines before it, so the app reads the last line.
//! - Exit code: 0 if every item was unsubscribed, 1 if some failed, 2 if Steam
//!   couldn't be used at all (or the arguments were wrong).

use std::collections::HashMap;
use std::ffi::OsString;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use steamworks::{Client, PublishedFileId, SteamAPIInitError, SteamError};

/// First argument, followed by the App ID and the published file ids to
/// unsubscribe from.
const FLAG: &str = "--steam-unsubscribe";

/// How long to wait for Steam to confirm every unsubscription.
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(15);
const PUMP_INTERVAL: Duration = Duration::from_millis(50);

/// Reason given for an item Steam didn't answer about in time.
const NO_ANSWER: &str = "Steam didn't answer in time";

/// An item Steam couldn't unsubscribe from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Failure {
    id: String,
    reason: String,
}

/// What the helper prints on stdout, as one line of JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Report {
    Done {
        unsubscribed: Vec<String>,
        failed: Vec<Failure>,
    },
    /// Steamworks couldn't connect to a running Steam client.
    SteamNotRunning { message: String },
    /// Bad arguments, or Steamworks failed to start for another reason.
    Failed { message: String },
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().collect();
    std::process::exit(run(&args));
}

/// Runs the request in the process `args` (program first), prints its report
/// and returns the exit code to end the process with.
fn run(args: &[OsString]) -> i32 {
    let args: Vec<String> = args
        .iter()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let report = match parse_args(&args) {
        Ok((app_id, ids)) => unsubscribe(app_id, &ids),
        Err(message) => Report::Failed { message },
    };
    match serde_json::to_string(&report) {
        Ok(json) => println!("{json}"),
        Err(error) => eprintln!("couldn't write the report: {error}"),
    }
    exit_code(&report)
}

/// The App ID and item ids, from the arguments after the program name.
fn parse_args(args: &[String]) -> Result<(u32, Vec<u64>), String> {
    let (flag, args) = args.split_first().ok_or("missing request")?;
    if flag != FLAG {
        return Err(format!("unknown request: {flag}"));
    }
    let (app_id, ids) = args.split_first().ok_or("missing App ID")?;
    let app_id = app_id
        .parse()
        .map_err(|_| format!("invalid App ID: {app_id}"))?;
    if ids.is_empty() {
        return Err("no item ids".into());
    }
    let ids = ids
        .iter()
        .map(|id| id.parse().map_err(|_| format!("invalid item id: {id}")))
        .collect::<Result<_, _>>()?;
    Ok((app_id, ids))
}

fn exit_code(report: &Report) -> i32 {
    match report {
        Report::Done { failed, .. } if failed.is_empty() => 0,
        Report::Done { .. } => 1,
        Report::SteamNotRunning { .. } | Report::Failed { .. } => 2,
    }
}

fn unsubscribe(app_id: u32, ids: &[u64]) -> Report {
    let client = match Client::init_app(app_id) {
        Ok(client) => client,
        Err(SteamAPIInitError::NoSteamClient(message)) => {
            return Report::SteamNotRunning { message };
        }
        Err(error) => {
            return Report::Failed {
                message: error.to_string(),
            };
        }
    };
    let (sender, receiver) = mpsc::channel();
    let ugc = client.ugc();
    for &id in ids {
        let sender = sender.clone();
        ugc.unsubscribe_item(PublishedFileId(id), move |result| {
            // The receiver is gone only once the helper stopped waiting.
            let _ = sender.send((id, result));
        });
    }
    report(ids, &wait_for_results(&client, &receiver, ids.len()))
}

/// Pumps Steam callbacks until `expected` results arrived or time runs out.
fn wait_for_results(
    client: &Client,
    receiver: &Receiver<(u64, Result<(), SteamError>)>,
    expected: usize,
) -> HashMap<u64, Result<(), String>> {
    let deadline = Instant::now() + CALLBACK_TIMEOUT;
    let mut results = HashMap::new();
    while results.len() < expected && Instant::now() < deadline {
        client.run_callbacks();
        for (id, result) in receiver.try_iter() {
            results.insert(id, result.map_err(|error| error.to_string()));
        }
        thread::sleep(PUMP_INTERVAL);
    }
    results
}

/// The report for `ids`, given Steam's answer for each; unanswered ids failed.
fn report(ids: &[u64], results: &HashMap<u64, Result<(), String>>) -> Report {
    let mut unsubscribed = Vec::new();
    let mut failed = Vec::new();
    for id in ids {
        match results.get(id) {
            Some(Ok(())) => unsubscribed.push(id.to_string()),
            Some(Err(reason)) => failed.push(Failure {
                id: id.to_string(),
                reason: reason.clone(),
            }),
            None => failed.push(Failure {
                id: id.to_string(),
                reason: NO_ANSWER.into(),
            }),
        }
    }
    Report::Done {
        unsubscribed,
        failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_the_app_id_and_item_ids() {
        let parsed = parse_args(&strings(&[FLAG, "294100", "11", "22"]));
        assert_eq!(parsed, Ok((294100, vec![11, 22])));
    }

    #[test]
    fn refuses_missing_or_invalid_ids() {
        assert!(parse_args(&strings(&[FLAG])).is_err());
        assert!(parse_args(&strings(&[FLAG, "294100"])).is_err());
        assert!(parse_args(&strings(&[FLAG, "game", "11"])).is_err());
        assert!(parse_args(&strings(&[FLAG, "294100", "11", "../x"])).is_err());
    }

    #[test]
    fn refuses_other_requests() {
        assert!(parse_args(&[]).is_err());
        assert!(parse_args(&strings(&["--other", "294100", "11"])).is_err());
        let args: Vec<OsString> = vec!["oxisort-steam-helper.exe".into(), "--other".into()];
        assert_eq!(run(&args), 2);
    }

    #[test]
    fn reports_each_item_and_fails_the_unanswered_ones() {
        let results = HashMap::from([(11, Ok(())), (22, Err("Access denied".to_string()))]);
        let expected = Report::Done {
            unsubscribed: strings(&["11"]),
            failed: vec![
                Failure {
                    id: "22".into(),
                    reason: "Access denied".into(),
                },
                Failure {
                    id: "33".into(),
                    reason: NO_ANSWER.into(),
                },
            ],
        };
        assert_eq!(report(&[11, 22, 33], &results), expected);
    }

    #[test]
    fn exit_code_tells_full_success_from_failures() {
        let done = |failed: Vec<Failure>| Report::Done {
            unsubscribed: Vec::new(),
            failed,
        };
        let failure = Failure {
            id: "1".into(),
            reason: "x".into(),
        };
        assert_eq!(exit_code(&done(Vec::new())), 0);
        assert_eq!(exit_code(&done(vec![failure])), 1);
        let message = String::new();
        assert_eq!(exit_code(&Report::SteamNotRunning { message }), 2);
    }

    #[test]
    fn report_is_tagged_json() {
        let json = serde_json::to_string(&Report::SteamNotRunning {
            message: "no".into(),
        });
        assert_eq!(
            json.ok().as_deref(),
            Some(r#"{"status":"steam_not_running","message":"no"}"#)
        );
        let done = serde_json::to_string(&Report::Done {
            unsubscribed: strings(&["11"]),
            failed: vec![Failure {
                id: "22".into(),
                reason: "x".into(),
            }],
        });
        assert_eq!(
            done.ok().as_deref(),
            Some(r#"{"status":"done","unsubscribed":["11"],"failed":[{"id":"22","reason":"x"}]}"#)
        );
    }
}
