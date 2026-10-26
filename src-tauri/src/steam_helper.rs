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
//! - Arguments: `--steam-unsubscribe <app_id> <published_file_id>...`
//! - Stdout: one line of JSON, a [`Report`] tagged by `status`. Steamworks may
//!   log other lines before it, so read the last line.
//! - Exit code: 0 if every item was unsubscribed, 1 if some failed, 2 if Steam
//!   couldn't be used at all (or the arguments were wrong).

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::CommandError;

/// First argument, followed by the App ID and the published file ids to
/// unsubscribe from.
pub const FLAG: &str = "--steam-unsubscribe";

/// End-to-end tests point this at a stand-in that prints a canned report, so
/// they never talk to the real Steam. Unset in normal use.
const HELPER_VAR: &str = "OXISORT_STEAM_HELPER";

/// The helper's file name, without the platform's exe suffix.
const HELPER_NAME: &str = "oxisort-steam-helper";

/// An item Steam couldn't unsubscribe from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Failure {
    pub id: String,
    pub reason: String,
}

/// What the helper prints on stdout, as one line of JSON.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_helper_is_unavailable() {
        let exe = Path::new("no-such-folder").join("oxisort.exe");
        let missing = next_to(&exe);
        assert!(
            matches!(missing, Err(CommandError::Unavailable(detail)) if detail.contains(HELPER_NAME))
        );
    }

    #[test]
    fn reads_every_report_shape() {
        let done = r#"{"status":"done","unsubscribed":["11"],"failed":[{"id":"22","reason":"x"}]}"#;
        let expected = Report::Done {
            unsubscribed: vec!["11".into()],
            failed: vec![Failure {
                id: "22".into(),
                reason: "x".into(),
            }],
        };
        assert_eq!(serde_json::from_str::<Report>(done).ok(), Some(expected));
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
}
