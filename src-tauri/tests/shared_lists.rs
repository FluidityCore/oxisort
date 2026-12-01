use oxisort_core::Mod;
use oxisort_lib::list_notes::{ListNotes, ModNote};
use oxisort_lib::shared_lists;
use oxisort_rimworld::RimWorld;
use serde_json::{Value, json};

fn installed(id: &str) -> Mod {
    serde_json::from_value(json!({
        "id": {"game": "rimworld", "id": id}, "name": format!("Mod {id}"),
        "version": null, "authors": [], "source": "Workshop", "path": "mods",
        "summary": null, "supported_versions": [], "requires": [],
        "load_after": [], "load_before": [], "incompatible_with": [],
        "extra": {"workshop_id": "123"}
    }))
    .unwrap()
}

fn notes() -> ListNotes {
    ListNotes {
        mods: [(
            "a".into(),
            ModNote {
                tags: vec!["qol".into()],
                color: Some("blue".into()),
                comment: "Private comment".into(),
            },
        )]
        .into(),
        ..ListNotes::default()
    }
}

fn export(comments: bool) -> String {
    shared_lists::export(
        &RimWorld,
        &["b".into(), "a".into()],
        &[installed("a"), installed("b")],
        &notes(),
        comments,
    )
    .unwrap()
}

#[test]
fn versioned_list_round_trips_order_origin_and_notes_including_missing_mods() {
    let text = export(true);
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["version"], 1);
    assert_eq!(value["mods"][1]["workshop_id"], "123");
    assert_eq!(value["mods"][1]["source"], "Workshop");
    assert_eq!(value["mods"][1]["name"], "Mod a");
    let result = shared_lists::import(&text, &RimWorld, &ListNotes::default(), |_| true).unwrap();
    assert_eq!(result.list.active, ["b", "a"]);
    assert_eq!(result.notes, notes());
    assert!(result.conflicts.is_empty());
    let missing =
        shared_lists::import(&text, &RimWorld, &ListNotes::default(), |id| id != "a").unwrap();
    assert_eq!(missing.list.missing, ["a"]);
    assert_eq!(missing.notes, notes());
}

#[test]
fn comments_are_omitted_by_default_and_do_not_clear_personal_comments() {
    let text = export(false);
    assert!(!text.contains("Private comment"));
    assert!(!text.contains("comment"));
    let result = shared_lists::import(&text, &RimWorld, &notes(), |_| true).unwrap();
    assert_eq!(result.notes, notes());
    assert!(result.conflicts.is_empty());
    let clean = shared_lists::import(&text, &RimWorld, &ListNotes::default(), |_| true).unwrap();
    assert!(clean.notes.mods["a"].comment.is_empty());
    assert_eq!(clean.notes.mods["a"].tags, ["qol"]);
}

#[test]
fn different_personal_notes_are_kept_with_a_reviewable_conflict() {
    let mut personal = notes();
    personal.mods.get_mut("a").unwrap().tags = vec!["personal".into()];
    let result = shared_lists::import(&export(false), &RimWorld, &personal, |_| true).unwrap();
    assert_eq!(result.notes, personal);
    assert_eq!(result.conflicts.len(), 1);
    assert_eq!(result.conflicts[0].id, "a");
    assert_eq!(result.conflicts[0].before, personal.mods["a"]);
    assert_eq!(result.conflicts[0].after.tags, ["qol"]);
    assert_eq!(result.conflicts[0].after.comment, "Private comment");
}

#[test]
fn legacy_reports_and_versioned_lists_without_notes_still_import() {
    let report = "Mods: 2\nFirst {packageid: b}\nSecond {packageid: a}";
    let legacy = shared_lists::import(report, &RimWorld, &notes(), |_| true).unwrap();
    assert_eq!(legacy.list.active, ["b", "a"]);
    assert_eq!(legacy.notes, notes());
    let text = r#"{"version":1,"game_id":"rimworld","mods":[{"id":"b"},{"id":"a"}]}"#;
    let modern = shared_lists::import(text, &RimWorld, &notes(), |_| true).unwrap();
    assert_eq!(modern.list, legacy.list);
    assert_eq!(modern.notes, notes());
}

#[test]
fn shared_copy_selectors_resolve_before_missing_mods_and_annotation_merging() {
    let xml = "<ModsConfigData><activeMods><li>A_STEAM</li></activeMods></ModsConfigData>";
    let report = "Workshop copy {packageid: a_steam}";
    let json = r#"{"version":1,"game_id":"rimworld","mods":[{"id":"a_steam","note":{"tags":["qol"],"color":"blue"}}]}"#;
    for text in [xml, report, json] {
        let result =
            shared_lists::import(text, &RimWorld, &ListNotes::default(), |id| id == "a").unwrap();
        assert_eq!(result.list.active, ["a"]);
        assert!(result.list.missing.is_empty());
        assert_eq!(result.list.copy_ids, ["a_steam"]);
        if text == json {
            assert_eq!(result.notes.mods["a"].tags, ["qol"]);
            assert!(!result.notes.mods.contains_key("a_steam"));
        }
    }
}

#[test]
fn invalid_versions_games_duplicates_and_notes_are_rejected() {
    assert!(
        shared_lists::parse(
            &export(false).replace("\"version\":1", "\"version\":2"),
            "rimworld"
        )
        .is_err()
    );
    assert!(shared_lists::parse(&export(false), "other-game").is_err());
    let duplicate = r#"{"version":1,"game_id":"rimworld","mods":[{"id":"a"},{"id":"a"}]}"#;
    assert!(shared_lists::parse(duplicate, "rimworld").is_err());
    let invalid = export(false).replace("blue", "invalid");
    assert!(shared_lists::import(&invalid, &RimWorld, &ListNotes::default(), |_| true).is_err());
}

#[test]
fn conflicts_do_not_prevent_applying_other_notes_and_empty_notes_never_clear_own_notes() {
    let text = r#"{"version":1,"game_id":"rimworld","mods":[
        {"id":"a","note":{"tags":[],"color":null,"comment":""}},
        {"id":"b","note":{"tags":[" shared ","shared"],"color":"green"}}
    ]}"#;
    let current = notes();
    let result = shared_lists::import(text, &RimWorld, &current, |_| true).unwrap();
    assert_eq!(result.notes.mods["a"], current.mods["a"]);
    assert_eq!(result.conflicts.len(), 1);
    assert_eq!(result.conflicts[0].after, ModNote::default());
    assert_eq!(result.notes.mods["b"].tags, ["shared"]);
    assert_eq!(result.notes.mods["b"].color.as_deref(), Some("green"));
    assert_eq!(current, notes());
}

#[test]
fn lists_shared_before_patches_existed_still_import_and_new_ones_say_nothing_without_them() {
    let old = r#"{"version":1,"game_id":"rimworld","mods":[{"id":"a"},{"id":"b"}]}"#;
    let result = shared_lists::import(old, &RimWorld, &ListNotes::default(), |_| true).unwrap();
    assert_eq!(result.list.active, ["a", "b"]);
    assert!(result.patches.is_empty());
    assert!(!export(true).contains("patches"));
}

#[test]
fn shared_patches_come_back_with_their_targets_canonicalised() {
    let text = r#"{"version":1,"game_id":"rimworld","mods":[{"id":"a"}],
        "patches":[{"title":"Cheaper","targets":[{"id":"Test.Mod.A","name":"A"}],"operations":"<li/>"}]}"#;
    let result = shared_lists::import(text, &RimWorld, &ListNotes::default(), |_| true).unwrap();
    assert_eq!(result.patches.len(), 1);
    assert_eq!(result.patches[0].targets[0].id, "test.mod.a");
    assert!(result.patch_import.is_none());
}
