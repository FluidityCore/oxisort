use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use super::McpServer;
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
    server: McpServer,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "oxisort-mcp-{}-{}",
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
        let server = McpServer::new(config.clone());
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
    assert!(format!("{error:?}").contains("refresh:true"));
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
    let other = McpServer::new(fixture.config.clone());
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
fn instances_sharing_paths_can_save_independent_mcp_drafts() {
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
            let server = McpServer::new(fixture.config.clone());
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
    assert!(!fixture.active.exists());
    fixture.call("save", json!({}));
    assert!(fixture.active.exists());
}

#[test]
fn mcp_client_discovers_and_calls_tools_over_the_protocol() {
    use rmcp::{ServiceExt, model::CallToolRequestParams};
    let fixture = Fixture::new();
    let server = fixture.server.clone();
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (server_io, client_io) = tokio::io::duplex(16384);
        let serving = tokio::spawn(async move { server.serve(server_io).await.unwrap() });
        let client = ().serve(client_io).await.unwrap();
        let service = serving.await.unwrap();
        let tools = client.list_all_tools().await.unwrap();
        assert_eq!(tools.len(), 9);
        let request = CallToolRequestParams::new("list_mods")
            .with_arguments(json!({"game_id": GAME}).as_object().unwrap().clone());
        let result = client.call_tool(request).await.unwrap();
        assert_eq!(result.structured_content.unwrap()["total"], 3);
        let request = CallToolRequestParams::new("set_mod_note").with_arguments(
            json!({"game_id": GAME, "id": A, "tags": ["wire"]})
                .as_object()
                .unwrap()
                .clone(),
        );
        assert_ne!(
            client.call_tool(request).await.unwrap().is_error,
            Some(true)
        );
        client.cancel().await.unwrap();
        service.waiting().await.unwrap();
    });
    assert_eq!(
        list_notes::load(&fixture.config, GAME).mods[A].tags,
        ["wire"]
    );
}
