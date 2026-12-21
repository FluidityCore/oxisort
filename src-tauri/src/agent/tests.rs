use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use super::Agent;
use crate::list_notes::{self, Divider, ModNote};
use crate::settings::{self, GameSettings};

const GAME: &str = "rimworld";
const A: &str = "test.mod.a";
const B: &str = "test.mod.b";
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    active: PathBuf,
    server: Agent,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "oxisort-agent-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let config = root.join("oxisort");
        let game = write_game(&root);
        let game_config = root.join("game-config");
        fs::create_dir_all(&game_config).unwrap();
        let active = game_config.join("ModsConfig.xml");
        fs::write(&active, xml(&[B])).unwrap();
        settings::save(
            &config,
            GAME,
            &GameSettings {
                game_dir: Some(game),
                config_dir: Some(game_config),
                ..Default::default()
            },
        )
        .unwrap();
        let server = Agent::new(config.clone());
        Self {
            root,
            config,
            active,
            server,
        }
    }

    fn call(&self, name: &str, mut args: Value) -> Value {
        args["game_id"] = json!(GAME);
        self.server.execute(name, args).unwrap()
    }
}

fn write_game(root: &Path) -> PathBuf {
    let game = root.join("game");
    for (folder, id, dependencies) in [
        ("Data/Core", "ludeon.rimworld", ""),
        ("Mods/A", A, ""),
        (
            "Mods/B",
            B,
            "<modDependencies><li><packageId>test.mod.a</packageId></li></modDependencies>",
        ),
    ] {
        let about = game.join(folder).join("About");
        fs::create_dir_all(&about).unwrap();
        fs::write(about.join("About.xml"), format!("<ModMetaData><name>Test {id}</name><packageId>{id}</packageId><description>Fixture description</description>{dependencies}</ModMetaData>")).unwrap();
    }
    game
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn xml(ids: &[&str]) -> String {
    format!(
        "<ModsConfigData><version>1.6</version><activeMods>{}</activeMods></ModsConfigData>",
        ids.iter()
            .map(|id| format!("<li>{id}</li>"))
            .collect::<String>()
    )
}

#[test]
fn all_tools_use_fixtures_and_only_save_writes_the_game_file() {
    let fixture = Fixture::new();
    let original = fs::read(&fixture.active).unwrap();
    let listing = fixture.call("list_mods", json!({}));
    assert_eq!(listing["total"], 3);
    assert_eq!(
        fixture.call("get_mod", json!({"id": A}))["details"]["description"],
        "Fixture description"
    );
    fixture.call(
        "set_mod_note",
        json!({"id": A, "tags": [" qol ", "qol"], "color": "blue", "comment": "Keep"}),
    );
    fixture.call("bulk_tag", json!({"ids": [A, B], "add": ["test"]}));
    assert_eq!(
        fixture.call(
            "list_mods",
            json!({"tag": "qol", "text": "TEST", "active": false})
        )["total"],
        1
    );
    let validation = fixture.call("validate", json!({}));
    assert!(!validation["issues"].as_array().unwrap().is_empty());
    fixture.call("set_active", json!({"ids": [A], "active": true}));
    fixture.call("reorder", json!({"ids": [B, A]}));
    assert_eq!(fixture.call("sort", json!({}))["active"], json!([A, B]));
    fixture.call("search_files", json!({"query": "Fixture"}));
    fixture.call("list_defs", json!({"mod_id": A}));
    fixture.call(
        "validate_xpath",
        json!({"xpath": "Defs/ThingDef", "targets": [A]}),
    );
    let operations =
        r#"<li Class="PatchOperationAdd"><xpath>Defs</xpath><value><ThingDef/></value></li>"#;
    let written = fixture.call(
        "write_patch",
        json!({"title": "Fix", "targets": [A], "operations": operations}),
    );
    assert_eq!(written["saved"]["created"], true);
    assert_eq!(
        fixture.call("list_patches", json!({}))["patches"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    fixture.call("review_patch", json!({"patch_id": "fix"}));
    fixture.call("delete_patch", json!({"patch_id": "fix"}));
    assert_eq!(fs::read(&fixture.active).unwrap(), original);
    assert_eq!(fixture.call("save", json!({}))["saved"], true);
    assert_ne!(fs::read(&fixture.active).unwrap(), original);
    let stored = list_notes::load(&fixture.config, GAME);
    assert_eq!(stored.mods[A].tags, ["qol", "test"]);
    assert_eq!(stored.mods[A].comment, "Keep");
    assert_eq!(stored.mods[A].color.as_deref(), Some("blue"));
}

fn seed_notes(fixture: &Fixture) {
    list_notes::save_dividers(
        &fixture.config,
        GAME,
        vec![Divider {
            id: "d".into(),
            name: "Group".into(),
            after_mod_id: None,
        }],
    )
    .unwrap();
}

#[test]
fn notes_merge_external_edits_and_preserve_dividers() {
    let fixture = Fixture::new();
    fixture.call("list_mods", json!({}));
    seed_notes(&fixture);
    list_notes::save_mod_note(
        &fixture.config,
        GAME,
        A,
        ModNote {
            comment: "External".into(),
            color: Some("red".into()),
            ..Default::default()
        },
    )
    .unwrap();
    fixture.call("set_mod_note", json!({"id": A, "tags": ["qol"]}));
    let notes = list_notes::load(&fixture.config, GAME);
    assert_eq!(notes.mods[A].comment, "External");
    assert_eq!(notes.mods[A].color.as_deref(), Some("red"));
    assert_eq!(notes.dividers.len(), 1);
    fixture.call(
        "set_mod_note",
        json!({"id": A, "color": null, "comment": ""}),
    );
    fixture.call("bulk_tag", json!({"ids": [A], "remove": ["qol"]}));
    assert!(!list_notes::load(&fixture.config, GAME).mods.contains_key(A));
}

#[test]
fn stale_save_conflicts_and_explicit_refresh_discards_the_draft() {
    let fixture = Fixture::new();
    // Publish first: external changes belong only to the last writing instance.
    fixture.call("save", json!({}));
    fixture.call("set_active", json!({"ids": [A], "active": true}));
    fs::write(&fixture.active, xml(&[A])).unwrap();
    let external = fs::read(&fixture.active).unwrap();
    let error = fixture
        .server
        .execute("save", json!({"game_id": GAME}))
        .unwrap_err();
    assert!(format!("{error:?}").contains("list discard"));
    assert_eq!(fs::read(&fixture.active).unwrap(), external);
    fixture.call("list_mods", json!({"refresh": true}));
    fixture.call("set_active", json!({"ids": [B], "active": true}));
    assert_eq!(fixture.call("save", json!({}))["active"], json!([A, B]));
}

#[test]
fn rejects_unknown_ids_invalid_colors_and_invalid_reorders_atomically() {
    let fixture = Fixture::new();
    for (tool, args) in [
        ("set_mod_note", json!({"id": "unknown", "tags": ["x"]})),
        ("set_mod_note", json!({"id": A, "color": "invalid"})),
        ("bulk_tag", json!({"ids": [A, "unknown"], "add": ["x"]})),
        ("set_active", json!({"ids": [A, "unknown"], "active": true})),
        ("reorder", json!({"ids": [B, B]})),
    ] {
        let mut args = args;
        args["game_id"] = json!(GAME);
        assert!(fixture.server.execute(tool, args).is_err());
    }
    assert!(list_notes::load(&fixture.config, GAME).mods.is_empty());
    assert_eq!(fixture.call("save", json!({}))["active"], json!([B]));
}

#[test]
fn rules_from_the_cli_are_the_apps_and_validate_reports_them() {
    let fixture = Fixture::new();
    fixture.call("set_active", json!({"ids": [A, B], "active": true}));
    let incompatible = json!({"id": A, "kind": "incompatible_with", "others": [B]});
    fixture.call("add_rules", incompatible.clone());
    fixture.call("add_rules", incompatible.clone());
    let rules = crate::user_rules::load(&fixture.config, GAME);
    assert_eq!(rules.relations[A].incompatible_with, [B]);
    let issues = fixture.call("validate", json!({}))["issues"].to_string();
    assert!(issues.contains("Incompatible"), "{issues}");
    fixture.call("remove_rules", incompatible);
    assert_eq!(
        fixture.call("user_rules", json!({}))["rules"]["relations"],
        json!({})
    );
    for args in [
        json!({"id": "unknown", "kind": "load_after", "others": [B]}),
        json!({"id": A, "kind": "load_after", "others": [A]}),
        json!({"id": A, "kind": "sideways", "others": [B]}),
    ] {
        let mut args = args;
        args["game_id"] = json!(GAME);
        assert!(fixture.server.execute("add_rules", args).is_err());
    }
}

#[test]
fn pagination_and_named_instances_share_the_apps_files() {
    let fixture = Fixture::new();
    let page = fixture.call("list_mods", json!({"limit": 1}));
    assert_eq!(page["mods"].as_array().unwrap().len(), 1);
    assert_eq!(page["next_offset"], 1);
    let key = "rimworld@test";
    let settings = settings::load(&fixture.config, GAME);
    fs::create_dir_all(fixture.config.join(key)).unwrap();
    fs::write(
        fixture.config.join(key).join("instance.json"),
        r#"{"game":"rimworld","name":"Test"}"#,
    )
    .unwrap();
    settings::save(&fixture.config, key, &settings).unwrap();
    fixture
        .server
        .execute(
            "set_mod_note",
            json!({"game_id": key, "id": A, "comment": "Instance"}),
        )
        .unwrap();
    assert_eq!(
        list_notes::load(&fixture.config, key).mods[A].comment,
        "Instance"
    );
    assert!(list_notes::load(&fixture.config, GAME).mods.is_empty());
}

#[test]
fn two_sessions_do_not_overwrite_each_others_saved_order() {
    let fixture = Fixture::new();
    let other = Agent::new(fixture.config.clone());
    other
        .execute(
            "set_active",
            json!({"game_id": GAME, "ids": [A], "active": true}),
        )
        .unwrap();
    fixture.call(
        "set_active",
        json!({"ids": ["ludeon.rimworld"], "active": true}),
    );
    fixture.call("save", json!({}));
    assert!(other.execute("save", json!({"game_id": GAME})).is_err());
}

#[test]
fn instances_sharing_paths_can_save_independent_drafts() {
    let fixture = Fixture::new();
    let instance = crate::instances::create(
        &fixture.config,
        GAME,
        "Other",
        &crate::instances::Seed::Paths { from: GAME.into() },
    )
    .unwrap();
    fixture.call("set_active", json!({"ids": [A], "active": true}));
    fixture
        .server
        .execute(
            "set_active",
            json!({
                "game_id": instance.key, "ids": [B], "active": false,
            }),
        )
        .unwrap();
    fixture.call("save", json!({}));
    let other = fixture
        .server
        .execute("save", json!({"game_id": instance.key}))
        .unwrap();
    assert_eq!(other["active"], json!([]));
    assert_eq!(fixture.call("save", json!({}))["active"], json!([B, A]));
    assert!(crate::active_list::take_notice(&fixture.config, GAME).unwrap());
}

#[test]
fn workshop_copy_ids_stay_canonical_in_drafts_and_serialized_in_saved_lists() {
    let fixture = Fixture::new();
    let mut options = settings::load(&fixture.config, GAME);
    options.game_dir =
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld",
        ));
    settings::save(&fixture.config, GAME, &options).unwrap();
    fs::write(&fixture.active, xml(&["test.mod.a_steam"])).unwrap();
    let listed = fixture.call("list_mods", json!({"active": true}));
    assert_eq!(listed["mods"][0]["id"], A);
    assert!(
        listed["mods"]
            .as_array()
            .unwrap()
            .iter()
            .all(|found| found["id"] == A)
    );
    assert_eq!(
        fixture.call("get_mod", json!({"id": A}))["details"]["source"],
        "workshop"
    );
    for _ in 0..2 {
        assert_eq!(fixture.call("save", json!({}))["active"], json!([A]));
        assert!(
            fs::read_to_string(&fixture.active)
                .unwrap()
                .contains("<li>test.mod.a_steam</li>")
        );
        let own = crate::active_list::saved(&fixture.config, GAME)
            .unwrap()
            .unwrap();
        assert_eq!(own.ids, Some(vec!["test.mod.a_steam".into()]));
    }
}

#[test]
fn corrupted_notes_are_not_overwritten() {
    let fixture = Fixture::new();
    let path = fixture.config.join(GAME).join("list-notes.json");
    fs::write(&path, b"broken json").unwrap();
    assert!(
        fixture
            .server
            .execute(
                "set_mod_note",
                json!({"game_id": GAME, "id": A, "comment": "x"})
            )
            .is_err()
    );
    assert_eq!(fs::read(&path).unwrap(), b"broken json");
}

#[test]
fn concurrent_note_updates_preserve_both_clients_tags() {
    let fixture = Fixture::new();
    let clients: Vec<_> = (0..4)
        .map(|index| {
            let server = Agent::new(fixture.config.clone());
            std::thread::spawn(move || {
                server
                    .execute(
                        "bulk_tag",
                        json!({"game_id": GAME, "ids": [A], "add": [format!("tag-{index}")]}),
                    )
                    .unwrap();
            })
        })
        .collect();
    for client in clients {
        client.join().unwrap();
    }
    assert_eq!(
        list_notes::load(&fixture.config, GAME).mods[A].tags.len(),
        4
    );
}

#[test]
fn changed_instance_paths_cannot_redirect_an_unsaved_draft() {
    let fixture = Fixture::new();
    fixture.call("set_active", json!({"ids": [A], "active": true}));
    let original = fs::read(&fixture.active).unwrap();
    let mut settings = settings::load(&fixture.config, GAME);
    settings.config_dir = Some(fixture.root.join("other-config"));
    settings::save(&fixture.config, GAME, &settings).unwrap();
    assert!(
        fixture
            .server
            .execute("save", json!({"game_id": GAME}))
            .is_err()
    );
    assert_eq!(fs::read(&fixture.active).unwrap(), original);
    assert!(!fixture.root.join("other-config").exists());
}

#[test]
fn user_rules_are_reloaded_and_shared_with_the_app() {
    use oxisort_core::{ExtraRelations, RuleSet};
    let fixture = Fixture::new();
    fixture.call(
        "set_active",
        json!({"ids": [A, "ludeon.rimworld"], "active": true}),
    );
    let mut rules = RuleSet::default();
    rules.relations.insert(
        A.into(),
        ExtraRelations {
            incompatible_with: vec![B.into()],
            ..Default::default()
        },
    );
    crate::user_rules::save(&fixture.config, GAME, &rules).unwrap();
    let result = fixture.call("validate", json!({}));
    assert!(
        result["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue.to_string().contains("Incompatible"))
    );
    assert_eq!(
        fixture.call("sort", json!({}))["active"][0],
        "ludeon.rimworld"
    );
}

#[test]
fn missing_active_ids_can_be_removed_and_a_missing_game_file_is_only_created_by_save() {
    let fixture = Fixture::new();
    fs::write(&fixture.active, xml(&["missing.mod"])).unwrap();
    fixture.call(
        "set_active",
        json!({"ids": ["missing.mod"], "active": false}),
    );
    assert_eq!(fixture.call("save", json!({}))["active"], json!([]));
    fs::remove_file(&fixture.active).unwrap();
    fixture.call("list_mods", json!({"refresh": true}));
    fixture.call("set_active", json!({"ids": [A], "active": true}));
    fixture.call(
        "search_files",
        json!({"query": "Fixture", "scope": "config"}),
    );
    assert!(!fixture.active.exists());
    fixture.call("save", json!({}));
    assert!(fixture.active.exists());
}

fn search_fixture() -> Fixture {
    let fixture = Fixture::new();
    write_search_file(
        &fixture,
        "game/Mods/A/Defs/search.xml",
        "Gun_Revolver\nneedle.a\nGUN_REVOLVER",
    );
    write_search_file(
        &fixture,
        "game/Mods/B/Defs/search.xml",
        "Gun_Revolver\nneedle.b",
    );
    write_search_file(&fixture, "game-config/settings.xml", "Gun_Revolver");
    fixture
}

fn write_search_file(fixture: &Fixture, file: &str, text: &str) {
    let path = fixture.root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn assert_disk_path(actual: &Value, expected: PathBuf) {
    assert_eq!(Path::new(actual.as_str().unwrap()), expected);
}

#[test]
fn mod_contexts_include_the_scanned_disk_paths() {
    let fixture = Fixture::new();
    let listing = fixture.call("list_mods", json!({}));
    for (id, folder) in [
        (A, "Mods/A"),
        (B, "Mods/B"),
        ("ludeon.rimworld", "Data/Core"),
    ] {
        let expected = fixture.root.join("game").join(folder);
        let listed = listing["mods"]
            .as_array()
            .unwrap()
            .iter()
            .find(|found| found["id"] == id)
            .unwrap();
        let detail = fixture.call("get_mod", json!({"id": id}));
        assert_disk_path(&listed["path"], expected.clone());
        assert_disk_path(&detail["mod"]["path"], expected.clone());
        assert_disk_path(&detail["details"]["path"], expected);
    }
}

#[test]
fn search_text_is_literal_and_returns_mod_file_line_and_preview() {
    let fixture = search_fixture();
    let result = fixture.call("search_files", json!({"query": "needle."}));
    assert_eq!(result["total"], 2);
    let hit = &result["hits"][0];
    assert_eq!(hit["mod_id"], A);
    assert_eq!(hit["mod_name"], format!("Test {A}"));
    assert_eq!(hit["file"], "Defs/search.xml");
    assert_eq!(hit["line"], 2);
    assert_eq!(hit["preview"], "needle.a");
    assert_disk_path(
        &hit["path"],
        fixture.root.join("game/Mods/A/Defs/search.xml"),
    );
    assert_eq!(
        fixture.call("search_files", json!({"query": "needleX"}))["total"],
        0
    );
    assert_eq!(
        fixture.call("search_files", json!({"query": "gun_revolver"}))["total"],
        3
    );
    assert_eq!(
        fixture.call(
            "search_files",
            json!({
                "query": "GUN_REVOLVER", "case_sensitive": true,
            })
        )["total"],
        1
    );
}

#[test]
fn search_regex_matches_patterns_and_reports_invalid_expressions() {
    let fixture = search_fixture();
    let result = fixture.call(
        "search_files",
        json!({"query": r"^needle\.[ab]$", "regex": true}),
    );
    assert_eq!(result["total"], 2);
    let error = fixture
        .server
        .execute(
            "search_files",
            json!({
                "game_id": GAME, "query": "(", "regex": true,
            }),
        )
        .unwrap_err();
    assert!(format!("{error:?}").contains("Invalid regular expression"));
    assert!(
        fixture
            .server
            .execute(
                "search_files",
                json!({
                    "game_id": GAME, "query": "",
                })
            )
            .is_err()
    );
}

#[test]
fn search_scopes_follow_the_connections_draft_and_separate_game_config() {
    let fixture = search_fixture();
    let original = fs::read(&fixture.active).unwrap();
    for (scope, total) in [("all", 3), ("active", 1), ("inactive", 2), ("config", 1)] {
        let result = fixture.call(
            "search_files",
            json!({"query": "Gun_Revolver", "scope": scope}),
        );
        assert_eq!(result["total"], total, "scope: {scope}");
        if scope == "config" {
            assert!(result["hits"][0]["mod_id"].is_null());
            assert!(result["hits"][0]["mod_name"].is_null());
            assert_disk_path(
                &result["hits"][0]["path"],
                fixture.root.join("game-config/settings.xml"),
            );
        }
    }
    fixture.call("set_active", json!({"ids": [A], "active": true}));
    fixture.call("set_active", json!({"ids": [B], "active": false}));
    assert_eq!(
        fixture.call(
            "search_files",
            json!({"query": "Gun_Revolver", "scope": "active"})
        )["total"],
        2
    );
    assert_eq!(
        fixture.call(
            "search_files",
            json!({"query": "Gun_Revolver", "scope": "inactive"})
        )["total"],
        1
    );
    assert_eq!(fs::read(&fixture.active).unwrap(), original);
}

fn filtered_search_fixture() -> Fixture {
    let fixture = Fixture::new();
    for file in [
        "Defs/search.xml",
        "Languages/English/search.xml",
        ".git/config",
        "Source/search.cs",
        "Textures/search.txt",
        "notes.txt",
    ] {
        write_search_file(&fixture, &format!("game/Mods/A/{file}"), "filtered-marker");
    }
    fixture
}

#[test]
fn search_reuses_every_app_file_filter() {
    let fixture = filtered_search_fixture();
    assert_eq!(
        fixture.call("search_files", json!({"query": "filtered-marker"}))["total"],
        6
    );
    assert_eq!(
        fixture.call(
            "search_files",
            json!({"query": "filtered-marker", "data_files_only": true})
        )["total"],
        2
    );
    for flag in [
        "skip_translations",
        "skip_git",
        "skip_source",
        "skip_textures",
    ] {
        let mut args = json!({"query": "filtered-marker"});
        args[flag] = json!(true);
        assert_eq!(
            fixture.call("search_files", args)["total"],
            5,
            "filter: {flag}"
        );
    }
    let result = fixture.call(
        "search_files",
        json!({
            "query": "filtered-marker", "data_files_only": true, "skip_translations": true,
            "skip_git": true, "skip_source": true, "skip_textures": true,
        }),
    );
    assert_eq!(result["total"], 1);
    assert_eq!(result["hits"][0]["file"], "Defs/search.xml");
}

#[test]
fn search_pages_are_stable_and_stop_after_the_last_match() {
    let fixture = search_fixture();
    let all = fixture.call("search_files", json!({"query": "Gun_Revolver"}));
    for offset in 0..3 {
        let result = fixture.call(
            "search_files",
            json!({"query": "Gun_Revolver", "offset": offset, "limit": 1}),
        );
        assert_eq!(result["hits"], json!([all["hits"][offset]]));
        assert_eq!(result["total"], 3);
        assert_eq!(
            result["next_offset"],
            if offset < 2 {
                json!(offset + 1)
            } else {
                Value::Null
            }
        );
        assert_eq!(result["truncated"], false);
    }
    let empty = fixture.call(
        "search_files",
        json!({"query": "Gun_Revolver", "offset": usize::MAX}),
    );
    assert_eq!(empty["hits"], json!([]));
    assert!(empty["next_offset"].is_null());
}

#[test]
fn search_caps_pages_and_reports_the_engines_result_limit() {
    let fixture = Fixture::new();
    let cap = crate::file_search::MAX_HITS as usize;
    write_search_file(
        &fixture,
        "game/Mods/A/Defs/limit.xml",
        &"limit-marker\n".repeat(cap + 1),
    );
    let first = fixture.call("search_files", json!({"query": "limit-marker"}));
    assert_eq!(first["hits"].as_array().unwrap().len(), 50);
    assert_eq!(first["total"], cap);
    assert_eq!(first["result_limit"], cap);
    assert_eq!(first["truncated"], true);
    let wide = fixture.call(
        "search_files",
        json!({"query": "limit-marker", "limit": 10000}),
    );
    assert_eq!(wide["hits"].as_array().unwrap().len(), 200);
    let last = fixture.call(
        "search_files",
        json!({"query": "limit-marker", "offset": cap - 1}),
    );
    assert_eq!(last["hits"].as_array().unwrap().len(), 1);
    assert_eq!(last["hits"][0]["line"], cap);
    assert!(last["next_offset"].is_null());
    assert_eq!(last["truncated"], true);
}

#[test]
fn a_draft_is_kept_on_disk_between_separate_processes_until_it_is_saved() {
    let fixture = Fixture::new();
    let original = fs::read(&fixture.active).unwrap();
    let process = || Agent::new(fixture.config.clone());
    let game = |args: Value| {
        let mut args = args;
        args["game_id"] = json!(GAME);
        args
    };
    process()
        .execute_persisted("set_active", game(json!({"ids": [A], "active": true})))
        .unwrap();
    let status = process()
        .execute_persisted("status", game(json!({})))
        .unwrap();
    assert_eq!(status["unsaved"], true);
    assert_eq!(status["active"], json!([B, A]));
    assert!(fixture.config.join(GAME).join("agent-draft.json").exists());
    assert_eq!(fs::read(&fixture.active).unwrap(), original);
    process()
        .execute_persisted("save", game(json!({})))
        .unwrap();
    assert!(!fixture.config.join(GAME).join("agent-draft.json").exists());
    assert_ne!(fs::read(&fixture.active).unwrap(), original);
    let status = process()
        .execute_persisted("status", game(json!({})))
        .unwrap();
    assert_eq!(status["unsaved"], false);
}

#[test]
fn discarding_a_draft_starts_again_from_the_saved_list() {
    let fixture = Fixture::new();
    let process = || Agent::new(fixture.config.clone());
    let args = json!({"game_id": GAME, "ids": [A], "active": true});
    process().execute_persisted("set_active", args).unwrap();
    let discarded = process()
        .execute_persisted("discard", json!({"game_id": GAME}))
        .unwrap();
    assert_eq!(discarded, json!({"active": [B], "unsaved": false}));
    assert!(!fixture.config.join(GAME).join("agent-draft.json").exists());
}

#[test]
fn testing_the_list_without_the_probe_mod_installed_is_refused_without_launching_the_game() {
    let fixture = Fixture::new();
    let result = fixture
        .server
        .execute("test_list", json!({ "game_id": GAME }));
    assert!(matches!(
        result,
        Err(crate::error::CommandError::ProbeModMissing(id)) if id == "akseleron.agentbridge"
    ));
    assert!(!fixture.config.join(GAME).join("list-test").exists());
}

/// Each refusal names the bad input, so it came before the Steam helper was looked for.
#[test]
fn workshop_tools_refuse_items_that_are_not_on_the_workshop_before_asking_steam() {
    let fixture = Fixture::new();
    for (tool, args, refusal) in [
        (
            "workshop_subscribe",
            json!({ "ids": ["11", "abc"] }),
            "abc isn't a Workshop item id",
        ),
        (
            "workshop_unsubscribe",
            json!({ "ids": [A] }),
            "isn't a Workshop mod",
        ),
        (
            "export_collection",
            json!({ "title": "Pack", "description": "", "visibility": "private" }),
            "no Workshop mods",
        ),
    ] {
        let mut args = args;
        args["game_id"] = json!(GAME);
        let result = fixture.server.execute(tool, args);
        assert!(
            matches!(&result, Err(crate::error::CommandError::Unavailable(message)) if message.contains(refusal)),
            "{tool}: {result:?}"
        );
    }
    assert!(
        !fixture
            .config
            .join(GAME)
            .join("workshop-collection.json")
            .exists()
    );
}

#[test]
fn validate_names_the_active_mods_that_are_not_installed() {
    let fixture = Fixture::new();
    fs::write(&fixture.active, xml(&[A, "test.mod.gone", B])).unwrap();
    let validation = fixture.call("validate", json!({}));
    assert_eq!(validation["not_installed"], json!(["test.mod.gone"]));
}

#[test]
fn validate_names_the_mod_a_workshop_item_now_ships_instead() {
    let fixture = Fixture::new();
    let item = fixture.root.join("game/Mods/A/About/PublishedFileId.txt");
    fs::write(item, "1000000001").unwrap();
    let seen = json!({ "scans": 1, "mods": {
        "test.mod.gone": { "item": "1000000001", "first": 1, "last": 1 },
    } });
    fs::create_dir_all(fixture.config.join(GAME)).unwrap();
    fs::write(
        fixture.config.join(GAME).join("workshop_items.json"),
        seen.to_string(),
    )
    .unwrap();
    fs::write(&fixture.active, xml(&["test.mod.gone", B])).unwrap();
    let validation = fixture.call("validate", json!({}));
    assert_eq!(
        validation["renamed"],
        json!([{ "from": "test.mod.gone", "to": A }])
    );
}
