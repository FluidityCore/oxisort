//! Agent tools over the game's log files: which there are, their entries with
//! filters, and a summary of the problems they show. Read-only.

use serde::Deserialize;
use serde_json::{Value, json};

use super::session::{decode, invalid};
use crate::commands::logs::log_dir;
use crate::error::CommandError;
use crate::log_analysis::{self, Entry, Kind, LogMod, Matcher};
use crate::logs;
use crate::state::AppState;

pub(super) const TOOLS: [&str; 3] = ["log_files", "log_read", "log_problems"];

#[derive(Deserialize, Default)]
#[serde(default)]
struct ReadArgs {
    file: Option<String>,
    kind: Option<String>,
    text: Option<String>,
    offset: usize,
    limit: Option<usize>,
}

pub(super) fn execute(
    state: &AppState,
    key: &str,
    name: &str,
    args: Value,
) -> Result<Value, CommandError> {
    let dir = log_dir(state, key)?;
    match name {
        "log_files" => Ok(json!({ "files": logs::list(&dir) })),
        "log_read" => read(state, key, &dir, decode(args)?),
        _ => problems(state, key, &dir, decode::<ReadArgs>(args)?.file),
    }
}

/// The log's entries, filtered and paginated; traces stay under their error.
fn read(
    state: &AppState,
    key: &str,
    dir: &logs::LogDir,
    args: ReadArgs,
) -> Result<Value, CommandError> {
    let kind = parse_kind(args.kind.as_deref())?;
    let (file, truncated, entries) = load(state, key, dir, args.file)?;
    let text = args.text.map(|text| text.to_lowercase());
    let shown: Vec<&Entry> = entries
        .iter()
        .filter(|entry| log_analysis::is_kind(entry, kind))
        .filter(|entry| text.as_ref().is_none_or(|text| matches_text(entry, text)))
        .collect();
    let total = shown.len();
    let limit = args.limit.unwrap_or(100).clamp(1, 500);
    let page: Vec<&Entry> = shown.into_iter().skip(args.offset).take(limit).collect();
    let next = args.offset.saturating_add(page.len());
    Ok(
        json!({ "file": file, "truncated": truncated, "entries": page, "total": total,
        "next_offset": (next < total).then_some(next) }),
    )
}

/// Counts by kind, the mods errors name and the errors and warnings grouped by message.
fn problems(
    state: &AppState,
    key: &str,
    dir: &logs::LogDir,
    file: Option<String>,
) -> Result<Value, CommandError> {
    let (file, truncated, entries) = load(state, key, dir, file)?;
    let mods: Vec<Value> = log_analysis::mods_with_errors(&entries)
        .into_iter()
        .map(|(id, errors)| json!({ "id": id, "errors": errors }))
        .collect();
    let problems = log_analysis::problems(&entries);
    Ok(
        json!({ "file": file, "truncated": truncated, "counts": log_analysis::counts(&entries),
        "mods_with_errors": mods, "problems": problems.iter().take(100).collect::<Vec<_>>(),
        "distinct_problems": problems.len() }),
    )
}

/// The named log (the newest when none is named), read and split into entries.
fn load(
    state: &AppState,
    key: &str,
    dir: &logs::LogDir,
    file: Option<String>,
) -> Result<(String, bool, Vec<Entry>), CommandError> {
    let name = match file {
        Some(name) => name,
        None => logs::list(dir)
            .into_iter()
            .next()
            .map(|found| found.name)
            .ok_or_else(|| invalid("the game has no log files yet"))?,
    };
    let content = logs::read(dir, &name)?;
    let adapter = state.adapter(key)?;
    let mods: Vec<LogMod> = state.with_game(key, |game| {
        game.mods
            .iter()
            .map(|found| LogMod {
                id: found.id.id.clone(),
                name: found.name.clone(),
                path: found.path.clone(),
            })
            .collect()
    })?;
    let matcher =
        Matcher::new(&adapter.log_rules(), &mods).with_mod_folders(adapter.log_mod_folders());
    let entries = log_analysis::entries(&content.text, content.first_line, &matcher);
    Ok((name, content.truncated, entries))
}

fn matches_text(entry: &Entry, text: &str) -> bool {
    std::iter::once(&entry.text)
        .chain(entry.trace.iter())
        .any(|line| line.to_lowercase().contains(text))
}

fn parse_kind(kind: Option<&str>) -> Result<Kind, CommandError> {
    Ok(match kind.unwrap_or("all") {
        "all" => Kind::All,
        "error" => Kind::Error,
        "warning" => Kind::Warning,
        "exception" => Kind::Exception,
        "key-conflict" => Kind::KeyConflict,
        "mod-problem" => Kind::ModProblem,
        other => return Err(invalid(format!("unknown kind: {other}"))),
    })
}
