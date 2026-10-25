use std::collections::HashSet;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use oxisort_core::Mod;
use serde::Serialize;
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;
use crate::steam_helper::{self, Failure, Report};

/// Source label and `Mod.extra` key that Steam game adapters give Workshop mods.
const WORKSHOP_SOURCE: &str = "workshop";
const WORKSHOP_ID_KEY: &str = "workshop_id";

/// End-to-end tests point this at a stand-in that prints a canned report, so
/// they never talk to the real Steam. Unset in normal use.
const HELPER_VAR: &str = "OXISORT_STEAM_HELPER";
/// Longer than the helper's own wait for Steam, to cover starting Steamworks.
const HELPER_TIMEOUT: Duration = Duration::from_secs(30);
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// A Workshop mod that Steam couldn't unsubscribe from.
#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct UnsubscribeFailure {
    pub mod_id: String,
    pub reason: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct UnsubscribeResult {
    /// Ids of the mods Steam unsubscribed from; it removes their files itself.
    pub unsubscribed: Vec<String>,
    pub failed: Vec<UnsubscribeFailure>,
}

/// A scanned Workshop mod and its published file id.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WorkshopItem {
    mod_id: String,
    item_id: String,
}

/// Unsubscribes from scanned Workshop mods through Steam, in a helper process.
/// Nothing is sent to Steam if any id isn't scanned or isn't a Workshop mod.
#[tauri::command]
#[specta::specta]
pub async fn unsubscribe_mods(
    state: State<'_, AppState>,
    game_id: String,
    mod_ids: Vec<String>,
) -> Result<UnsubscribeResult, CommandError> {
    let app_id = state
        .adapter(&game_id)?
        .steam_app_id()
        .ok_or_else(|| CommandError::Unavailable(format!("{game_id} isn't on Steam")))?;
    let items = state.with_game(&game_id, |game| plan(&game.mods, &mod_ids))??;
    let args = helper_args(app_id, &items);
    let output = tauri::async_runtime::spawn_blocking(move || run_helper(&args))
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))??;
    outcome(&items, parse_report(&output)?)
}

/// The Workshop item of each mod (once each, the first copy scanned), or why
/// one of them can't be unsubscribed from.
fn plan(mods: &[Mod], ids: &[String]) -> Result<Vec<WorkshopItem>, CommandError> {
    let mut seen = HashSet::new();
    ids.iter()
        .filter(|id| seen.insert(id.as_str()))
        .map(|id| {
            let found = mods
                .iter()
                .find(|found| found.id.id == *id)
                .ok_or_else(|| CommandError::UnknownMod(id.clone()))?;
            workshop_item(found)
                .ok_or_else(|| CommandError::Unavailable(format!("{id} isn't a Workshop mod")))
        })
        .collect()
}

fn workshop_item(found: &Mod) -> Option<WorkshopItem> {
    if found.source != WORKSHOP_SOURCE {
        return None;
    }
    let item_id = found.extra.get(WORKSHOP_ID_KEY)?.as_str()?;
    item_id.parse::<u64>().ok()?;
    Some(WorkshopItem {
        mod_id: found.id.id.clone(),
        item_id: item_id.to_string(),
    })
}

/// Arguments that start the helper for `items`.
fn helper_args(app_id: u32, items: &[WorkshopItem]) -> Vec<String> {
    let ids = items.iter().map(|item| item.item_id.clone());
    [steam_helper::FLAG.to_string(), app_id.to_string()]
        .into_iter()
        .chain(ids)
        .collect()
}

/// The stand-in from [`HELPER_VAR`] if set, otherwise this same exe.
fn helper_program() -> Result<PathBuf, CommandError> {
    match std::env::var_os(HELPER_VAR) {
        Some(program) if !program.is_empty() => Ok(program.into()),
        _ => std::env::current_exe().map_err(|error| CommandError::Internal(error.to_string())),
    }
}

/// Runs the helper and returns what it printed, killing it if it takes too long.
fn run_helper(args: &[String]) -> Result<String, CommandError> {
    let program = helper_program()?;
    let mut command = Command::new(&program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_console(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| CommandError::Internal(format!("{}: {error}", program.display())))?;
    let stdout = child.stdout.take();
    let reader = thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut stdout) = stdout {
            // A partial read leaves no report, which `parse_report` rejects.
            let _ = stdout.read_to_string(&mut text);
        }
        text
    });
    wait_or_kill(&mut child)?;
    reader
        .join()
        .map_err(|_| CommandError::Internal("couldn't read the Steam helper's output".into()))
}

/// Debug builds are console programs; don't flash a console window.
#[cfg(windows)]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_command: &mut Command) {}

fn wait_or_kill(child: &mut Child) -> Result<(), CommandError> {
    let deadline = Instant::now() + HELPER_TIMEOUT;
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

/// What happened to each planned mod, or why Steam couldn't be used at all.
fn outcome(items: &[WorkshopItem], report: Report) -> Result<UnsubscribeResult, CommandError> {
    match report {
        Report::Done {
            unsubscribed,
            failed,
        } => Ok(per_mod(items, &unsubscribed, &failed)),
        Report::SteamNotRunning { .. } => Err(CommandError::Unavailable(
            "Steam isn't running. Start Steam and try again.".into(),
        )),
        Report::Failed { message } => Err(CommandError::Unavailable(format!(
            "Steam couldn't be used: {message}"
        ))),
    }
}

/// The helper's per-item results, by mod id. Items it left out failed.
fn per_mod(
    items: &[WorkshopItem],
    unsubscribed: &[String],
    failed: &[Failure],
) -> UnsubscribeResult {
    let mut result = UnsubscribeResult {
        unsubscribed: Vec::new(),
        failed: Vec::new(),
    };
    for item in items {
        let failure = failed.iter().find(|failure| failure.id == item.item_id);
        if failure.is_none() && unsubscribed.contains(&item.item_id) {
            result.unsubscribed.push(item.mod_id.clone());
            continue;
        }
        let reason = failure.map_or("Steam didn't report on it", |found| &found.reason);
        result.failed.push(UnsubscribeFailure {
            mod_id: item.mod_id.clone(),
            reason: reason.to_string(),
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use oxisort_core::{GameId, ModId};

    use super::*;

    fn installed(id: &str, source: &str, item_id: Option<&str>) -> Mod {
        Mod {
            id: ModId::new(GameId::new("testgame"), id),
            name: id.into(),
            version: None,
            description: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: PathBuf::from("mods").join(source).join(id),
            source: source.into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::json!({ "workshop_id": item_id }),
        }
    }

    fn item(mod_id: &str, item_id: &str) -> WorkshopItem {
        WorkshopItem {
            mod_id: mod_id.into(),
            item_id: item_id.into(),
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn plans_the_items_of_workshop_mods_once_each() {
        let mods = [
            installed("a", "workshop", Some("11")),
            installed("b", "workshop", Some("22")),
        ];
        let planned = plan(&mods, &ids(&["b", "a", "b"]));
        assert_eq!(planned.ok(), Some(vec![item("b", "22"), item("a", "11")]));
    }

    #[test]
    fn refuses_mods_that_are_not_from_the_workshop() {
        let mods = [
            installed("shared", "workshop", Some("11")),
            installed("mine", "local", Some("22")),
            installed("core", "official", None),
            installed("odd", "workshop", Some("not-a-number")),
            installed("bare", "workshop", None),
        ];
        for refused in ["mine", "core", "odd", "bare"] {
            let planned = plan(&mods, &ids(&["shared", refused]));
            assert!(matches!(planned, Err(CommandError::Unavailable(_))));
        }
    }

    #[test]
    fn refuses_mods_that_were_not_scanned() {
        let mods = [installed("a", "workshop", Some("11"))];
        let refused = plan(&mods, &ids(&["a", "ghost"]));
        assert!(matches!(refused, Err(CommandError::UnknownMod(id)) if id == "ghost"));
    }

    #[test]
    fn helper_args_name_the_app_and_items() {
        let args = helper_args(294100, &[item("a", "11"), item("b", "22")]);
        assert_eq!(args, ids(&["--steam-unsubscribe", "294100", "11", "22"]));
    }

    #[test]
    fn parses_the_last_line_of_the_output() {
        let output = "Setting breakpad minidump AppID = 294100\n\
            {\"status\":\"done\",\"unsubscribed\":[\"11\"],\"failed\":[]}\n\n";
        let expected = Report::Done {
            unsubscribed: ids(&["11"]),
            failed: Vec::new(),
        };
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
    fn maps_items_back_to_their_mods() {
        let items = [item("a", "11"), item("b", "22"), item("c", "33")];
        let report = Report::Done {
            unsubscribed: ids(&["11"]),
            failed: vec![Failure {
                id: "22".into(),
                reason: "Access denied".into(),
            }],
        };
        let result = outcome(&items, report).ok();
        let failure = |mod_id: &str, reason: &str| UnsubscribeFailure {
            mod_id: mod_id.into(),
            reason: reason.into(),
        };
        let expected = UnsubscribeResult {
            unsubscribed: ids(&["a"]),
            failed: vec![
                failure("b", "Access denied"),
                failure("c", "Steam didn't report on it"),
            ],
        };
        assert_eq!(result, Some(expected));
    }

    #[test]
    fn steam_not_running_is_unavailable() {
        let items = [item("a", "11")];
        let message = String::from("no client");
        let refused = outcome(&items, Report::SteamNotRunning { message });
        assert!(
            matches!(refused, Err(CommandError::Unavailable(detail)) if detail.contains("isn't running"))
        );
        let message = String::from("broken");
        let refused = outcome(&items, Report::Failed { message });
        assert!(
            matches!(refused, Err(CommandError::Unavailable(detail)) if detail.contains("broken"))
        );
    }
}
