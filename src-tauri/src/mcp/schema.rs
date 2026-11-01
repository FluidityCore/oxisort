use rmcp::model::{Tool, ToolAnnotations};
use serde_json::{Map, Value, json};

pub(super) fn tools() -> Vec<Tool> {
    [
        ("list_mods", "List installed mods with v1 context fields, disk path and optional text/tag/active filters. Paginated, default 50, maximum 200. refresh:true discards the connection's draft and rescans."),
        ("get_mod", "Get a mod's context, disk path, description and adapter details by id."),
        ("search_files", "Search scanned mods or game config files using the app's text/regex engine and filters. Active/inactive scopes use this connection's draft. Read-only; pages default to 50, maximum 200; search stops at 5000 hits and reports truncated."),
        ("set_mod_note", "Merge tags, color and comment for id. Omitted fields are kept; []/null/empty string clear them. Writes Oxisort notes only."),
        ("bulk_tag", "Add/remove tags for all ids atomically, preserving other notes. Removal runs before addition. Writes Oxisort notes only."),
        ("set_active", "Activate or deactivate ids in this connection's draft. Activation appends; never writes the game file."),
        ("reorder", "Reorder the draft: ids must be a permutation of every active id. Never writes the game file."),
        ("sort", "Sort the draft with adapter, cached community and user rules. Never writes the game file."),
        ("validate", "Validate the draft using the same version checks, dependency settings and ignored warnings as the app."),
        ("save", "Explicitly write the draft to the game and history. Refuses external active-list/path changes; reload with list_mods refresh:true and reapply."),
        ("list_patches", "List this instance's patches over other mods with their state: ok, review (a targeted mod changed since it was written or reviewed), broken (an xpath finds nothing) or missingTargets. Also returns the patch mod's id and folder."),
        ("list_defs", "List the definitions (kind and name) a mod declares, to choose what to patch."),
        ("get_def", "Get one definition's XML exactly as its mod wrote it."),
        ("validate_xpath", "Check an xpath against the definitions of the target mods: how many nodes it matches, no match, unsupported syntax or invalid."),
        ("write_patch", "Create (no patch_id) or replace a patch in the instance's own patch mod. operations is a list of <li Class=\"PatchOperation...\"> items; Oxisort wraps them in PatchOperationFindMod for the targets and makes the patch mod load after them. Writes only inside the patch mod, never the patched mods or the game's active list."),
        ("delete_patch", "Delete a patch from the instance's patch mod."),
        ("review_patch", "Mark a patch as reviewed after its targets changed, accepting the targets as they are now."),
    ].into_iter().map(|(name, description)| {
        let read = matches!(name, "list_mods" | "get_mod" | "search_files" | "validate" | "list_patches" | "list_defs" | "get_def" | "validate_xpath");
        Tool::new(name, description, schema(name)).with_annotations(
            ToolAnnotations::new().read_only(read).destructive(!read)
                .idempotent(name != "save").open_world(false),
        )
    }).collect()
}

fn schema(name: &str) -> Map<String, Value> {
    let mut properties = properties(name);
    properties["game_id"] = json!({ "type": "string", "description": "Game id, or an existing instance key such as game@instance. Uses the app's paths/settings/notes.", "minLength": 1 });
    let required = match name {
        "get_mod" | "set_mod_note" => vec!["game_id", "id"],
        "bulk_tag" | "reorder" => vec!["game_id", "ids"],
        "set_active" => vec!["game_id", "ids", "active"],
        "search_files" => vec!["game_id", "query"],
        "list_defs" => vec!["game_id", "mod_id"],
        "get_def" => vec!["game_id", "mod_id", "kind", "name"],
        "validate_xpath" => vec!["game_id", "xpath", "targets"],
        "write_patch" => vec!["game_id", "targets", "operations"],
        "delete_patch" | "review_patch" => vec!["game_id", "patch_id"],
        _ => vec!["game_id"],
    };
    json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
        .as_object().cloned().unwrap_or_default()
}

fn properties(name: &str) -> Value {
    let string = json!({ "type": "string" });
    let strings = json!({ "type": "array", "items": { "type": "string", "minLength": 1 }, "uniqueItems": true });
    match name {
        "list_mods" => json!({ "text": string, "tag": string, "active": { "type": "boolean" },
            "refresh": { "type": "boolean" }, "offset": { "type": "integer", "minimum": 0 },
            "limit": { "type": "integer", "minimum": 1, "maximum": 200 } }),
        "get_mod" => json!({ "id": string }),
        "search_files" => search_properties(),
        "set_mod_note" => json!({ "id": string, "tags": strings, "comment": string,
            "color": { "enum": [null, "red", "orange", "yellow", "green", "blue", "purple", "pink", "gray"] } }),
        "bulk_tag" => json!({ "ids": strings, "add": strings, "remove": strings }),
        "set_active" => json!({ "ids": strings, "active": { "type": "boolean" } }),
        "reorder" => json!({ "ids": strings }),
        "list_defs" => json!({ "mod_id": string }),
        "get_def" => json!({ "mod_id": string, "kind": string, "name": string }),
        "validate_xpath" => json!({ "xpath": string, "targets": strings }),
        "write_patch" => {
            json!({ "patch_id": string, "title": string, "targets": strings, "operations": string })
        }
        "delete_patch" | "review_patch" => json!({ "patch_id": string }),
        _ => json!({}),
    }
}

fn search_properties() -> Value {
    json!({
        "query": { "type": "string", "minLength": 1 },
        "scope": { "enum": ["all", "active", "inactive", "config"], "default": "all" },
        "regex": { "type": "boolean", "default": false },
        "case_sensitive": { "type": "boolean", "default": false },
        "data_files_only": { "type": "boolean", "default": false },
        "skip_translations": { "type": "boolean", "default": false },
        "skip_git": { "type": "boolean", "default": false },
        "skip_source": { "type": "boolean", "default": false },
        "skip_textures": { "type": "boolean", "default": false },
        "offset": { "type": "integer", "minimum": 0, "default": 0 },
        "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 50 }
    })
}
