//! Agent tools over the instance's patch mod: an assistant reads definitions,
//! checks paths and writes patches, but only inside the patch mod.

use serde::Deserialize;
use serde_json::{Value, json};

use super::session::decode;
use crate::error::CommandError;
use crate::mod_patches::{self, PatchDraft};
use crate::state::AppState;

pub(super) const TOOLS: [&str; 7] = [
    "list_patches",
    "list_defs",
    "get_def",
    "validate_xpath",
    "write_patch",
    "delete_patch",
    "review_patch",
];

#[derive(Deserialize)]
struct ModArgs {
    mod_id: String,
}

#[derive(Deserialize)]
struct DefArgs {
    mod_id: String,
    kind: String,
    name: String,
}

#[derive(Deserialize)]
struct PathArgs {
    xpath: String,
    targets: Vec<String>,
}

#[derive(Deserialize)]
struct IdArgs {
    patch_id: String,
}

#[derive(Deserialize)]
struct WriteArgs {
    patch_id: Option<String>,
    #[serde(default)]
    title: String,
    targets: Vec<String>,
    operations: String,
}

pub(super) fn execute(
    state: &AppState,
    key: &str,
    name: &str,
    args: Value,
) -> Result<Value, CommandError> {
    match name {
        "list_patches" => to_value(mod_patches::overview(state, key)?),
        "list_defs" => to_value(mod_patches::defs(
            state,
            key,
            &decode::<ModArgs>(args)?.mod_id,
        )?),
        "get_def" => {
            let args: DefArgs = decode(args)?;
            let xml = mod_patches::def(state, key, &args.mod_id, &args.kind, &args.name)?;
            Ok(json!({ "xml": xml }))
        }
        "validate_xpath" => {
            let args: PathArgs = decode(args)?;
            to_value(mod_patches::check(state, key, &args.xpath, &args.targets)?)
        }
        "write_patch" => write(state, key, decode(args)?),
        "delete_patch" => {
            mod_patches::delete(state, key, &decode::<IdArgs>(args)?.patch_id)?;
            Ok(json!({ "deleted": true }))
        }
        _ => {
            mod_patches::mark_reviewed(state, key, &decode::<IdArgs>(args)?.patch_id)?;
            Ok(json!({ "reviewed": true }))
        }
    }
}

fn write(state: &AppState, key: &str, args: WriteArgs) -> Result<Value, CommandError> {
    let draft = PatchDraft {
        id: args.patch_id,
        title: args.title,
        targets: args.targets,
        operations: args.operations,
    };
    let saved = mod_patches::save(state, key, draft)?;
    let hint = saved
        .created
        .then_some("The patch mod is new: activate it with set_active, then save.");
    Ok(json!({ "saved": saved, "next": hint }))
}

fn to_value(value: impl serde::Serialize) -> Result<Value, CommandError> {
    serde_json::to_value(value).map_err(|error| CommandError::Internal(error.to_string()))
}
