use oxisort_core::Mod;
use oxisort_lib::error::CommandError;
use oxisort_lib::list_notes::{self, Divider, ListNotes, ModNote};
use oxisort_lib::mod_exchange::{self, NotePreview};
use serde_json::{Value, json};

fn installed(id: &str, source: &str) -> Mod {
    serde_json::from_value(json!({
        "id": {"game": "example", "id": id}, "name": format!("Mod {id}"),
        "version": null, "authors": ["Author"], "source": source, "path": "mods",
        "summary": "Short summary", "supported_versions": [], "requires": [],
        "load_after": [], "load_before": [], "incompatible_with": [], "extra": {}
    }))
    .unwrap()
}

fn notes() -> ListNotes {
    ListNotes {
        dividers: vec![Divider {
            id: "divider".into(),
            name: "Group".into(),
            after_mod_id: None,
        }],
        mods: [(
            "a".into(),
            ModNote {
                color: Some("blue".into()),
                tags: vec!["old".into()],
                comment: "Keep me".into(),
            },
        )]
        .into(),
    }
}

fn preview(text: &str, current: &ListNotes) -> NotePreview {
    let imported = mod_exchange::parse(text).unwrap();
    mod_exchange::preview(&imported, &[installed("a", "local")], current).unwrap()
}

#[test]
fn export_contains_all_scanned_mods_and_current_active_positions() {
    let mods = vec![installed("a", "local"), installed("b", "Workshop")];
    let context = mod_exchange::context("example", &mods, &["b".into()], &notes());
    let text = mod_exchange::json(&context).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert!(
        value["instructions"]
            .as_str()
            .unwrap()
            .contains("edit only tags")
    );
    assert_eq!(value["game_id"], "example");
    assert_eq!(value["mods"].as_array().unwrap().len(), 2);
    assert_eq!(value["mods"][0]["active"], false);
    assert!(value["mods"][0]["position"].is_null());
    assert_eq!(value["mods"][1]["position"], 1);
    for key in [
        "id", "name", "authors", "source", "active", "position", "summary", "tags", "color",
        "comment",
    ] {
        assert!(value["mods"][0].get(key).is_some(), "missing {key}");
    }
    assert_eq!(value["mods"][0]["summary"], "Short summary");
    assert_eq!(value["mods"][0]["tags"], json!(["old"]));
    assert_eq!(value["mods"][1]["source"], "Workshop");
    assert!(preview(&text, &notes()).unknown_ids.contains(&"b".into()));
}

#[test]
fn exported_json_round_trips_without_changes_even_with_duplicate_copies() {
    let mods = vec![installed("a", "local"), installed("a", "Workshop")];
    let context = mod_exchange::context("example", &mods, &["a".into()], &notes());
    assert_eq!(context.mods.len(), 2);
    let text = mod_exchange::json(&context).unwrap();
    assert!(preview(&text, &notes()).changes.is_empty());
}

#[test]
fn markdown_has_header_all_columns_and_escapes_mod_content() {
    let mut found = installed("a", "local");
    found.name = "[link](bad)|<script>*text*".into();
    let context = mod_exchange::context("example", &[found], &[], &notes());
    let text = mod_exchange::markdown(&context).unwrap();
    assert!(text.starts_with("# Oxisort\n\nOxisort mod context v1."));
    assert!(text.contains(
        "| id | name | authors | source | active | position | summary | tags | color | comment |"
    ));
    assert!(text.contains("&#124;"));
    assert!(text.contains("&lt;script&gt;"));
    assert!(!text.contains("[link](bad)"));
    assert_eq!(text.lines().filter(|line| line.starts_with('|')).count(), 3);
}

#[test]
fn edits_are_previewed_with_tag_differences_then_merged() {
    let current = notes();
    let text =
        r#"{"mods":[{"id":"a","tags":[" new ","new",""],"color":"green","comment":"Updated"}]}"#;
    let imported = mod_exchange::parse(text).unwrap();
    let result = preview(text, &current);
    assert_eq!(result.changes[0].added_tags, ["new"]);
    assert_eq!(result.changes[0].removed_tags, ["old"]);
    assert_eq!(current.mods["a"].comment, "Keep me");
    let merged =
        mod_exchange::apply(&imported, &result, &[installed("a", "local")], &current).unwrap();
    assert_eq!(merged.mods["a"].comment, "Updated");
    assert_eq!(merged.mods["a"].color.as_deref(), Some("green"));
    assert_eq!(merged.dividers, current.dividers);
}

#[test]
fn omitted_fields_are_preserved_and_non_notes_are_ignored() {
    let text = r#"{"mods":[{"id":"a","name":false,"source":42,"active":false,"position":999,"summary":[],"tags":["new"]}]}"#;
    let result = preview(text, &notes());
    assert_eq!(result.changes[0].after.color.as_deref(), Some("blue"));
    assert_eq!(result.changes[0].after.comment, "Keep me");
    assert_eq!(result.changes[0].after.tags, ["new"]);
}

#[test]
fn explicit_empty_fields_remove_the_note() {
    let text = r#"{"mods":[{"id":"a","color":null,"tags":[],"comment":""}]}"#;
    let imported = mod_exchange::parse(text).unwrap();
    let merged = mod_exchange::apply(
        &imported,
        &preview(text, &notes()),
        &[installed("a", "local")],
        &notes(),
    )
    .unwrap();
    assert!(!merged.mods.contains_key("a"));
}

#[test]
fn malformed_json_and_invalid_note_types_are_rejected() {
    for text in [
        "{",
        "[]",
        "{}",
        r#"{"mods":[{"id":1}]}"#,
        r#"{"mods":[{"id":"a","tags":null}]}"#,
        r#"{"mods":[{"id":"a","comment":null}]}"#,
        r#"{"mods":[{"id":"a","color":1}]}"#,
        r#"{"mods":[{"id":"a","tags":[1]}]}"#,
    ] {
        assert!(
            matches!(
                mod_exchange::parse(text),
                Err(CommandError::InvalidNotes(_))
            ),
            "{text}"
        );
    }
}

#[test]
fn empty_ids_and_conflicting_duplicates_are_rejected() {
    for text in [
        r#"{"mods":[{"id":" "}]}"#,
        r#"{"mods":[{"id":"a","comment":"one"},{"id":"a","comment":"two"}]}"#,
    ] {
        assert!(matches!(
            mod_exchange::parse(text),
            Err(CommandError::InvalidNotes(_))
        ));
    }
}

#[test]
fn an_invalid_color_rejects_the_whole_preview() {
    let imported = mod_exchange::parse(
        r#"{"mods":[{"id":"a","comment":"change"},{"id":"b","color":"invalid"}]}"#,
    )
    .unwrap();
    assert!(matches!(
        mod_exchange::preview(
            &imported,
            &[installed("a", "local"), installed("b", "local")],
            &notes()
        ),
        Err(CommandError::InvalidNotes(_))
    ));
}

#[test]
fn unknown_ids_are_reported_and_prevent_all_changes() {
    let current = notes();
    let text = r#"{"mods":[{"id":"a","comment":"change"},{"id":"unknown","tags":["new"]}]}"#;
    let imported = mod_exchange::parse(text).unwrap();
    let result = preview(text, &current);
    assert_eq!(result.unknown_ids, ["unknown"]);
    assert_eq!(result.changes.len(), 1);
    assert!(matches!(
        mod_exchange::apply(&imported, &result, &[installed("a", "local")], &current),
        Err(CommandError::UnknownMod(_))
    ));
    assert_eq!(current, notes());
}

#[test]
fn stale_preview_is_rejected_but_unrelated_notes_are_preserved() {
    let text = r#"{"mods":[{"id":"a","comment":"change"}]}"#;
    let imported = mod_exchange::parse(text).unwrap();
    let result = preview(text, &notes());
    let mut current = notes();
    current.mods.get_mut("a").unwrap().comment = "edited meanwhile".into();
    assert!(matches!(
        mod_exchange::apply(&imported, &result, &[installed("a", "local")], &current),
        Err(CommandError::NotesChanged)
    ));
    let mut current = notes();
    current.mods.insert(
        "other".into(),
        ModNote {
            comment: "unrelated".into(),
            ..Default::default()
        },
    );
    let merged =
        mod_exchange::apply(&imported, &result, &[installed("a", "local")], &current).unwrap();
    assert_eq!(merged.mods["other"], current.mods["other"]);
}

#[test]
fn confirmed_notes_use_existing_storage_and_keep_dividers() {
    let base = std::env::temp_dir().join(format!("oxisort-exchange-{}", std::process::id()));
    let current = notes();
    list_notes::save(&base, "example", &current).unwrap();
    let text = r#"{"mods":[{"id":"a","comment":"saved"}]}"#;
    let imported = mod_exchange::parse(text).unwrap();
    let merged = mod_exchange::apply(
        &imported,
        &preview(text, &current),
        &[installed("a", "local")],
        &current,
    )
    .unwrap();
    list_notes::save(&base, "example", &merged).unwrap();
    assert_eq!(list_notes::load(&base, "example"), merged);
    assert_eq!(merged.dividers, current.dividers);
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn a_failed_write_preserves_all_existing_notes() {
    let base = std::env::temp_dir().join(format!("oxisort-exchange-failed-{}", std::process::id()));
    let current = notes();
    list_notes::save(&base, "example", &current).unwrap();
    std::fs::create_dir(base.join("example/list-notes.json.tmp")).unwrap();
    assert!(list_notes::save(&base, "example", &ListNotes::default()).is_err());
    assert_eq!(list_notes::load(&base, "example"), current);
    std::fs::remove_dir_all(base).unwrap();
}
