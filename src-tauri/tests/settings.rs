//! Per-game settings round-trip through `<config dir>/<game_id>/settings.json`.

use std::path::PathBuf;

use oxisort_lib::appearance::{
    Appearance, BackdropStrength, ColorTheme, Corners, Density, FontFamily, FontSize, ThemeMode,
    UiScale,
};
use oxisort_lib::database_source::{Database, DatabaseSource};
use oxisort_lib::settings::{self, AppSettings, GameSettings};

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
        launch_via_steam: true,
        launch_args: r#"-savedatafolder="C:\My Saves""#.to_string(),
        ..GameSettings::default()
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

#[test]
fn settings_saved_before_launch_options_still_load() {
    let dir = temp_config_dir("old-file");
    std::fs::create_dir_all(dir.join("rimworld")).expect("create dir");
    let old = r#"{ "game_dir": "D:\\Games\\RimWorld" }"#;
    std::fs::write(dir.join("rimworld").join("settings.json"), old).expect("write");

    let loaded = settings::load(&dir, "rimworld");

    assert_eq!(loaded.game_dir, Some(PathBuf::from(r"D:\Games\RimWorld")));
    assert!(!loaded.launch_via_steam);
    assert!(loaded.launch_args.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_interface_language_is_saved_and_defaults_to_the_system_one() {
    let dir = temp_config_dir("language");
    assert_eq!(settings::load_app(&dir).language, None);

    let spanish = AppSettings {
        language: Some("es".into()),
        ..AppSettings::default()
    };
    settings::save_app(&dir, &spanish).expect("save app settings");

    assert_eq!(settings::load_app(&dir).language.as_deref(), Some("es"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn app_settings_saved_before_the_language_still_load() {
    let dir = temp_config_dir("app-old-file");
    std::fs::create_dir_all(&dir).expect("create dir");
    std::fs::write(
        dir.join("app.json"),
        r#"{ "check_updates_on_start": false }"#,
    )
    .expect("write");

    let loaded = settings::load_app(&dir);

    assert!(!loaded.check_updates_on_start);
    assert_eq!(loaded.language, None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_dependency_review_is_on_until_the_game_skips_it() {
    let dir = temp_config_dir("skip-dependency-review");
    assert!(!settings::load(&dir, "rimworld").skip_dependency_review);

    let skipped = GameSettings {
        skip_dependency_review: true,
        ..GameSettings::default()
    };
    settings::save(&dir, "rimworld", &skipped).expect("save settings");

    assert!(settings::load(&dir, "rimworld").skip_dependency_review);
    assert!(!settings::load(&dir, "othergame").skip_dependency_review);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn alternative_dependencies_count_until_the_game_ignores_them() {
    let dir = temp_config_dir("alternative-dependencies");
    assert!(!settings::load(&dir, "rimworld").ignore_alternative_dependencies);

    let ignoring = GameSettings {
        ignore_alternative_dependencies: true,
        ..GameSettings::default()
    };
    settings::save(&dir, "rimworld", &ignoring).expect("save settings");

    assert!(settings::load(&dir, "rimworld").ignore_alternative_dependencies);
    assert!(!settings::load(&dir, "othergame").ignore_alternative_dependencies);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_last_save_comparison_is_off_until_the_game_turns_it_on() {
    let dir = temp_config_dir("compare-last-save");
    assert!(!settings::load(&dir, "rimworld").compare_last_save);

    let on = GameSettings {
        compare_last_save: true,
        ..GameSettings::default()
    };
    settings::save(&dir, "rimworld", &on).expect("save settings");

    assert!(settings::load(&dir, "rimworld").compare_last_save);
    assert!(!settings::load(&dir, "othergame").compare_last_save);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_recent_update_window_keeps_the_default_until_the_game_sets_it() {
    let dir = temp_config_dir("recent-update-days");
    assert_eq!(settings::load(&dir, "rimworld").recent_update_days, None);

    let set = GameSettings {
        recent_update_days: Some(14),
        ..GameSettings::default()
    };
    settings::save(&dir, "rimworld", &set).expect("save settings");

    assert_eq!(
        settings::load(&dir, "rimworld").recent_update_days,
        Some(14)
    );
    assert_eq!(settings::load(&dir, "othergame").recent_update_days, None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_community_rules_source_saved_before_the_other_databases_still_loads() {
    let dir = temp_config_dir("old-rules-source");
    std::fs::create_dir_all(dir.join("rimworld")).expect("create dir");
    let old =
        r#"{ "community_rules_source": { "kind": "url", "value": "https://example.com/r.json" } }"#;
    std::fs::write(dir.join("rimworld").join("settings.json"), old).expect("write");

    let loaded = settings::load(&dir, "rimworld");

    assert_eq!(
        loaded.source(Database::CommunityRules),
        &DatabaseSource::Url("https://example.com/r.json".into())
    );
    for database in [
        Database::Catalog,
        Database::Replacements,
        Database::NoVersionWarning,
    ] {
        assert_eq!(loaded.source(database), &DatabaseSource::Default);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_database_keeps_its_own_source() {
    let dir = temp_config_dir("database-sources");
    let mut chosen = GameSettings::default();
    chosen.set_source(
        Database::Catalog,
        DatabaseSource::File(PathBuf::from("db.json")),
    );
    chosen.set_source(
        Database::Replacements,
        DatabaseSource::Url("https://example.com/u".into()),
    );
    settings::save(&dir, "rimworld", &chosen).expect("save settings");

    assert_eq!(settings::load(&dir, "rimworld"), chosen);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn updating_the_databases_on_start_is_off_until_turned_on() {
    let dir = temp_config_dir("update-on-start");
    assert!(!settings::load_app(&dir).update_databases_on_start);

    let on = AppSettings {
        update_databases_on_start: true,
        ..AppSettings::default()
    };
    settings::save_app(&dir, &on).expect("save app settings");

    assert!(settings::load_app(&dir).update_databases_on_start);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_appearance_is_saved_and_defaults_to_how_the_app_always_looked() {
    let dir = temp_config_dir("appearance");
    assert_eq!(settings::load_app(&dir).appearance, Appearance::default());

    let chosen = Appearance {
        theme_mode: ThemeMode::Dark,
        color_theme: ColorTheme::Rose,
        font_family: FontFamily::Mono,
        font_size: FontSize::Large,
        ui_scale: UiScale::P125,
        density: Density::Compact,
        corners: Corners::Round,
        game_backdrop: true,
        backdrop_strength: BackdropStrength::Strong,
        reduce_motion: true,
        custom_accent: "#123abc".into(),
    };
    let saved = AppSettings {
        appearance: chosen.clone(),
        ..AppSettings::default()
    };
    settings::save_app(&dir, &saved).expect("save app settings");

    assert_eq!(settings::load_app(&dir).appearance, chosen);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_partly_saved_appearance_keeps_the_defaults_for_the_rest() {
    let dir = temp_config_dir("appearance-partial");
    std::fs::create_dir_all(&dir).expect("create dir");
    std::fs::write(
        dir.join("app.json"),
        r#"{ "appearance": { "theme_mode": "light", "font_size": "extra_large" } }"#,
    )
    .expect("write");

    let loaded = settings::load_app(&dir).appearance;

    assert_eq!(loaded.theme_mode, ThemeMode::Light);
    assert_eq!(loaded.font_size, FontSize::ExtraLarge);
    assert_eq!(loaded.color_theme, ColorTheme::Default);
    assert_eq!(loaded.font_family, FontFamily::Default);
    assert_eq!(loaded.ui_scale, UiScale::P100);
    assert_eq!(loaded.density, Density::Comfortable);
    assert_eq!(loaded.corners, Corners::Rounded);
    assert!(!loaded.game_backdrop && !loaded.reduce_motion);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_newer_color_themes_load_from_their_snake_case_names() {
    let dir = temp_config_dir("appearance-themes");
    std::fs::create_dir_all(&dir).expect("create dir");
    std::fs::write(
        dir.join("app.json"),
        r#"{ "appearance": { "color_theme": "contrast" } }"#,
    )
    .expect("write");

    assert_eq!(
        settings::load_app(&dir).appearance.color_theme,
        ColorTheme::Contrast
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn start_on_games_screen_round_trips_and_old_settings_default_to_false() {
    let dir = temp_config_dir("start-on-games");
    assert!(!settings::load_app(&dir).start_on_games_screen);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("app.json"), r#"{"watch_mod_folders":true}"#).unwrap();
    assert!(!settings::load_app(&dir).start_on_games_screen);
    for enabled in [true, false] {
        let current = AppSettings {
            start_on_games_screen: enabled,
            ..settings::load_app(&dir)
        };
        settings::save_app(&dir, &current).unwrap();
        let loaded = settings::load_app(&dir);
        assert_eq!(loaded.start_on_games_screen, enabled);
        assert!(loaded.watch_mod_folders);
    }
    let _ = std::fs::remove_dir_all(&dir);
}
