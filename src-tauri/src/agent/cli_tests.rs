use super::*;

fn call(args: &[&str]) -> (&'static str, Value) {
    let cli = Cli::try_parse_from(std::iter::once("oxisort-cli").chain(args.iter().copied()))
        .expect("arguments parse");
    let (tool, args) = tool_call(cli.command).expect("tool call");
    (tool, Value::Object(args))
}

#[test]
fn mod_listing_filters_map_to_the_list_tool() {
    let (tool, args) = call(&[
        "mods",
        "list",
        "--text",
        "harmony",
        "--inactive",
        "--limit",
        "10",
    ]);
    assert_eq!(tool, "list_mods");
    assert_eq!(
        args,
        json!({ "text": "harmony", "active": false, "offset": 0, "limit": 10 })
    );
    assert_eq!(
        call(&["mods", "get", "a.b"]),
        ("get_mod", json!({ "id": "a.b" }))
    );
}

#[test]
fn a_note_only_sends_the_options_given_and_none_clears_the_color() {
    assert_eq!(call(&["mods", "note", "a.b"]).1, json!({ "id": "a.b" }));
    let (_, args) = call(&[
        "mods",
        "note",
        "a.b",
        "--tags",
        "qol,ui",
        "--color",
        "none",
        "--comment",
        "",
    ]);
    assert_eq!(
        args,
        json!({ "id": "a.b", "tags": ["qol", "ui"], "color": null, "comment": "" })
    );
    assert_eq!(
        call(&["mods", "note", "a.b", "--tags", ""]).1["tags"],
        json!([])
    );
}

#[test]
fn load_order_commands_map_to_the_draft_tools() {
    assert_eq!(
        call(&["list", "activate", "a", "b"]),
        ("set_active", json!({ "ids": ["a", "b"], "active": true }))
    );
    assert_eq!(call(&["list", "deactivate", "a"]).1["active"], false);
    assert_eq!(
        call(&["list", "reorder", "b", "a"]),
        ("reorder", json!({ "ids": ["b", "a"] }))
    );
    for (command, tool) in [
        ("status", "status"),
        ("sort", "sort"),
        ("validate", "validate"),
        ("save", "save"),
        ("test", "test_list"),
        ("discard", "discard"),
    ] {
        assert_eq!(call(&["list", command]).0, tool);
    }
    assert_eq!(
        call(&["list", "test", "--world"]),
        ("test_list_world", json!({}))
    );
    assert_eq!(
        call(&[
            "list",
            "test",
            "--world",
            "--minutes",
            "15",
            "--continues",
            "3"
        ]),
        ("test_list_world", json!({ "minutes": 15, "continues": 3 }))
    );
    assert_eq!(
        call(&["list", "test", "--world", "--continues", "2"]).1,
        json!({ "continues": 2 })
    );
    assert_eq!(
        call(&["list", "test", "--world", "--debug"]).1,
        json!({ "debug": true })
    );
    assert_eq!(
        call(&[
            "list",
            "test",
            "--world",
            "--debug",
            "--minutes",
            "5",
            "--stress"
        ])
        .1,
        json!({ "minutes": 5, "debug": true, "stress": true })
    );
    // The options need --world, --stress needs --debug and --minutes, and
    // neither number can be 0.
    for args in [
        "list test --minutes 15",
        "list test --continues 2",
        "list test --debug",
        "list test --world --minutes 5 --stress",
        "list test --world --debug --stress",
        "list test --world --minutes 0",
        "list test --world --continues 0",
    ] {
        let words = std::iter::once("oxisort-cli").chain(args.split(' '));
        assert!(Cli::try_parse_from(words).is_err(), "{args}");
    }
    assert_eq!(
        call(&[
            "list",
            "bench",
            "--variant",
            "a:+b",
            "--variant",
            "c:-d,e=1"
        ]),
        (
            "bench_list",
            json!({ "runs": 3, "variants": ["a:+b", "c:-d,e=1"] })
        )
    );
    assert_eq!(call(&["list", "bench", "--runs", "2"]).1["runs"], 2);
    assert!(Cli::try_parse_from(["oxisort-cli", "list", "bench", "--runs", "0"]).is_err());
}

#[test]
fn rule_commands_map_to_the_rule_tools() {
    assert_eq!(call(&["rules", "list"]).0, "user_rules");
    assert_eq!(
        call(&["rules", "add", "a", "incompatible", "b", "c"]),
        (
            "add_rules",
            json!({ "id": "a", "kind": "incompatible_with", "others": ["b", "c"] })
        )
    );
    assert_eq!(
        call(&["rules", "remove", "a", "after", "b"]),
        (
            "remove_rules",
            json!({ "id": "a", "kind": "load_after", "others": ["b"] })
        )
    );
    assert!(Cli::try_parse_from(["oxisort-cli", "rules", "add", "a", "incompatible"]).is_err());
}

#[test]
fn search_and_patch_commands_map_to_their_tools() {
    let (tool, args) = call(&["search", "Gun_Revolver", "--scope", "active", "--regex"]);
    assert_eq!(tool, "search_files");
    assert_eq!(
        (args["scope"].clone(), args["regex"].clone()),
        (json!("active"), json!(true))
    );
    let (tool, args) = call(&[
        "patches",
        "check",
        "--xpath",
        "Defs/ThingDef",
        "--target",
        "a",
        "--target",
        "b",
    ]);
    assert_eq!(
        (tool, args),
        (
            "validate_xpath",
            json!({ "xpath": "Defs/ThingDef", "targets": ["a", "b"] })
        )
    );
    assert_eq!(
        call(&["patches", "review", "p"]),
        ("review_patch", json!({ "patch_id": "p" }))
    );
}

#[test]
fn a_patch_reads_its_operations_from_a_file() {
    let file = std::env::temp_dir().join(format!("oxisort-cli-ops-{}.xml", std::process::id()));
    std::fs::write(&file, "<li Class=\"PatchOperationRemove\"/>").unwrap();
    let path = file.to_string_lossy().to_string();
    let (tool, args) = call(&[
        "patches",
        "write",
        "--title",
        "T",
        "--target",
        "a",
        "--operations",
        &path,
    ]);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(tool, "write_patch");
    assert_eq!(args["operations"], "<li Class=\"PatchOperationRemove\"/>");
    assert!(args.get("patch_id").is_none());
}

#[test]
fn workshop_commands_map_to_the_workshop_tools() {
    assert_eq!(
        call(&["workshop", "subscribe", "11", "22"]),
        ("workshop_subscribe", json!({ "ids": ["11", "22"] }))
    );
    assert_eq!(
        call(&["workshop", "unsubscribe", "a.b"]),
        ("workshop_unsubscribe", json!({ "ids": ["a.b"] }))
    );
    assert_eq!(
        call(&["workshop", "export-collection", "--title", "Pack"]),
        (
            "export_collection",
            json!({ "title": "Pack", "description": "", "visibility": "private" })
        )
    );
    let (_, args) = call(&[
        "workshop",
        "export-collection",
        "--title",
        "Pack",
        "--description",
        "D",
        "--visibility",
        "friends",
        "--collection-id",
        "33",
    ]);
    assert_eq!(
        args,
        json!({ "title": "Pack", "description": "D", "visibility": "friends_only",
            "collection_id": "33" })
    );
}

#[test]
fn unknown_commands_and_missing_arguments_are_refused() {
    for args in [
        vec!["mods", "fly"],
        vec!["list", "activate"],
        vec!["patches", "check", "--xpath", "x"],
        vec!["workshop", "subscribe"],
        vec!["workshop", "export-collection"],
        vec![
            "workshop",
            "export-collection",
            "--title",
            "T",
            "--visibility",
            "x",
        ],
    ] {
        let parsed =
            Cli::try_parse_from(std::iter::once("oxisort-cli").chain(args.iter().copied()));
        assert!(parsed.is_err(), "{args:?}");
    }
}

#[test]
fn log_commands_map_to_the_log_tools() {
    assert_eq!(call(&["log", "files"]).0, "log_files");
    let (tool, args) = call(&["log", "read", "--kind", "key-conflict", "--text", "harmony"]);
    assert_eq!(tool, "log_read");
    assert_eq!(
        args,
        json!({ "kind": "key-conflict", "text": "harmony", "offset": 0, "limit": 100 })
    );
    assert_eq!(
        call(&["log", "problems", "--file", "Player-prev.log"]),
        ("log_problems", json!({ "file": "Player-prev.log" }))
    );
}
