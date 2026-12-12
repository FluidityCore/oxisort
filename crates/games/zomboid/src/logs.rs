//! Project Zomboid's log files and lines, checked against `~/Zomboid/console.txt`
//! from build 42.21 and `~/Zomboid/Logs` from 42.22.
//!
//! Each line starts with its level and subsystem, e.g.
//! `WARN : Lua          f:0 at Lua((MOD:Some Mod)).file.lua> require("x") failed`;
//! in the `Logs` copies, after its time: `[18-11-26 09:20:03.000] ERROR: …`.
//! The patterns are tested against the app's log matcher in
//! `src-tauri/src/log_analysis_tests.rs`.

use std::path::Path;

use oxisort_core::{ArchivedLogs, KnownIssue, LogRules};

/// Logs beside other text files (`version.txt`, mods' `viewpoint-*.txt`) in
/// `~/Zomboid`: `console.txt`, `coop-console.txt` of a hosted game, and the
/// `.log` files some mods write there.
pub(crate) const LOG_NAMES: &str = r"console\.txt$|\.log$";

/// Each launch moves the last session's files from `Logs` into a folder
/// `Logs/logs_<date>[_<HH-MM>]/`: its `<date>_<HH-MM>_DebugLog.txt`
/// (`_DebugLog-server.txt` when it hosted a game) beside chat, connection
/// and other server logs. The files directly in `Logs` are the running or
/// last session's, the same lines as `console.txt`, so they are left out.
pub(crate) fn archived_logs(user_dir: &Path) -> ArchivedLogs {
    ArchivedLogs {
        dir: user_dir.join("Logs"),
        depth: 2,
        names: r"_DebugLog.*\.txt$",
    }
}

pub(crate) fn log_rules() -> LogRules {
    LogRules {
        known_issues: &[
            KnownIssue {
                id: "lua_require_failed",
                pattern: r#"require\(".+"\) failed"#,
            },
            KnownIssue {
                id: "missing_script",
                pattern: r#"(no such function "|(template|part) ".+" not found)"#,
            },
        ],
        key_conflicts: &[],
        // The level opens each line, after the time in `Logs`; `LOG  :` lines
        // are info even when they say "error".
        error_level: Some(r"^(?:\[[-\d :.]+\]\s*)?ERROR\s*:"),
        warning_level: Some(r"^(?:\[[-\d :.]+\]\s*)?WARN\s*:"),
        mod_problems: &[
            r"\(MOD:[^)]+\)",
            r"^(?:\[[-\d :.]+\]\s*)?ERROR: Lua\b",
            r"Exception thrown java\.",
        ],
    }
}
