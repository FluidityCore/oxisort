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
//! - Arguments: `--steam-unsubscribe <app_id> <published_file_id>...` or
//!   `--steam-subscribe <app_id> <published_file_id>...` (which also asks Steam
//!   to download each item it subscribed to, at high priority).
//!   `--steam-export-collection <app_id>` reads JSON from stdin: title,
//!   description, numeric visibility (0 public, 1 friends, 2 private), optional
//!   collection_id and ordered items. Its `collection` report retains the id
//!   on partial failure, with error and needs_legal_agreement fields.
//! - Stdout: one line of JSON, a [`Report`] tagged by `status`. Steamworks may
//!   log other lines before it, so the app reads the last line. The ids that
//!   worked are listed under `unsubscribed` or `subscribed`, by request.
//! - Exit code: 0 if every item was handled, 1 if some failed, 2 if Steam
//!   couldn't be used at all (or the arguments were wrong).

use std::collections::HashMap;
use std::ffi::OsString;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use steamworks::{Client, PublishedFileId, SteamAPIInitError, SteamError};

mod collection;

/// First argument, followed by the App ID and the published file ids to
/// unsubscribe from.
const UNSUBSCRIBE_FLAG: &str = "--steam-unsubscribe";
/// First argument, followed by the App ID and the published file ids to
/// subscribe to.
const SUBSCRIBE_FLAG: &str = "--steam-subscribe";

/// How long to wait for Steam to confirm every (un)subscription.
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(15);
const PUMP_INTERVAL: Duration = Duration::from_millis(50);

/// Reason given for an item Steam didn't answer about in time.
const NO_ANSWER: &str = "Steam didn't answer in time";

/// What the helper was asked to do with the items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Request {
    Unsubscribe,
    Subscribe,
}

/// An item Steam couldn't subscribe to or unsubscribe from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Failure {
    id: String,
    reason: String,
}

/// What the helper prints on stdout, as one line of JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Report {
    Collection {
        collection_id: String,
        error: Option<String>,
        needs_legal_agreement: bool,
    },
    #[serde(rename = "done")]
    Unsubscribed {
        unsubscribed: Vec<String>,
        failed: Vec<Failure>,
    },
    #[serde(rename = "done")]
    Subscribed {
        subscribed: Vec<String>,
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
    let report = if args.first().is_some_and(|arg| arg == collection::FLAG) {
        collection::run(&args)
    } else {
        match parse_args(&args) {
            Ok((request, app_id, ids)) => handle(request, app_id, &ids),
            Err(message) => Report::Failed { message },
        }
    };
    match serde_json::to_string(&report) {
        Ok(json) => println!("{json}"),
        Err(error) => eprintln!("couldn't write the report: {error}"),
    }
    exit_code(&report)
}

/// The request, App ID and item ids, from the arguments after the program name.
fn parse_args(args: &[String]) -> Result<(Request, u32, Vec<u64>), String> {
    let (flag, args) = args.split_first().ok_or("missing request")?;
    let request = match flag.as_str() {
        UNSUBSCRIBE_FLAG => Request::Unsubscribe,
        SUBSCRIBE_FLAG => Request::Subscribe,
        _ => return Err(format!("unknown request: {flag}")),
    };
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
    Ok((request, app_id, ids))
}

fn exit_code(report: &Report) -> i32 {
    match report {
        Report::Collection { error, .. } => i32::from(error.is_some()),
        Report::Unsubscribed { failed, .. } | Report::Subscribed { failed, .. } => {
            i32::from(!failed.is_empty())
        }
        Report::SteamNotRunning { .. } | Report::Failed { .. } => 2,
    }
}

/// Connects to Steam as the game and applies `request` to every item.
fn handle(request: Request, app_id: u32, ids: &[u64]) -> Report {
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
    let results = ask_steam(&client, request, ids);
    let (done, failed) = split_results(ids, &results);
    match request {
        Request::Unsubscribe => Report::Unsubscribed {
            unsubscribed: done,
            failed,
        },
        Request::Subscribe => {
            start_downloads(&client, &done);
            Report::Subscribed {
                subscribed: done,
                failed,
            }
        }
    }
}

/// Sends `request` for each item and waits for Steam's answers.
fn ask_steam(client: &Client, request: Request, ids: &[u64]) -> HashMap<u64, Result<(), String>> {
    let (sender, receiver) = mpsc::channel();
    let ugc = client.ugc();
    for &id in ids {
        let sender = sender.clone();
        let answer = move |result| {
            // The receiver is gone only once the helper stopped waiting.
            let _ = sender.send((id, result));
        };
        match request {
            Request::Unsubscribe => ugc.unsubscribe_item(PublishedFileId(id), answer),
            Request::Subscribe => ugc.subscribe_item(PublishedFileId(id), answer),
        }
    }
    wait_for_results(client, &receiver, ids.len())
}

/// Asks Steam to download the subscribed items now, ahead of its own queue.
fn start_downloads(client: &Client, ids: &[String]) {
    let ugc = client.ugc();
    for id in ids.iter().filter_map(|id| id.parse().ok()) {
        ugc.download_item(PublishedFileId(id), true);
    }
    // Lets Steam take the requests before this process exits.
    client.run_callbacks();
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

/// The ids Steam accepted and the failures, given its answer for each; unanswered ids failed.
fn split_results(
    ids: &[u64],
    results: &HashMap<u64, Result<(), String>>,
) -> (Vec<String>, Vec<Failure>) {
    let mut done = Vec::new();
    let mut failed = Vec::new();
    for id in ids {
        match results.get(id) {
            Some(Ok(())) => done.push(id.to_string()),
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
    (done, failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn failure(id: &str, reason: &str) -> Failure {
        Failure {
            id: id.into(),
            reason: reason.into(),
        }
    }

    #[test]
    fn parses_the_request_app_id_and_item_ids() {
        let unsubscribe = parse_args(&strings(&[UNSUBSCRIBE_FLAG, "294100", "11", "22"]));
        assert_eq!(
            unsubscribe,
            Ok((Request::Unsubscribe, 294100, vec![11, 22]))
        );
        let subscribe = parse_args(&strings(&[SUBSCRIBE_FLAG, "294100", "11"]));
        assert_eq!(subscribe, Ok((Request::Subscribe, 294100, vec![11])));
    }

    #[test]
    fn refuses_missing_or_invalid_ids() {
        for flag in [UNSUBSCRIBE_FLAG, SUBSCRIBE_FLAG] {
            assert!(parse_args(&strings(&[flag])).is_err());
            assert!(parse_args(&strings(&[flag, "294100"])).is_err());
            assert!(parse_args(&strings(&[flag, "game", "11"])).is_err());
            assert!(parse_args(&strings(&[flag, "294100", "11", "../x"])).is_err());
        }
    }

    #[test]
    fn refuses_other_requests() {
        assert!(parse_args(&[]).is_err());
        assert!(parse_args(&strings(&["--other", "294100", "11"])).is_err());
        let args: Vec<OsString> = vec!["oxisort-steam-helper.exe".into(), "--other".into()];
        assert_eq!(run(&args), 2);
    }

    #[test]
    fn splits_results_and_fails_the_unanswered_ones() {
        let results = HashMap::from([(11, Ok(())), (22, Err("Access denied".to_string()))]);
        let (done, failed) = split_results(&[11, 22, 33], &results);
        assert_eq!(done, strings(&["11"]));
        assert_eq!(
            failed,
            vec![failure("22", "Access denied"), failure("33", NO_ANSWER)]
        );
    }

    #[test]
    fn exit_code_tells_full_success_from_failures() {
        let unsubscribed = |failed: Vec<Failure>| Report::Unsubscribed {
            unsubscribed: Vec::new(),
            failed,
        };
        let subscribed = |failed: Vec<Failure>| Report::Subscribed {
            subscribed: Vec::new(),
            failed,
        };
        assert_eq!(exit_code(&unsubscribed(Vec::new())), 0);
        assert_eq!(exit_code(&unsubscribed(vec![failure("1", "x")])), 1);
        assert_eq!(exit_code(&subscribed(Vec::new())), 0);
        assert_eq!(exit_code(&subscribed(vec![failure("1", "x")])), 1);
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
        let unsubscribed = serde_json::to_string(&Report::Unsubscribed {
            unsubscribed: strings(&["11"]),
            failed: vec![failure("22", "x")],
        });
        assert_eq!(
            unsubscribed.ok().as_deref(),
            Some(r#"{"status":"done","unsubscribed":["11"],"failed":[{"id":"22","reason":"x"}]}"#)
        );
        let subscribed = serde_json::to_string(&Report::Subscribed {
            subscribed: strings(&["11"]),
            failed: vec![failure("22", "x")],
        });
        assert_eq!(
            subscribed.ok().as_deref(),
            Some(r#"{"status":"done","subscribed":["11"],"failed":[{"id":"22","reason":"x"}]}"#)
        );
    }
}
