//! The portal session the game saves when the user logs in, read only in
//! memory to download with the user's own account.

use std::fmt;
use std::fs;
use std::path::Path;

use serde_json::Value;

/// `<write data>/player-data.json`.
pub const PLAYER_DATA: &str = "player-data.json";

/// The user's portal login. Never serialized, logged or shown: its `Debug`
/// hides both fields.
#[derive(Clone, PartialEq, Eq)]
pub struct Session {
    pub username: String,
    pub token: String,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Session { .. }")
    }
}

/// The session in `<write_data>/player-data.json` (keys `service-username`
/// and `service-token`), or `None` when the file, either key or its value is
/// missing, or the file can't be read.
pub fn read_session(write_data: &Path) -> Option<Session> {
    let text = fs::read_to_string(write_data.join(PLAYER_DATA)).ok()?;
    let data: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let field = |key: &str| {
        data[key]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(String::from)
    };
    Some(Session {
        username: field("service-username")?,
        token: field("service-token")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn reads_a_saved_session() {
        let tmp = TempDir::new("factorio-session");
        tmp.write(
            PLAYER_DATA,
            r#"{"service-username":"tester","service-token":"t0k3n","other":1}"#,
        );
        let session = read_session(tmp.path()).expect("a session");
        assert_eq!(session.username, "tester");
        assert_eq!(session.token, "t0k3n");
        assert!(!format!("{session:?}").contains("t0k3n"));
    }

    #[test]
    fn no_file_means_no_session() {
        let tmp = TempDir::new("factorio-session-missing");
        assert_eq!(read_session(tmp.path()), None);
    }

    #[test]
    fn empty_or_logged_out_files_mean_no_session() {
        let tmp = TempDir::new("factorio-session-empty");
        for text in [
            "",
            "{}",
            r#"{"service-username":"tester"}"#,
            r#"{"service-username":"tester","service-token":""}"#,
        ] {
            tmp.write(PLAYER_DATA, text);
            assert_eq!(read_session(tmp.path()), None, "{text}");
        }
    }
}
