//! Agent tools over the user's own rules (`user-rules.json`), the ones the app's rule editor
//! writes: extra load-order relations and incompatibilities a mod's files don't declare.

use oxisort_core::ExtraRelations;
use serde::Deserialize;
use serde_json::{Value, json};

use super::session::{decode, invalid, require_ids};
use crate::error::CommandError;
use crate::state::AppState;
use crate::user_rules;

pub(super) const TOOLS: [&str; 3] = ["user_rules", "add_rules", "remove_rules"];

/// Rules of one `kind` from `id` to each of `others`.
#[derive(Deserialize)]
struct Change {
    id: String,
    kind: String,
    others: Vec<String>,
}

pub(super) fn execute(
    state: &AppState,
    key: &str,
    name: &str,
    args: Value,
) -> Result<Value, CommandError> {
    let mut rules = user_rules::load(&state.config_dir, key);
    if name == "user_rules" {
        return Ok(json!({ "rules": rules }));
    }
    let change: Change = decode(args)?;
    require_ids(state, key, std::slice::from_ref(&change.id))?;
    if change.others.contains(&change.id) {
        return Err(invalid("a mod can't have a rule about itself"));
    }
    let extra = rules.relations.entry(change.id.clone()).or_default();
    let list = relation(extra, &change.kind)?;
    list.retain(|other| !change.others.contains(other));
    if name == "add_rules" {
        for other in change.others {
            if !list.contains(&other) {
                list.push(other);
            }
        }
    }
    rules
        .relations
        .retain(|_, extra| *extra != ExtraRelations::default());
    user_rules::save(&state.config_dir, key, &rules)?;
    Ok(json!({ "rules": rules }))
}

fn relation<'a>(
    extra: &'a mut ExtraRelations,
    kind: &str,
) -> Result<&'a mut Vec<String>, CommandError> {
    match kind {
        "load_after" => Ok(&mut extra.load_after),
        "load_before" => Ok(&mut extra.load_before),
        "incompatible_with" => Ok(&mut extra.incompatible_with),
        _ => Err(invalid(format!("unknown rule kind: {kind}"))),
    }
}
