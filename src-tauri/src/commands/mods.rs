use std::path::{Path, PathBuf};

use oxisort_core::{
    GameAdapter, GamePaths, Issue, RuleSet, ScanIssue, ScanIssueKind, ScanReport, sort,
    validate_with_versions,
};
use serde::Serialize;
use tauri::State;

use crate::commands::history as history_commands;
use crate::community_rules::{self, CommunityRules};
use crate::error::CommandError;
use crate::history;
use crate::ignored_issues;
use crate::no_version_warning;
use crate::state::{AppState, LoadedGame};
use crate::user_rules;
use crate::workshop_items::{self, RenamedMod};
use crate::{mod_copies, settings};

#[derive(Debug, Serialize, specta::Type)]
pub struct ScanResult {
    pub paths: GamePaths,
    pub game_version: Option<String>,
    pub report: ScanReport,
    /// This instance's active list in load order, or `None` if it doesn't
    /// exist yet (saving creates it).
    pub active: Option<Vec<String>>,
    /// Downloaded community rules, limited to the installed mods.
    pub community_rules: Option<CommunityRules>,
    /// Active mods that aren't installed because their Workshop item now
    /// ships them under another id.
    pub renamed: Vec<RenamedMod>,
}

#[tauri::command]
#[specta::specta]
pub fn detect_paths(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<GamePaths, CommandError> {
    Ok(state.adapter(&game_id)?.detect_paths()?)
}

/// Finds the game (manual folder or auto-detect), scans its mods and reads
/// its active list and cached community rules off the main thread.
#[tauri::command]
#[specta::specta]
pub async fn scan_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<ScanResult, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let game_settings = settings::load(&state.config_dir, &game_id);
    let base = state.config_dir.clone();
    let id = game_id.clone();
    let (result, rules) = tauri::async_runtime::spawn_blocking(move || {
        load(adapter.as_ref(), &game_settings, &base, &id)
    })
    .await
    .map_err(|error| {
        log::error!("{game_id}: the scan task failed: {error}");
        CommandError::Internal(error.to_string())
    })??;
    let game = LoadedGame {
        paths: result.paths.clone(),
        mods: result.report.mods.clone(),
        version: result.game_version.clone(),
        rules,
    };
    state.store(&game_id, game)?;
    Ok(result)
}

/// Returns `active_ids` in a valid load order, community and user rules included.
#[tauri::command]
#[specta::specta]
pub fn sort_mods(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<Vec<String>, CommandError> {
    sort_order(&state, &game_id, &active_ids)
}

pub(crate) fn sort_order(
    state: &AppState,
    game_id: &str,
    active_ids: &[String],
) -> Result<Vec<String>, CommandError> {
    let adapter = state.adapter(game_id)?;
    let fixed = state.with_game(game_id, |game| {
        crate::game_order::apply(adapter.as_ref(), &game.mods, active_ids)
    })?;
    if let Some(order) = fixed {
        return Ok(order);
    }
    let base = adapter.sort_rules();
    let (active, rules) = state.with_game(game_id, |game| {
        (game.select_with_rules(active_ids), game.sort_rules(base))
    })?;
    let order = sort(&active, &rules)?;
    Ok(order.into_iter().map(|id| id.id).collect())
}

#[tauri::command]
#[specta::specta]
pub fn validate_mods(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<Vec<Issue>, CommandError> {
    validate_order(&state, &game_id, &active_ids)
}

pub(crate) fn validate_order(
    state: &AppState,
    game_id: &str,
    active_ids: &[String],
) -> Result<Vec<Issue>, CommandError> {
    let use_alternatives = use_alternatives(state, game_id);
    let adapter = state.adapter(game_id)?;
    let (mut issues, active, paths) = state.with_game(game_id, |game| {
        let active = game.select_with_rules(active_ids);
        let mut issues = validate_with_versions(
            &active,
            &game.mods,
            game.version.as_deref(),
            use_alternatives,
            &|installed, required| adapter.compare_versions(installed, required),
        );
        if let Some(version) = &game.version {
            issues.extend(adapter.additional_version_issues(&active, version));
        }
        (issues, active, game.paths.clone())
    })?;
    // Reads files, so it runs outside the lock.
    issues.extend(adapter.install_issues(&paths, &active));
    let ignored = ignored_issues::load(&state.config_dir, game_id);
    let issues = ignored_issues::without_ignored(issues, &ignored);
    Ok(without_listed_versions(state, game_id, issues))
}

/// `issues` without the version warnings the downloaded No Version Warning
/// list silences. Without the list, or if it can't be read, nothing is dropped.
fn without_listed_versions(state: &AppState, game_id: &str, issues: Vec<Issue>) -> Vec<Issue> {
    let Ok(adapter) = state.adapter(game_id) else {
        return issues;
    };
    match no_version_warning::load(&state.config_dir, game_id, adapter.as_ref()) {
        Ok(Some((listed, _))) => no_version_warning::without_listed(issues, &listed),
        _ => issues,
    }
}

/// Ids of installed mods outside `active_ids` that the list requires,
/// directly or through each other. Community rules add no requirements, so
/// they don't matter here.
#[tauri::command]
#[specta::specta]
pub fn inactive_dependencies(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<Vec<String>, CommandError> {
    let use_alternatives = use_alternatives(&state, &game_id);
    state.with_game(&game_id, |game| {
        oxisort_core::inactive_dependencies(&game.select(&active_ids), &game.mods, use_alternatives)
    })
}

/// Whether the game's settings let alternatives satisfy a requirement.
fn use_alternatives(state: &AppState, game_id: &str) -> bool {
    !settings::load(&state.config_dir, game_id).ignore_alternative_dependencies
}

/// Writes `active_ids` as the game's active list, then adds it to the history.
/// The game creates that list if it never did. It takes mod ids and nothing
/// else: dividers and notes live in Oxisort's own config.
#[tauri::command]
#[specta::specta]
pub fn save_active(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<(), CommandError> {
    write_active_list(&state, &game_id, &active_ids)
}

/// Returns the migration notice once per instance, after a successful scan, only
/// while another instance of the game shares the game's config folder.
#[tauri::command]
#[specta::specta]
pub async fn take_active_list_notice(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<bool, CommandError> {
    let adapter = state.adapter(&game_id)?;
    let base = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if !crate::active_list::shares_config(&base, adapter.as_ref(), &game_id) {
            return Ok(false);
        }
        crate::active_list::take_notice(&base, &game_id)
    })
    .await
    .map_err(|error| CommandError::Internal(error.to_string()))?
}

fn write_active_list(
    state: &AppState,
    game_id: &str,
    active_ids: &[String],
) -> Result<(), CommandError> {
    write_locked(state, game_id, active_ids, false)
}

/// Saves like `save_active`, but a game file that can't be parsed is kept as a
/// backup and created again. The UI calls it only after the user agreed.
#[tauri::command]
#[specta::specta]
pub fn regenerate_active(
    state: State<'_, AppState>,
    game_id: String,
    active_ids: Vec<String>,
) -> Result<(), CommandError> {
    write_locked(&state, &game_id, &active_ids, true)
}

fn write_locked(
    state: &AppState,
    game_id: &str,
    active_ids: &[String],
    regenerate: bool,
) -> Result<(), CommandError> {
    let paths = state.with_game(game_id, |game| game.paths.clone())?;
    let _lock = active_lock(&paths)?;
    publish_active(state, game_id, active_ids, regenerate)
}

pub(crate) fn active_lock(paths: &GamePaths) -> Result<std::fs::File, CommandError> {
    crate::active_list::lock(paths)
}

pub(crate) fn write_active_unlocked(
    state: &AppState,
    game_id: &str,
    active_ids: &[String],
) -> Result<(), CommandError> {
    publish_active(state, game_id, active_ids, false)
}

fn publish_active(
    state: &AppState,
    game_id: &str,
    active_ids: &[String],
    regenerate: bool,
) -> Result<(), CommandError> {
    let adapter = state.adapter(game_id)?;
    let (paths, version, external_ids) = state.with_game(game_id, |game| {
        (
            game.paths.clone(),
            game.version.clone(),
            adapter.mod_list_ids(active_ids, &game.mods),
        )
    })?;
    let write = if regenerate {
        crate::active_list::regenerate_unlocked
    } else {
        crate::active_list::write_unlocked
    };
    write(
        &state.config_dir,
        game_id,
        adapter.as_ref(),
        &paths,
        &external_ids,
    )
    .inspect_err(|error| {
        log::error!(
            "{game_id}: couldn't save {} active mod(s) into {:?}: {error:?}",
            external_ids.len(),
            paths.config_dir
        );
    })?;
    log::debug!("{game_id}: saved {} active mod(s)", external_ids.len());
    // The game's file is already written: a history failure must not fail the save.
    let keep = history_commands::history_limit(&state.config_dir, game_id) as usize;
    if let Err(error) = history::record(
        &state.config_dir,
        game_id,
        version.as_deref(),
        active_ids,
        keep,
    ) {
        log::warn!("{game_id}: couldn't record the mod list history: {error:?}");
    }
    Ok(())
}

/// Uses the user's game folder when set, otherwise auto-detects.
pub(crate) fn load(
    adapter: &dyn GameAdapter,
    game_settings: &settings::GameSettings,
    base: &Path,
    game_id: &str,
) -> Result<(ScanResult, Option<RuleSet>), CommandError> {
    let paths = settings::resolve_paths(adapter, game_settings).inspect_err(|error| {
        log::error!("{game_id}: couldn't find the game to scan: {error:?}");
    })?;
    log::debug!("{game_id}: scanning {paths:?}");
    let mut report = adapter.scan_mods(&paths);
    adapter.cache_previews(&mut report.mods, &base.join(game_id).join("previews"));
    log_scan_issues(game_id, &report);
    let game_version = adapter.game_version(&paths);
    // Broken optional files shouldn't hide the mods: report them and go on.
    let active = load_active(base, game_id, adapter, &paths, &mut report);
    let rules = community_rules::load(base, game_id, adapter).unwrap_or_else(|error| {
        log::warn!("{game_id}: couldn't read the community rules: {error:?}");
        report
            .issues
            .push(issue(base.join(game_id), describe(&error)));
        None
    });
    let result = ScanResult {
        paths,
        game_version,
        renamed: workshop_items::update(base, game_id, active.as_deref(), &report.mods),
        community_rules: installed_rules(rules.as_ref(), &report.mods),
        report,
        active,
    };
    let user = user_rules::load(base, game_id);
    let effective = user_rules::effective(rules.map(|(rules, _)| rules), &user);
    Ok((result, effective))
}

/// The downloaded community `rules`, limited to the installed `mods`.
fn installed_rules(
    rules: Option<&(RuleSet, u64)>,
    mods: &[oxisort_core::Mod],
) -> Option<CommunityRules> {
    rules.map(|(rules, downloaded_at)| CommunityRules {
        downloaded_at: *downloaded_at,
        total_mods: community_rules::mod_count(rules),
        rules: rules.restricted_to(mods.iter().map(|m| m.id.id.as_str())),
    })
}

fn load_active(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    report: &mut ScanReport,
) -> Option<Vec<String>> {
    let active = crate::active_list::load(base, game_id, adapter, paths).unwrap_or_else(|error| {
        log::warn!("{game_id}: couldn't read the active mod list: {error:?}");
        report.issues.push(issue(
            paths.config_dir.clone().unwrap_or_default(),
            format!("{error:?}"),
        ));
        crate::active_list::saved(base, game_id)
            .ok()
            .flatten()
            .and_then(|own| own.ids)
            .map(|ids| crate::active_list::canonical_ids(adapter, &ids))
    });
    if let Ok(Some(own)) = crate::active_list::saved(base, game_id)
        && let Some(ids) = own.ids
    {
        mod_copies::apply_entries(adapter, &ids, &mut report.mods);
    }
    mod_copies::apply_saved(base, game_id, &mut report.mods);
    active.map(|ids| crate::game_order::apply(adapter, &report.mods, &ids).unwrap_or(ids))
}

/// Writes what the scan couldn't read, so a user report shows which folders failed.
fn log_scan_issues(game_id: &str, report: &ScanReport) {
    for found in &report.issues {
        log::warn!(
            "{game_id}: scan issue ({:?}) at {}: {}",
            found.kind,
            found.path.display(),
            found.message
        );
    }
    log::debug!("{game_id}: scanned {} mod(s)", report.mods.len());
}

fn issue(path: PathBuf, message: String) -> ScanIssue {
    ScanIssue {
        path,
        kind: ScanIssueKind::Failed,
        message,
    }
}

fn describe(error: &CommandError) -> String {
    format!("community rules: {error:?}")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::list_notes::{self, Divider};

    const GAME: &str = "rimworld";
    const MODS_CONFIG: &str = "<ModsConfigData>\n  <version>1.5</version>\n  <activeMods>\n    <li>a</li>\n  </activeMods>\n</ModsConfigData>\n";

    #[test]
    fn a_scan_that_cannot_find_the_game_is_logged_with_its_folder() {
        crate::test_support::capture_logs();
        let missing = std::env::temp_dir().join("oxisort-no-such-game-folder");
        let game_settings = settings::GameSettings {
            game_dir: Some(missing),
            ..settings::GameSettings::default()
        };
        let state = AppState::new(std::env::temp_dir().join("oxisort-scan-log"));
        let adapter = state.adapter(GAME).unwrap();
        let result = load(adapter.as_ref(), &game_settings, &state.config_dir, GAME);
        assert!(result.is_err());
        assert!(crate::test_support::logged(
            log::Level::Error,
            &[
                GAME,
                "couldn't find the game to scan",
                "oxisort-no-such-game-folder"
            ]
        ));
    }

    #[test]
    fn saving_the_list_writes_only_mod_ids_never_the_dividers() {
        let dir = std::env::temp_dir().join(format!("oxisort-save-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let config = dir.join("Config");
        fs::create_dir_all(&config).unwrap();
        fs::write(config.join("ModsConfig.xml"), MODS_CONFIG).unwrap();
        let state = AppState::new(dir.join("oxisort"));
        let paths = GamePaths {
            game_dir: dir.clone(),
            mod_roots: vec![],
            config_dir: Some(config.clone()),
        };
        let game = LoadedGame {
            paths: paths.clone(),
            mods: vec![],
            version: None,
            rules: None,
        };
        state.store(GAME, game).unwrap();
        let divider = Divider {
            id: "divider-1".into(),
            name: "Graphics".into(),
            after_mod_id: Some("a".into()),
        };
        list_notes::save_dividers(&state.config_dir, GAME, vec![divider]).unwrap();

        let ids = vec!["a".to_string(), "b".to_string()];
        write_active_list(&state, GAME, &ids).unwrap();

        let adapter = state.adapter(GAME).unwrap();
        assert_eq!(adapter.read_active(&paths).unwrap(), Some(ids));
        let written = fs::read_to_string(config.join("ModsConfig.xml")).unwrap();
        assert!(!written.contains("Graphics") && !written.contains("divider-1"));
        // The divider stays in Oxisort's own config.
        assert_eq!(list_notes::load(&state.config_dir, GAME).dividers.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn saving_without_the_games_own_list_creates_it() {
        let dir = std::env::temp_dir().join(format!("oxisort-save-new-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let state = AppState::new(dir.join("oxisort"));
        let paths = GamePaths {
            game_dir: dir.clone(),
            mod_roots: vec![],
            config_dir: Some(dir.join("Config")),
        };
        let game = LoadedGame {
            paths: paths.clone(),
            mods: vec![],
            version: None,
            rules: None,
        };
        state.store(GAME, game).unwrap();
        let adapter = state.adapter(GAME).unwrap();
        assert_eq!(adapter.read_active(&paths).unwrap(), None);

        let ids = vec!["a".to_string()];
        write_active_list(&state, GAME, &ids).unwrap();

        assert_eq!(adapter.read_active(&paths).unwrap(), Some(ids));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn chosen_copy_controls_sorting_and_validation() {
        let (state, _) = duplicate_state("rules");
        let active = vec![
            "ludeon.rimworld".into(),
            "test.mod.a".into(),
            "test.mod.workshop".into(),
        ];
        assert_eq!(
            sort_order(&state, GAME, &active).unwrap(),
            ["ludeon.rimworld", "test.mod.workshop", "test.mod.a"]
        );
        choose_fixture_copy(&state, "workshop");
        assert_eq!(sort_order(&state, GAME, &active).unwrap(), active);
        assert!(
            !validate_order(&state, GAME, &["test.mod.a".into()])
                .unwrap()
                .iter()
                .any(|issue| matches!(
                    issue.kind,
                    oxisort_core::IssueKind::MissingDependency { .. }
                ))
        );
        fs::remove_dir_all(state.config_dir.parent().unwrap()).unwrap();
    }

    #[test]
    fn saving_uses_the_game_id_of_the_chosen_copy() {
        let (state, paths) = duplicate_state("save");
        let ids = vec!["test.mod.a".into()];
        let config = paths.config_dir.as_ref().unwrap().join("ModsConfig.xml");
        for (source, expected) in [("workshop", "test.mod.a_steam"), ("local", "test.mod.a")] {
            choose_fixture_copy(&state, source);
            write_active_list(&state, GAME, &ids).unwrap();
            assert!(
                fs::read_to_string(&config)
                    .unwrap()
                    .contains(&format!("<li>{expected}</li>"))
            );
            assert_eq!(
                state.adapter(GAME).unwrap().read_active(&paths).unwrap(),
                Some(ids.clone())
            );
        }
        fs::remove_dir_all(state.config_dir.parent().unwrap()).unwrap();
    }

    fn choose_fixture_copy(state: &AppState, source: &str) {
        let path = state
            .with_game(GAME, |game| {
                game.mods
                    .iter()
                    .find(|found| found.id.id == "test.mod.a" && found.source == source)
                    .unwrap()
                    .path
                    .clone()
            })
            .unwrap();
        mod_copies::choose(state, GAME, "test.mod.a", &path).unwrap();
    }

    fn duplicate_state(name: &str) -> (AppState, GamePaths) {
        let base =
            std::env::temp_dir().join(format!("oxisort-save-copies-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let game_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld",
        );
        let game_settings = settings::GameSettings {
            game_dir: Some(game_dir),
            config_dir: Some(base.join("Config")),
            ..settings::GameSettings::default()
        };
        let state = AppState::new(base.join("oxisort"));
        let adapter = state.adapter(GAME).unwrap();
        let (result, rules) =
            load(adapter.as_ref(), &game_settings, &state.config_dir, GAME).unwrap();
        let paths = result.paths.clone();
        state
            .store(
                GAME,
                LoadedGame {
                    paths: paths.clone(),
                    mods: result.report.mods,
                    version: result.game_version,
                    rules,
                },
            )
            .unwrap();
        (state, paths)
    }
}
