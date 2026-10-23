//! Per-game settings round-trip through `<config dir>/<game_id>/settings.json`.

use std::path::PathBuf;

use oxisort_lib::settings::{self, GameSettings};

fn temp_config_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxisort-settings-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn missing_settings_fall_back_to_auto_detect() {
    let dir = temp_config_dir("missing");
    assert_eq!(settings::load(&dir, "rimworld"), GameSettings::default());
}

#[test]
fn saved_game_dir_is_loaded_back_per_game() {
    let dir = temp_config_dir("roundtrip");
    let chosen = GameSettings {
        game_dir: Some(PathBuf::from(r"D:\Games\RimWorld")),
    };
    settings::save(&dir, "rimworld", &chosen).expect("save settings");

    assert_eq!(settings::load(&dir, "rimworld"), chosen);
    assert_eq!(settings::load(&dir, "othergame"), GameSettings::default());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unreadable_settings_fall_back_to_defaults() {
    let dir = temp_config_dir("corrupt");
    std::fs::create_dir_all(dir.join("rimworld")).expect("create dir");
    std::fs::write(dir.join("rimworld").join("settings.json"), "{ not json").expect("write");
    assert_eq!(settings::load(&dir, "rimworld"), GameSettings::default());
    let _ = std::fs::remove_dir_all(&dir);
}
