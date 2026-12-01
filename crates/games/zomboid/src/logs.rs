//! Project Zomboid's log lines, checked against `~/Zomboid/console.txt`
//! from build 42.21.
//!
//! Each line starts with its level and subsystem, e.g.
//! `WARN : Lua          f:0 at Lua((MOD:Some Mod)).file.lua> require("x") failed`.
//! The patterns are tested against the app's log matcher in
//! `src-tauri/src/log_analysis_tests.rs`.

use oxisort_core::{KnownIssue, LogRules};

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
        // The level opens each line; `LOG  :` lines are info even when they say "error".
        error_level: Some(r"^ERROR\s*:"),
        warning_level: Some(r"^WARN\s*:"),
        mod_problems: &[
            r"\(MOD:[^)]+\)",
            r"^ERROR: Lua\b",
            r"Exception thrown java\.",
        ],
    }
}
