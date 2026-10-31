use rmcp::model::{Tool, ToolAnnotations};
use serde_json::{Map, Value, json};

pub(super) fn tools() -> Vec<Tool> {
    [
        ("list_mods", "List installed mods with v1 context fields and optional text/tag/active filters. Paginated, default 50, maximum 200. refresh:true discards the connection's draft and rescans."),
        ("get_mod", "Get a mod's context, description and adapter details by id."),
        ("set_mod_note", "Merge tags, color and comment for id. Omitted fields are kept; []/null/empty string clear them. Writes Oxisort notes only."),
        ("bulk_tag", "Add/remove tags for all ids atomically, preserving other notes. Removal runs before addition. Writes Oxisort notes only."),
        ("set_active", "Activate or deactivate ids in this connection's draft. Activation appends; never writes the game file."),
        ("reorder", "Reorder the draft: ids must be a permutation of every active id. Never writes the game file."),
        ("sort", "Sort the draft with adapter, cached community and user rules. Never writes the game file."),
        ("validate", "Validate the draft using the same version checks, dependency settings and ignored warnings as the app."),
        ("save", "Explicitly write the draft to the game and history. Refuses external active-list/path changes; reload with list_mods refresh:true and reapply."),
    ].into_iter().map(|(name, description)| {
        let read = matches!(name, "list_mods" | "get_mod" | "validate");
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
        "set_mod_note" => json!({ "id": string, "tags": strings, "comment": string,
            "color": { "enum": [null, "red", "orange", "yellow", "green", "blue", "purple", "pink", "gray"] } }),
        "bulk_tag" => json!({ "ids": strings, "add": strings, "remove": strings }),
        "set_active" => json!({ "ids": strings, "active": { "type": "boolean" } }),
        "reorder" => json!({ "ids": strings }),
        _ => json!({}),
    }
}
