//! Short-lived helper process that talks to Steam through Steamworks.
//!
//! Initializing Steamworks with a game's App ID makes Steam treat the process
//! as that game running, which would block launching it while Oxisort is open.
//! So the app never initializes Steamworks itself: it starts its own exe with
//! [`FLAG`], and that process unsubscribes, prints a [`Report`] as JSON on
//! stdout and exits.
//!
//! Adapted from RimSort app/utils/steam/steamworks/wrapper.py (GPL-3.0).

use std::collections::HashMap;
use std::ffi::OsString;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use steamworks::{Client, PublishedFileId, SteamAPIInitError, SteamError};

/// First argument that starts the helper instead of the app, followed by the
/// App ID and the published file ids to unsubscribe from.
pub const FLAG: &str = "--steam-unsubscribe";

/// How long to wait for Steam to confirm every unsubscription.
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(15);
const PUMP_INTERVAL: Duration = Duration::from_millis(50);

/// Reason given for an item Steam didn't answer about in time.
const NO_ANSWER: &str = "Steam didn't answer in time";

/// An item Steam couldn't unsubscribe from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub id: String,
    pub reason: String,
}

/// What the helper prints on stdout, as one line of JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Report {
    Done {
        unsubscribed: Vec<String>,
        failed: Vec<Failure>,
    },
    /// Steamworks couldn't connect to a running Steam client.
    SteamNotRunning { message: String },
    /// Bad arguments, or Steamworks failed to start for another reason.
    Failed { message: String },
}

/// Runs the helper if the process `args` (program first) ask for it, and
/// returns the exit code to end the process with.
pub fn run_if_requested(args: &[OsString]) -> Option<i32> {
    if args.get(1).is_none_or(|flag| flag != FLAG) {
        return None;
    }
    let rest: Vec<String> = args[2..]
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let report = match parse_args(&rest) {
        Ok((app_id, ids)) => unsubscribe(app_id, &ids),
        Err(message) => Report::Failed { message },
    };
    match serde_json::to_string(&report) {
        Ok(json) => println!("{json}"),
        Err(error) => eprintln!("couldn't write the report: {error}"),
    }
    Some(exit_code(&report))
}

/// The App ID and item ids, from the arguments after [`FLAG`].
fn parse_args(args: &[String]) -> Result<(u32, Vec<u64>), String> {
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
        let parsed = parse_args(&strings(&["294100", "11", "22"]));
        assert_eq!(parsed, Ok((294100, vec![11, 22])));
    }

    #[test]
    fn refuses_missing_or_invalid_ids() {
        assert!(parse_args(&[]).is_err());
        assert!(parse_args(&strings(&["294100"])).is_err());
        assert!(parse_args(&strings(&["rimworld", "11"])).is_err());
        assert!(parse_args(&strings(&["294100", "11", "../x"])).is_err());
    }

    #[test]
    fn other_arguments_start_the_app() {
        let args: Vec<OsString> = vec!["oxisort.exe".into(), "--other".into()];
        assert_eq!(run_if_requested(&args), None);
        assert_eq!(run_if_requested(&args[..1]), None);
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
    }
}
