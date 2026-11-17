//! Agent tools over the user's Steam account: Workshop subscriptions and collections. They run
//! the app's own commands, so the same checks refuse bad ids before Steam is asked.

use serde::Deserialize;
use serde_json::{Value, json};
use tauri::async_runtime::block_on;

use super::session::{decode, invalid};
use crate::commands::{subscribe, unsubscribe, workshop};
use crate::error::CommandError;
use crate::state::AppState;
use crate::workshop_collection::CollectionDetails;

pub(super) const TOOLS: [&str; 3] = [
    "workshop_subscribe",
    "workshop_unsubscribe",
    "export_collection",
];

#[derive(Deserialize)]
struct Ids {
    ids: Vec<String>,
}

/// Runs a Workshop tool; `active` is the draft's load order, which a collection follows.
pub(super) fn execute(
    state: &AppState,
    key: &str,
    active: &[String],
    name: &str,
    args: Value,
) -> Result<Value, CommandError> {
    match name {
        "workshop_subscribe" => {
            let ids = decode::<Ids>(args)?.ids;
            Ok(json!(block_on(subscribe::subscribe(state, key, &ids))?))
        }
        "workshop_unsubscribe" => {
            let ids = decode::<Ids>(args)?.ids;
            Ok(json!(block_on(unsubscribe::unsubscribe(state, key, &ids))?))
        }
        "export_collection" => {
            let details = decode::<CollectionDetails>(args)?;
            let exported = workshop::export_collection(state, key, active, details);
            Ok(json!(block_on(exported)?))
        }
        _ => Err(invalid(format!("unknown tool: {name}"))),
    }
}
