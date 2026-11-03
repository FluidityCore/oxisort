//! Agent argument/result translation for the shared file search service.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::CommandError;
use crate::file_search::{self, Root, SearchHit, SearchOptions, SearchScope};
use crate::state::AppState;

#[derive(Deserialize)]
struct Arguments {
    #[serde(flatten)]
    options: SearchOptions,
    #[serde(default)]
    scope: Scope,
    #[serde(default)]
    offset: usize,
    limit: Option<usize>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Scope {
    #[default]
    All,
    Active,
    Inactive,
    Config,
}

pub(super) fn execute(
    state: &AppState,
    key: &str,
    active: &[String],
    args: Value,
) -> Result<Value, CommandError> {
    let args = arguments(args)?;
    let scope = resolve_scope(state, key, active, args.scope)?;
    let roots = file_search::resolve_roots(state, key, &scope)?;
    let layout = state.adapter(key)?.search_layout();
    let page = file_search::search_page(
        &roots,
        &args.options,
        &layout,
        args.offset,
        args.limit.unwrap_or(50).clamp(1, 200),
    )?;
    let hits = state.with_game(key, |game| {
        page.hits
            .iter()
            .map(|hit| {
                let name = hit.mod_id.as_ref().and_then(|id| {
                    game.mods
                        .iter()
                        .find(|found| found.id.id == *id)
                        .map(|found| found.name.as_str())
                });
                hit_value(hit, name, &roots)
            })
            .collect::<Vec<_>>()
    })?;
    Ok(json!({
        "game_id": key, "hits": hits, "total": page.summary.hits,
        "next_offset": page.next_offset, "truncated": page.summary.truncated,
        "result_limit": file_search::MAX_HITS, "files_searched": page.summary.files,
    }))
}

fn arguments(mut args: Value) -> Result<Arguments, CommandError> {
    for flag in [
        "regex",
        "case_sensitive",
        "data_files_only",
        "skip_translations",
        "skip_git",
        "skip_source",
        "skip_textures",
    ] {
        if args.get(flag).is_none() {
            args[flag] = json!(false);
        }
    }
    super::session::decode(args)
}

fn resolve_scope(
    state: &AppState,
    key: &str,
    active: &[String],
    scope: Scope,
) -> Result<SearchScope, CommandError> {
    if matches!(scope, Scope::Config) {
        return Ok(SearchScope::Config);
    }
    let mod_ids = state.with_game(key, |game| {
        game.mods
            .iter()
            .filter(|found| match scope {
                Scope::Active => active.contains(&found.id.id),
                Scope::Inactive => !active.contains(&found.id.id),
                _ => true,
            })
            .map(|found| found.id.id.clone())
            .collect()
    })?;
    Ok(SearchScope::Mods { mod_ids })
}

fn hit_value(hit: &SearchHit, name: Option<&str>, roots: &[Root]) -> Value {
    let path = roots
        .iter()
        .find(|root| root.mod_id == hit.mod_id)
        .map(|root| root.folder.join(&hit.file));
    json!({
        "mod_id": hit.mod_id, "mod_name": name, "file": hit.file, "path": path,
        "line": hit.line, "preview": hit.preview,
    })
}
