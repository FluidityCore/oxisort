//! The SteamCMD script to run, and what its output says about each item.

use std::collections::HashSet;
use std::path::Path;

use crate::error::CommandError;

/// Items per SteamCMD run: more can overflow its profiler's thread list.
pub const BATCH_SIZE: usize = 25;

/// What SteamCMD said happened to an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Downloaded,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemReport {
    pub id: String,
    pub outcome: Outcome,
}

/// The ids to download, once each, or why they can't be. Ids end up in a
/// script, so only plain numbers (what Steam uses) are accepted.
pub fn clean_ids(ids: &[String]) -> Result<Vec<String>, CommandError> {
    let mut seen = HashSet::new();
    let mut clean = Vec::with_capacity(ids.len());
    for id in ids {
        let id = id.trim();
        if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(CommandError::Unavailable(format!(
                "{id:?} isn't a Workshop id"
            )));
        }
        if seen.insert(id) {
            clean.push(id.to_string());
        }
    }
    Ok(clean)
}

/// A SteamCMD script that downloads `ids` of `app_id` into `download_dir`.
pub fn build_script(
    download_dir: &Path,
    app_id: u32,
    ids: &[String],
    validate: bool,
) -> Result<String, CommandError> {
    let dir = download_dir.to_string_lossy();
    if dir.contains(['"', '\n', '\r']) {
        return Err(CommandError::Unavailable(format!(
            "SteamCMD can't use the folder {dir}: its name has quotes or line breaks"
        )));
    }
    let suffix = if validate { " validate" } else { "" };
    let mut lines = vec![
        format!("force_install_dir \"{dir}\""),
        "login anonymous".into(),
    ];
    lines.extend(
        ids.iter()
            .map(|id| format!("workshop_download_item {app_id} {id}{suffix}")),
    );
    lines.push("quit".into());
    Ok(lines.join("\n") + "\n")
}

/// What `line` of SteamCMD's output says about an item, if it does:
/// `Success. Downloaded item 123 to "…" (4096 bytes)`,
/// `ERROR! Download item 123 failed (Failure).` or
/// `ERROR! Timeout downloading item 123.`
pub fn parse_line(line: &str) -> Option<ItemReport> {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix("Success. Downloaded item ") {
        return Some(report(rest, Outcome::Downloaded));
    }
    if let Some(rest) = line.strip_prefix("ERROR! Download item ") {
        let reason = rest
            .split_once('(')
            .and_then(|(_, after)| after.split_once(')'))
            .map_or("Failure", |(reason, _)| reason);
        return Some(report(rest, Outcome::Failed(reason.to_string())));
    }
    let rest = line.strip_prefix("ERROR! Timeout downloading item ")?;
    Some(report(rest, Outcome::Failed("Timeout".into())))
}

fn report(rest: &str, outcome: Outcome) -> ItemReport {
    let id = rest.split(|c: char| !c.is_ascii_digit()).next();
    ItemReport {
        id: id.unwrap_or_default().to_string(),
        outcome,
    }
}

/// Cuts a program's raw output into lines. SteamCMD redraws its progress with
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn the_script_logs_in_anonymously_and_downloads_each_item() {
        let dir = PathBuf::from("steam");
        let script = build_script(&dir, 294100, &ids(&["11", "22"]), false).ok();
        let expected = "force_install_dir \"steam\"\nlogin anonymous\n\
            workshop_download_item 294100 11\nworkshop_download_item 294100 22\nquit\n";
        assert_eq!(script.as_deref(), Some(expected));
    }

    #[test]
    fn validate_is_added_to_every_download() {
        let script = build_script(Path::new("steam"), 5, &ids(&["11"]), true).ok();
        let line = script.as_deref().unwrap_or_default();
        assert!(line.contains("workshop_download_item 5 11 validate\n"));
    }

    #[test]
    fn a_folder_that_could_break_the_script_is_refused() {
        for dir in ["a\"b", "a\nb"] {
            let refused = build_script(Path::new(dir), 5, &ids(&["11"]), false);
            assert!(matches!(refused, Err(CommandError::Unavailable(_))));
        }
    }

    #[test]
    fn ids_are_numbers_and_listed_once() {
        assert_eq!(
            clean_ids(&ids(&["11", " 22 ", "11"])).ok(),
            Some(ids(&["11", "22"]))
        );
        for bad in ["", "abc", "12 quit", "1\nquit", "-1"] {
            assert!(clean_ids(&ids(&["11", bad])).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn reads_what_steamcmd_says_about_an_item() {
        let ok = r#"Success. Downloaded item 123 to "C:\steam\content\123" (4096 bytes)"#;
        let expected = ItemReport {
            id: "123".into(),
            outcome: Outcome::Downloaded,
        };
        assert_eq!(parse_line(ok), Some(expected));
        let failed = parse_line("ERROR! Download item 456 failed (Access Denied).");
        assert_eq!(
            failed,
            Some(ItemReport {
                id: "456".into(),
                outcome: Outcome::Failed("Access Denied".into()),
            })
        );
        let timeout = parse_line("ERROR! Timeout downloading item 789.");
        assert_eq!(
            timeout,
            Some(ItemReport {
                id: "789".into(),
                outcome: Outcome::Failed("Timeout".into()),
            })
        );
    }

    #[test]
    fn other_output_says_nothing_about_items() {
        for line in ["", "Loading Steam API...OK", "Logging in user 'anonymous'"] {
            assert_eq!(parse_line(line), None);
        }
    }

    #[test]
    fn splits_on_carriage_returns_and_keeps_partial_lines() {
        let mut splitter = LineSplitter::default();
        let first = splitter.push(b"progress 1\rprogress 2\r\nSucc");
        assert_eq!(first, ids(&["progress 1", "progress 2"]));
        assert_eq!(splitter.push(b"ess.\n"), ids(&["Success."]));
        assert_eq!(splitter.push(b"no line break"), Vec::<String>::new());
        assert_eq!(splitter.finish().as_deref(), Some("no line break"));
        assert_eq!(splitter.finish(), None);
    }
}
