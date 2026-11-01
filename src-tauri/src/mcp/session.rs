use std::collections::{HashMap, HashSet};

use oxisort_core::GamePaths;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::commands::mods;
use crate::error::CommandError;
use crate::list_notes;
use crate::mod_exchange;
use crate::settings;
use crate::state::{AppState, LoadedGame};

pub(super) struct Session {
    pub state: AppState,
    drafts: HashMap<String, Draft>,
}

struct Draft {
    baseline: Option<Vec<String>>,
    active: Vec<String>,
    paths: GamePaths,
}

#[derive(Deserialize)]
struct Target {
    game_id: String,
    #[serde(default)]
    refresh: bool,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Filter {
    text: Option<String>,
    tag: Option<String>,
    active: Option<bool>,
    offset: usize,
    limit: Option<usize>,
}

impl Session {
    pub fn new(state: AppState) -> Self {
        Self {
            state,
            drafts: HashMap::new(),
        }
    }

    pub fn execute(&mut self, name: &str, args: Value) -> Result<Value, CommandError> {
        let target: Target = decode(args.clone())?;
        let key = &target.game_id;
        self.prepare(key, name == "list_mods" && target.refresh)?;
        match name {
            "list_mods" => self.list(key, decode(args)?),
            "get_mod" => self.get(key, &decode::<Id>(args)?.id),
            "search_files" => {
                super::search::execute(&self.state, key, &self.drafts[key].active, args)
            }
            "set_mod_note" => super::notes::set(&self.state, key, args),
            "bulk_tag" => super::notes::bulk(&self.state, key, args),
            "set_active" => self.set_active(key, decode(args)?),
            "reorder" => self.reorder(key, decode::<Ids>(args)?.ids),
            "sort" => self.sort(key),
            "validate" => Ok(json!({ "issues": mods::validate_order(
                &self.state,
                key,
                &self.drafts[key].active,
            )? })),
            "save" => self.save(key),
            name if super::patches::TOOLS.contains(&name) => {
                super::patches::execute(&self.state, key, name, args)
            }
            _ => Err(invalid(format!("unknown tool: {name}"))),
        }
    }

    fn prepare(&mut self, key: &str, refresh: bool) -> Result<(), CommandError> {
        let adapter = self.state.adapter(key)?;
        let configured = settings::load(&self.state.config_dir, key);
        let paths = settings::resolve_paths(adapter.as_ref(), &configured)?;
        let keep = !refresh
            && self.drafts.get(key).is_some_and(|draft| {
                draft.active.as_slice() != draft.baseline.as_deref().unwrap_or_default()
            });
        if keep && self.drafts[key].paths != paths {
            return Err(conflict());
        }
        let (scan, rules) = mods::load(adapter.as_ref(), &configured, &self.state.config_dir, key)?;
        // An unreadable active list must fail, rather than become an empty baseline.
        let baseline =
            crate::active_list::load(&self.state.config_dir, key, adapter.as_ref(), &scan.paths)?;
        if !keep {
            self.drafts.insert(
                key.into(),
                Draft {
                    active: baseline.clone().unwrap_or_default(),
                    baseline,
                    paths: scan.paths.clone(),
                },
            );
        }
        self.store_scan(key, scan, rules)
    }

    fn store_scan(
        &self,
        key: &str,
        scan: mods::ScanResult,
        rules: Option<oxisort_core::RuleSet>,
    ) -> Result<(), CommandError> {
        self.state.store(
            key,
            LoadedGame {
                paths: scan.paths,
                mods: scan.report.mods,
                version: scan.game_version,
                rules,
            },
        )
    }

    fn list(&self, key: &str, filter: Filter) -> Result<Value, CommandError> {
        let notes = list_notes::load(&self.state.config_dir, key);
        let mut context = self.state.with_game(key, |game| {
            mod_exchange::context(key, &game.mods, &self.drafts[key].active, &notes)
        })?;
        context.mods.retain(|found| matches_filter(found, &filter));
        let total = context.mods.len();
        let limit = filter.limit.unwrap_or(50).clamp(1, 200);
        context.mods = context
            .mods
            .into_iter()
            .skip(filter.offset)
            .take(limit)
            .collect();
        let next = filter.offset.saturating_add(context.mods.len());
        let mods = self.state.with_game(key, |game| {
            context
                .mods
                .iter()
                .map(|found| context_mod(found, game))
                .collect::<Vec<_>>()
        })?;
        Ok(json!({ "game_id": key, "mods": mods, "total": total,
            "next_offset": (next < total).then_some(next), "instructions": context.instructions }))
    }

    fn get(&self, key: &str, id: &str) -> Result<Value, CommandError> {
        self.require_ids(key, &[id.to_string()])?;
        let notes = list_notes::load(&self.state.config_dir, key);
        self.state.with_game(key, |game| {
            let context = mod_exchange::context(
                key,
                &game.select(&[id.into()]),
                &self.drafts[key].active,
                &notes,
            );
            let found = context.mods.first().map(|found| context_mod(found, game));
            json!({ "game_id": key, "mod": found, "details": game.select(&[id.into()]).first() })
        })
    }

    fn require_ids(&self, key: &str, ids: &[String]) -> Result<(), CommandError> {
        require_ids(&self.state, key, ids)
    }

    fn set_active(&mut self, key: &str, args: Activation) -> Result<Value, CommandError> {
        let ids: Vec<_> = args
            .ids
            .iter()
            .filter(|id| args.active || !self.drafts[key].active.contains(id))
            .cloned()
            .collect();
        self.require_ids(key, &ids)?;
        let draft = self.drafts.get_mut(key).ok_or_else(conflict)?;
        for id in args.ids {
            if args.active && !draft.active.contains(&id) {
                draft.active.push(id);
            } else if !args.active {
                draft.active.retain(|kept| kept != &id);
            }
        }
        Ok(json!({ "active": draft.active, "saved": false }))
    }

    fn reorder(&mut self, key: &str, ids: Vec<String>) -> Result<Value, CommandError> {
        let draft = self.drafts.get_mut(key).ok_or_else(conflict)?;
        let previous: HashSet<_> = draft.active.iter().collect();
        let next: HashSet<_> = ids.iter().collect();
        if previous != next || ids.len() != next.len() {
            return Err(invalid("ids must contain every active id exactly once"));
        }
        draft.active = ids;
        Ok(json!({ "active": draft.active, "saved": false }))
    }

    fn sort(&mut self, key: &str) -> Result<Value, CommandError> {
        let draft = self.drafts.get_mut(key).ok_or_else(conflict)?;
        require_ids(&self.state, key, &draft.active)?;
        draft.active = mods::sort_order(&self.state, key, &draft.active)?;
        Ok(json!({ "active": draft.active, "saved": false }))
    }

    fn save(&mut self, key: &str) -> Result<Value, CommandError> {
        let draft = self.drafts.get_mut(key).ok_or_else(conflict)?;
        let _lock = mods::active_lock(&draft.paths)?;
        let adapter = self.state.adapter(key)?;
        let configured = settings::load(&self.state.config_dir, key);
        let paths = settings::resolve_paths(adapter.as_ref(), &configured)?;
        if paths != draft.paths
            || crate::active_list::load_unlocked(
                &self.state.config_dir,
                key,
                adapter.as_ref(),
                &paths,
            )? != draft.baseline
        {
            return Err(conflict());
        }
        mods::write_active_unlocked(&self.state, key, &draft.active)?;
        draft.baseline = Some(draft.active.clone());
        Ok(json!({ "active": draft.active, "saved": true }))
    }
}

fn context_mod(found: &mod_exchange::ContextMod, game: &LoadedGame) -> Value {
    let mut value = json!(found);
    value["path"] = json!(game.mod_folder(&found.id));
    value
}

fn matches_filter(found: &mod_exchange::ContextMod, filter: &Filter) -> bool {
    filter.active.is_none_or(|active| found.active == active)
        && filter
            .tag
            .as_ref()
            .is_none_or(|tag| found.note.tags.contains(tag))
        && filter.text.as_ref().is_none_or(|text| {
            let text = text.to_lowercase();
            [
                &found.id,
                &found.name,
                &found.authors.join(" "),
                &found.note.comment,
                found.summary.as_deref().unwrap_or_default(),
            ]
            .iter()
            .any(|value| value.to_lowercase().contains(&text))
        })
}

#[derive(Deserialize)]
struct Id {
    id: String,
}
#[derive(Deserialize)]
struct Ids {
    ids: Vec<String>,
}
#[derive(Deserialize)]
struct Activation {
    ids: Vec<String>,
    active: bool,
}

pub(super) fn require_ids(state: &AppState, key: &str, ids: &[String]) -> Result<(), CommandError> {
    state.with_game(key, |game| {
        let installed = game.installed_ids();
        ids.iter()
            .find(|id| !installed.contains(*id))
            .map_or(Ok(()), |id| Err(CommandError::UnknownMod(id.clone())))
    })?
}

pub(super) fn decode<T: serde::de::DeserializeOwned>(args: Value) -> Result<T, CommandError> {
    serde_json::from_value(args).map_err(|error| invalid(error.to_string()))
}

pub(super) fn invalid(message: impl Into<String>) -> CommandError {
    CommandError::Unavailable(message.into())
}

fn conflict() -> CommandError {
    invalid(
        "active list or instance paths changed externally; call list_mods with refresh:true to discard this draft, then reapply your changes",
    )
}
