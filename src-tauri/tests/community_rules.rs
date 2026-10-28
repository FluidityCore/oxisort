//! Cached community rules: missing, valid and corrupt cache files.

use std::path::{Path, PathBuf};

use oxisort_lib::community_rules;
use oxisort_lib::database_source::{self, Database, DatabaseSource};
use oxisort_lib::error::CommandError;
use oxisort_lib::settings::{self, GameSettings};
use oxisort_rimworld::RimWorld;

fn temp_config_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxisort-rules-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn write_cache(dir: &Path, text: &str) {
    std::fs::create_dir_all(dir.join("rimworld")).expect("create dir");
    std::fs::write(dir.join("rimworld").join("community-rules.json"), text).expect("write");
}

#[test]
fn no_cache_means_no_rules() {
    let dir = temp_config_dir("missing");
    let loaded = community_rules::load(&dir, "rimworld", &RimWorld).expect("no error");
    assert!(loaded.is_none());
}

#[test]
fn cached_rules_are_parsed_by_the_adapter() {
    let dir = temp_config_dir("valid");
    write_cache(
        &dir,
        r#"{ "rules": { "test.mod.a": { "loadAfter": { "test.mod.b": {} } },
                         "test.mod.z": { "loadBottom": { "value": true } } } }"#,
    );
    let (rules, downloaded_at) = community_rules::load(&dir, "rimworld", &RimWorld)
        .expect("no error")
        .expect("rules cached");
    assert_eq!(rules.relations["test.mod.a"].load_after, ["test.mod.b"]);
    assert_eq!(community_rules::mod_count(&rules), 2);
    assert!(downloaded_at > 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_corrupt_cache_is_an_error() {
    let dir = temp_config_dir("corrupt");
    write_cache(&dir, "{ not json");
    assert!(community_rules::load(&dir, "rimworld", &RimWorld).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn local_source_updates_the_same_cache() {
    let dir = temp_config_dir("local-source");
    std::fs::create_dir_all(&dir).expect("create dir");
    let source = dir.join("rules.json");
    std::fs::write(
        &source,
        r#"{"rules":{"test.mod.a":{"loadTop":{"value":true}}}}"#,
    )
    .expect("write source");
    let settings = GameSettings {
        community_rules_source: DatabaseSource::File(source),
        ..GameSettings::default()
    };
    settings::save(&dir, "rimworld", &settings).expect("save settings");
    let rules = community_rules::update(&dir, "rimworld", &RimWorld).expect("update");
    assert_eq!(community_rules::mod_count(&rules), 1);
    assert!(dir.join("rimworld/community-rules.json").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn invalid_sources_report_clear_errors() {
    let invalid_url = DatabaseSource::Url("file:///rules.json".into());
    assert!(matches!(
        database_source::validate(Database::CommunityRules, &invalid_url, &RimWorld),
        Err(CommandError::Unavailable(message)) if message.contains("http://")
    ));
    let missing = DatabaseSource::File(PathBuf::from("missing-rules.json"));
    assert!(matches!(
        database_source::validate(Database::CommunityRules, &missing, &RimWorld),
        Err(CommandError::File(message)) if message.contains("missing-rules.json")
    ));
    let dir = temp_config_dir("invalid-file");
    std::fs::create_dir_all(&dir).expect("create dir");
    let source = dir.join("rules.json");
    std::fs::write(&source, "not json").expect("write source");
    assert!(matches!(
        database_source::validate(
            Database::CommunityRules,
            &DatabaseSource::File(source),
            &RimWorld
        ),
        Err(CommandError::File(_))
    ));
    let _ = std::fs::remove_dir_all(&dir);
}
