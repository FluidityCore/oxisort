//! A game log read the way the Log tab reads it, for the CLI: each line's
//! kind, errors with their stack traces, the mods each entry names, and the
//! errors grouped by message. Mirrors `ui/src/lib/logLines.ts`, `logEntries.ts`
//! and `logAttribution.ts`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use oxisort_core::LogRules;
use regex::{Regex, RegexBuilder};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    Error,
    Warning,
    Info,
}

/// What a filter can single out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    All,
    Error,
    Warning,
    Exception,
    KeyConflict,
    ModProblem,
}

/// One entry: a line, and for an error the trace lines under it.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    /// 1-based line number in the file.
    pub line: u64,
    pub text: String,
    pub level: Level,
    pub exception: bool,
    pub key_conflict: bool,
    pub mod_problem: bool,
    /// Ids of the game's known problems the entry matches (e.g. `patch_failed`).
    pub known_issues: Vec<String>,
    /// Ids of the installed mods it names, or `label:<text>` for a `[Label]` that isn't one.
    pub mods: Vec<String>,
    pub trace: Vec<String>,
}

/// A message that repeats, with where it appears.
#[derive(Debug, Clone, Serialize)]
pub struct Problem {
    pub text: String,
    pub level: Level,
    pub count: usize,
    pub lines: Vec<u64>,
    pub known_issues: Vec<String>,
    pub mods: Vec<String>,
    pub trace: Vec<String>,
}

/// A mod a log entry can name: by id, by name, by name without spaces, or
/// by its folder (an empty path names nothing).
pub struct LogMod {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
}

/// The game's patterns, compiled once.
pub struct Matcher {
    key_conflicts: Vec<Regex>,
    mod_problems: Vec<Regex>,
    known_issues: Vec<(String, Regex)>,
    error_level: Option<Regex>,
    warning_level: Option<Regex>,
    aliases: Vec<(String, String)>,
    /// Each mod's folder as [`folder_key`] writes it, and its id.
    folders: Vec<(String, String)>,
    /// The game's patterns for paths that end a mod's folder (`folder` group).
    mod_folders: Vec<Regex>,
}

const TRACE: &str = r"^(?:\s+at\s|\s*UnityEngine\.StackTraceUtility\b|\s*[\w.]+\.Log(?:\w*)?:|\s*[\w.+`<>]+[:.][\w`<>]+\s*\(|\s*(?:--->|--- End of))";
/// Trace lines kept per entry, so one huge trace doesn't fill an agent's context.
const TRACE_LIMIT: usize = 20;

fn insensitive(pattern: &str) -> Option<Regex> {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .ok()
}

impl Matcher {
    pub fn new(rules: &LogRules, mods: &[LogMod]) -> Self {
        let compile = |patterns: &[&str]| patterns.iter().filter_map(|p| insensitive(p)).collect();
        let mut aliases: Vec<(String, String)> = mods
            .iter()
            .flat_map(|found| {
                let names = [
                    found.id.clone(),
                    found.name.clone(),
                    found.name.replace(' ', ""),
                ];
                names.map(|alias| (alias.to_lowercase(), found.id.clone()))
            })
            .filter(|(alias, _)| alias.len() > 2)
            .collect();
        aliases.sort();
        aliases.dedup();
        Self {
            key_conflicts: compile(rules.key_conflicts),
            mod_problems: compile(rules.mod_problems),
            known_issues: rules
                .known_issues
                .iter()
                .filter_map(|issue| {
                    insensitive(issue.pattern).map(|regex| (issue.id.to_string(), regex))
                })
                .collect(),
            error_level: rules.error_level.and_then(insensitive),
            warning_level: rules.warning_level.and_then(insensitive),
            aliases,
            folders: mods
                .iter()
                .map(|found| (folder_key(&found.path.to_string_lossy()), found.id.clone()))
                .filter(|(folder, _)| !folder.is_empty())
                .collect(),
            mod_folders: Vec::new(),
        }
    }

    /// Also names the mod whose folder ends with the `folder` group of one of
    /// `patterns`, the game's [`oxisort_core::GameAdapter::log_mod_folders`].
    pub fn with_mod_folders(mut self, patterns: &[&str]) -> Self {
        self.mod_folders = patterns.iter().filter_map(|p| insensitive(p)).collect();
        self
    }

    /// The installed mod whose id, name or name without spaces is `label`.
    pub fn mod_for(&self, label: &str) -> Option<&str> {
        let label = label.to_lowercase();
        self.aliases
            .iter()
            .find(|(alias, _)| *alias == label)
            .map(|(_, id)| id.as_str())
    }
}

/// The log's entries; `first_line` numbers the text's first line.
pub fn entries(text: &str, first_line: u64, matcher: &Matcher) -> Vec<Entry> {
    let trace = Regex::new(TRACE).ok();
    let mut entries: Vec<Entry> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = first_line + index as u64;
        let is_trace = trace.as_ref().is_some_and(|trace| trace.is_match(line));
        match entries.last_mut() {
            Some(previous) if previous.level == Level::Error && is_trace => {
                if previous.trace.len() < TRACE_LIMIT {
                    previous.trace.push(line.to_string());
                }
                merge(previous, line, matcher);
            }
            _ if line.trim().is_empty() => {}
            _ => entries.push(classify(number, line, matcher)),
        }
    }
    for entry in &mut entries {
        entry.mods = mods_named(entry, matcher);
    }
    entries
}

fn classify(line: u64, text: &str, matcher: &Matcher) -> Entry {
    let lower = text.to_lowercase();
    let level = level_of(text, &lower, matcher);
    let mut entry = Entry {
        line,
        text: text.to_string(),
        level,
        exception: lower.contains("exception"),
        key_conflict: false,
        mod_problem: false,
        known_issues: Vec::new(),
        mods: Vec::new(),
        trace: Vec::new(),
    };
    merge(&mut entry, text, matcher);
    entry
}

/// The game's own level patterns when it has them, else the generic words.
fn level_of(text: &str, lower: &str, matcher: &Matcher) -> Level {
    let error = match &matcher.error_level {
        Some(regex) => regex.is_match(text),
        None => lower.contains("exception") || lower.contains("error"),
    };
    let warning = match &matcher.warning_level {
        Some(regex) => regex.is_match(text),
        None => lower.contains("warning"),
    };
    if error {
        Level::Error
    } else if warning {
        Level::Warning
    } else {
        Level::Info
    }
}

/// Adds what one of the entry's lines says to the entry.
fn merge(entry: &mut Entry, text: &str, matcher: &Matcher) {
    entry.key_conflict |= matcher
        .key_conflicts
        .iter()
        .any(|regex| regex.is_match(text));
    entry.mod_problem |= matcher
        .mod_problems
        .iter()
        .any(|regex| regex.is_match(text));
    for (id, regex) in &matcher.known_issues {
        if regex.is_match(text) && !entry.known_issues.contains(id) {
            entry.known_issues.push(id.clone());
        }
    }
}

/// Installed mods the entry names as whole words, and the `[Label]` it starts with.
fn mods_named(entry: &Entry, matcher: &Matcher) -> Vec<String> {
    let lower = std::iter::once(entry.text.as_str())
        .chain(entry.trace.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("\n")
        .to_lowercase();
    let mut found = named_by_alias(&lower, &matcher.aliases);
    let paths = folder_key(&lower);
    let tails = relative_folders(&paths, matcher);
    for (folder, id) in &matcher.folders {
        let named = contains_word(&paths, folder)
            || tails.iter().any(|tail| ends_with_folder(folder, tail));
        if !found.contains(id) && named {
            found.push(id.clone());
        }
    }
    if let Some(label) = label_of(&entry.text) {
        let id = matcher
            .mod_for(label)
            .map_or_else(|| format!("label:{}", label.to_lowercase()), str::to_string);
        if !found.contains(&id) {
            found.push(id);
        }
    }
    found
}

/// `text` with `/` for `\`, lowercase and without a final `/`, so a folder
/// matches however the log writes it.
fn folder_key(text: &str) -> String {
    text.replace('\\', "/").trim_end_matches('/').to_lowercase()
}

/// The ends of mod folders that the game's [`Matcher::with_mod_folders`]
/// patterns find in `paths`, e.g. `modules/test` in `../../modules/test/bin`.
fn relative_folders(paths: &str, matcher: &Matcher) -> Vec<String> {
    matcher
        .mod_folders
        .iter()
        .flat_map(|regex| regex.captures_iter(paths))
        .filter_map(|found| Some(folder_key(found.name("folder")?.as_str())))
        .collect()
}

/// Whether `folder` is `tail` or ends with `/` and `tail`.
fn ends_with_folder(folder: &str, tail: &str) -> bool {
    folder
        .strip_suffix(tail)
        .is_some_and(|start| start.is_empty() || start.ends_with('/'))
}

fn contains_word(text: &str, word: &str) -> bool {
    words_at(text, word).next().is_some()
}

/// Where `word` starts in `text` with no letter, digit or `_` around it.
fn words_at<'a>(text: &'a str, word: &'a str) -> impl Iterator<Item = usize> + 'a {
    let boundary = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
    text.match_indices(word)
        .map(|(at, _)| at)
        .filter(move |&at| {
            boundary(text[..at].chars().next_back())
                && boundary(text[at + word.len()..].chars().next())
        })
}

/// Ids of the `aliases` that `lower` names, leaving out a name found only
/// inside a longer one: `test viewpoint` in `test viewpoint: visible construction`.
fn named_by_alias(lower: &str, aliases: &[(String, String)]) -> Vec<String> {
    let spans: Vec<(usize, usize, &String)> = aliases
        .iter()
        .flat_map(|(alias, id)| words_at(lower, alias).map(move |at| (at, at + alias.len(), id)))
        .collect();
    let inside_longer = |&(start, end, _): &(usize, usize, &String)| {
        spans
            .iter()
            .any(|&(from, to, _)| from <= start && end <= to && to - from > end - start)
    };
    let mut found: Vec<String> = Vec::new();
    for (_, _, id) in spans.iter().filter(|span| !inside_longer(span)) {
        if !found.contains(id) {
            found.push((*id).clone());
        }
    }
    found
}

/// The `[Label]` a line starts with (after an optional `[time]`), unless it's a time or address.
fn label_of(text: &str) -> Option<&str> {
    let label = Regex::new(r"^(?:\[\d{1,2}:\d{2}:\d{2}(?:[.,]\d+)?\]\s*)?\[([^\]]+)\]").ok()?;
    let found = label.captures(text)?.get(1)?.as_str();
    let noise = Regex::new(r"(?i)^(?:\d{1,2}:\d{2}:\d{2}(?:[.,]\d+)?|0x[\da-f]+)$").ok()?;
    (!noise.is_match(found)).then_some(found)
}

/// Whether the entry is of `kind`.
pub fn is_kind(entry: &Entry, kind: Kind) -> bool {
    match kind {
        Kind::All => true,
        Kind::Error => entry.level == Level::Error,
        Kind::Warning => entry.level == Level::Warning,
        Kind::Exception => entry.exception,
        Kind::KeyConflict => entry.key_conflict,
        Kind::ModProblem => entry.mod_problem,
    }
}

/// An error, a warning, or a line the game's rules know as a problem whatever its wording.
fn is_problem(entry: &Entry) -> bool {
    entry.level != Level::Info || !entry.known_issues.is_empty() || entry.mod_problem
}

/// Problems grouped by their text with clocks and addresses blanked: errors first, then by count.
pub fn problems(entries: &[Entry]) -> Vec<Problem> {
    let mut groups: BTreeMap<String, Problem> = BTreeMap::new();
    for entry in entries.iter().filter(|entry| is_problem(entry)) {
        let problem = groups
            .entry(normalize(&entry.text))
            .or_insert_with(|| Problem {
                text: entry.text.clone(),
                level: entry.level,
                count: 0,
                lines: Vec::new(),
                known_issues: entry.known_issues.clone(),
                mods: entry.mods.clone(),
                trace: entry.trace.clone(),
            });
        problem.count += 1;
        problem.lines.push(entry.line);
    }
    let mut problems: Vec<Problem> = groups.into_values().collect();
    problems.sort_by(|a, b| {
        (
            a.level != Level::Error,
            std::cmp::Reverse(a.count),
            a.lines[0],
        )
            .cmp(&(
                b.level != Level::Error,
                std::cmp::Reverse(b.count),
                b.lines[0],
            ))
    });
    problems
}

/// How many entries of each kind the log has.
pub fn counts(entries: &[Entry]) -> BTreeMap<&'static str, usize> {
    let kinds = [
        ("error", Kind::Error),
        ("warning", Kind::Warning),
        ("exception", Kind::Exception),
        ("keyConflict", Kind::KeyConflict),
        ("modProblem", Kind::ModProblem),
    ];
    kinds
        .into_iter()
        .map(|(name, kind)| {
            (
                name,
                entries.iter().filter(|entry| is_kind(entry, kind)).count(),
            )
        })
        .collect()
}

/// Mods named by errors, with how many errors name each, most first.
pub fn mods_with_errors(entries: &[Entry]) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for entry in entries.iter().filter(|entry| entry.level == Level::Error) {
        for id in &entry.mods {
            *counts.entry(id.clone()).or_default() += 1;
        }
    }
    let mut mods: Vec<(String, usize)> = counts.into_iter().collect();
    mods.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    mods
}

/// Text with clocks, tick counts and addresses blanked, so repeats of one message group together.
fn normalize(text: &str) -> String {
    let rules = [
        (r"\[?\b\d{1,2}:\d{2}:\d{2}(?:[.,]\d+)?\]?", "<time>"),
        (r"(?i)\b((?:game\s+)?ticks?\s*[:=#]?\s*)\d+\b", "${1}<tick>"),
        (
            r"(?i)\[0x[\da-f]+\]|\b0x[\da-f]+\b|<(?:0x)?[\da-f]{6,}>",
            "<hash>",
        ),
    ];
    rules
        .iter()
        .fold(text.to_string(), |text, (pattern, with)| {
            match Regex::new(pattern) {
                Ok(regex) => regex.replace_all(&text, *with).into_owned(),
                Err(_) => text,
            }
        })
        .trim()
        .to_string()
}

#[cfg(test)]
#[path = "log_analysis_tests.rs"]
mod tests;
