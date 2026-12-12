mod active_list;
pub mod agent;
pub mod app_update;
pub mod appearance;
pub mod catalog;
mod commands;
pub mod community_rules;
pub mod database_source;
pub mod database_update;
pub mod dates;
pub mod diagnostic_log;
pub mod error;
pub mod external_editor;
mod file_lock;
pub mod file_search;
pub mod folder_stats;
mod folders;
mod game_order;
pub mod game_process;
pub mod game_windows;
pub mod github_mods;
pub mod github_releases;
pub mod history;
pub mod ignored_issues;
pub mod instance_import;
pub mod instances;
pub mod launch_options;
pub mod link_lists;
pub mod list_notes;
pub mod list_probe;
pub mod log_analysis;
pub mod log_watch;
pub mod logs;
pub mod memory;
pub mod mod_actions;
pub mod mod_copies;
pub mod mod_exchange;
pub mod mod_install;
pub mod mod_lists;
pub mod mod_patches;
pub mod mod_watch;
pub mod no_version_warning;
pub mod other_lists;
pub mod patch_sharing;
pub mod playtime;
pub mod portal;
pub mod portal_install;
pub mod privatebin;
pub mod process;
pub mod remote_db;
pub mod replacements;
pub mod running;
pub mod saves;
pub mod saves_backup;
pub mod separate_version;
pub mod settings;
pub mod shared_lists;
pub mod single_instance;
pub mod state;
pub mod steam_helper;
pub mod steam_utilities;
pub mod steam_workshop;
pub mod steamcmd;
#[cfg(test)]
mod test_support;
pub mod todds;
pub mod translations;
pub mod update_all;
mod url;
pub mod user_rules;
pub mod window_state;
pub mod workshop_acf;
pub mod workshop_browser;
pub mod workshop_collection;
pub mod workshop_downloads;
pub mod zip_archive;

use tauri::Manager;
use tauri_specta::{Builder, collect_commands};

use crate::commands::databases as database_commands;
use crate::commands::editor as editor_commands;
use crate::commands::github_mods as github_commands;
use crate::commands::list_probe as list_probe_commands;
use crate::commands::load_times as load_time_commands;
use crate::commands::mod_actions as mod_action_commands;
use crate::commands::mod_watch as mod_watch_commands;
use crate::commands::no_version_warning as no_version_warning_commands;
use crate::commands::patches as patch_commands;
use crate::commands::workshop_acf as workshop_acf_commands;
use crate::commands::workshop_downloads as workshop_download_commands;
use crate::commands::{
    app_update as app_update_commands, catalog as catalog_commands, community, conflicts, deletion,
    details, file_search as file_search_commands, files, game_process as game_process_commands,
    games, history as history_commands, ignored, install, instances as instance_commands,
    integrity, launch, lists, logs as log_commands, mods, notes, portal as portal_commands,
    recent_updates, replacements as replacement_commands, saves as saves_commands,
    settings as settings_commands, steamcmd as steamcmd_commands, subscribe,
    todds as todds_commands, troubleshooting, unsubscribe, updates,
    user_rules as user_rules_commands, workshop,
};
use crate::state::AppState;

/// Where the generated TypeScript bindings live, relative to `src-tauri`.
pub const BINDINGS_PATH: &str = "../ui/src/bindings.ts";

/// Every command exposed to the frontend, for the invoke handler and bindings.
pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            mods::detect_paths,
            mods::scan_mods,
            mods::sort_mods,
            mods::validate_mods,
            mods::inactive_dependencies,
            mods::save_active,
            mods::regenerate_active,
            mods::take_active_list_notice,
            history_commands::list_history,
            history_commands::set_history_note,
            history_commands::get_history_limit,
            history_commands::set_history_limit,
            games::list_games,
            games::game_art,
            games::selected_game,
            games::select_game,
            instance_commands::list_instances,
            instance_commands::reorder_instances,
            instance_commands::list_instance_summaries,
            instance_commands::set_instance_cover,
            instance_commands::clear_instance_cover,
            instance_commands::instance_cover,
            instance_commands::create_instance,
            instance_commands::create_instance_from_list,
            instance_commands::take_pending_import,
            instance_commands::separate_instance,
            instance_commands::pick_instance_game_dir,
            instance_commands::rename_instance,
            instance_commands::delete_instance,
            instance_commands::backup_instance,
            instance_commands::restore_instance,
            instance_commands::set_config_dir,
            settings_commands::game_info,
            settings_commands::get_settings,
            settings_commands::get_app_settings,
            settings_commands::set_start_on_games_screen,
            settings_commands::set_check_updates_on_start,
            settings_commands::set_check_mod_updates_on_start,
            settings_commands::set_language,
            settings_commands::set_appearance,
            app_update_commands::check_app_update,
            app_update_commands::install_app_update,
            app_update_commands::current_app_version,
            app_update_commands::open_app_release,
            settings_commands::set_game_dir,
            settings_commands::set_launch_options,
            settings_commands::set_database_source,
            settings_commands::set_update_databases_on_start,
            settings_commands::set_watch_mod_folders,
            settings_commands::set_diagnostic_log,
            mod_watch_commands::start_mod_watch,
            mod_watch_commands::stop_mod_watch,
            settings_commands::set_skip_dependency_review,
            settings_commands::set_ignore_alternative_dependencies,
            file_search_commands::file_search_info,
            file_search_commands::start_file_search,
            file_search_commands::cancel_file_search,
            file_search_commands::open_search_file,
            file_search_commands::reveal_search_file,
            file_search_commands::search_file_path,
            files::open_mod_folder,
            files::open_mod_search,
            files::open_mod_url,
            files::open_web_url,
            deletion::delete_mods,
            mod_action_commands::delete_mods_keep_dds,
            mod_action_commands::delete_and_unsubscribe_mods,
            mod_action_commands::resubscribe_mods,
            mod_action_commands::convert_mods_to_local,
            mod_action_commands::convert_mods_to_workshop,
            mod_action_commands::convert_mods_to_steamcmd,
            mod_action_commands::redownload_steamcmd_mods,
            mod_action_commands::steamcmd_mods,
            integrity::delete_mod_folders,
            conflicts::list_file_conflicts,
            list_probe_commands::test_mod_list,
            integrity::copy_stats,
            integrity::choose_mod_copy,
            patch_commands::patch_overview,
            patch_commands::read_patch,
            patch_commands::save_patch,
            patch_commands::delete_patch,
            patch_commands::mark_patch_reviewed,
            patch_commands::list_mod_defs,
            patch_commands::read_mod_def,
            patch_commands::check_patch_path,
            integrity::set_review_integrity_after_scan,
            integrity::set_ignored_unreadable,
            install::install_zip_file,
            install::install_zip_url,
            install::install_git,
            install::git_backed_mods,
            install::update_git_mod,
            portal_commands::portal_search,
            portal_commands::portal_mod,
            portal_commands::portal_session,
            portal_commands::portal_install,
            portal_commands::portal_check_updates,
            portal_commands::portal_update_plan,
            portal_commands::portal_update,
            portal_commands::install_dropped_mods,
            portal_commands::pick_mod_zips,
            portal_commands::set_offer_downloads,
            portal_commands::scan_downloads,
            github_commands::github_releases,
            github_commands::github_mods,
            github_commands::github_install_release,
            github_commands::github_switch_release,
            github_commands::github_check_updates,
            github_commands::github_update_mods,
            github_commands::github_auto_update,
            github_commands::github_set_auto_update,
            unsubscribe::unsubscribe_mods,
            subscribe::subscribe_mods,
            workshop::open_workshop_browser,
            workshop::collection_selection,
            workshop::saved_workshop_collection,
            workshop::export_workshop_collection,
            workshop::workshop_item_ids,
            workshop_acf_commands::list_workshop_acf,
            workshop_acf_commands::export_workshop_acf,
            workshop_acf_commands::open_workshop_item,
            workshop_download_commands::workshop_download_list,
            workshop_download_commands::add_to_download_list,
            workshop_download_commands::remove_from_download_list,
            workshop_download_commands::clear_download_list,
            details::mod_folder_stats,
            details::mod_preview,
            files::list_folders,
            files::open_folder,
            community::update_community_rules,
            database_commands::update_databases,
            catalog_commands::catalog_status,
            catalog_commands::update_catalog,
            catalog_commands::catalog_entries,
            catalog_commands::open_catalog_page,
            catalog_commands::blacklisted_mods,
            catalog_commands::installed_translations,
            replacement_commands::replacements_info,
            replacement_commands::update_replacements,
            replacement_commands::list_replacements,
            no_version_warning_commands::no_version_warning_info,
            no_version_warning_commands::update_no_version_warning,
            replacement_commands::open_replacement_page,
            notes::get_list_notes,
            notes::save_dividers,
            notes::save_mod_note,
            notes::export_mod_context,
            notes::preview_mod_notes,
            notes::apply_mod_notes,
            lists::import_mod_list,
            lists::import_rentry_list,
            lists::import_workshop_collection,
            lists::share_rentry_list,
            lists::share_annotated_list,
            lists::export_mod_list,
            recent_updates::set_recent_update_days,
            recent_updates::open_workshop_changelog,
            saves_commands::set_compare_last_save,
            saves_commands::latest_save_mods,
            saves_commands::import_save_list,
            saves_commands::save_list_into,
            saves_commands::other_lists,
            saves_commands::other_list_mods,
            saves_commands::import_other_list,
            saves_commands::set_saves_backup,
            saves_commands::open_saves_backups,
            load_time_commands::get_mod_load_times,
            load_time_commands::set_hide_load_times,
            launch::launch_game,
            editor_commands::pick_editor_program,
            editor_commands::set_external_editor,
            editor_commands::open_mod_in_editor,
            editor_commands::open_log_in_editor,
            game_process_commands::is_game_running,
            updates::check_mod_updates,
            updates::update_all_mods,
            updates::open_update_page,
            log_commands::list_logs,
            log_commands::read_log,
            log_commands::log_rules,
            log_commands::watch_log,
            log_commands::stop_log_watch,
            log_commands::upload_log,
            log_commands::export_log_lines,
            troubleshooting::list_config_resets,
            troubleshooting::reset_config,
            troubleshooting::verify_game_files,
            troubleshooting::preview_steam_utility,
            troubleshooting::run_steam_utility,
            user_rules_commands::get_user_rules,
            user_rules_commands::save_user_rules,
            user_rules_commands::export_user_rules,
            user_rules_commands::import_user_rules,
            ignored::list_ignored_issues,
            ignored::ignore_issue,
            ignored::unignore_issue,
            steamcmd_commands::steamcmd_info,
            steamcmd_commands::install_steamcmd,
            steamcmd_commands::set_steamcmd_options,
            steamcmd_commands::clear_steamcmd_cache,
            steamcmd_commands::start_steamcmd_download,
            steamcmd_commands::steamcmd_download_status,
            steamcmd_commands::cancel_steamcmd_download,
            todds_commands::todds_info,
            todds_commands::install_todds,
            todds_commands::set_todds_options,
            todds_commands::start_todds,
            todds_commands::delete_orphan_textures,
            todds_commands::todds_status,
            todds_commands::cancel_todds,
        ])
        // `Mod.extra` is a JSON value; its integers already reach JS as plain
        // numbers over IPC, so typing them as `number` matches the runtime.
        .dangerously_cast_bigints_to_number()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();
    #[cfg(debug_assertions)]
    if let Err(error) = builder.export(specta_typescript::Typescript::default(), BINDINGS_PATH) {
        eprintln!("failed to export TypeScript bindings: {error}");
    }

    let mut app_builder = tauri::Builder::default();
    // Registered first, as the plugin requires.
    if single_instance::enabled() {
        app_builder = app_builder.plugin(single_instance::plugin());
    }
    app_builder = app_builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build());
    if window_state::enabled() {
        app_builder = app_builder.plugin(window_state::plugin());
    }
    let result = app_builder
        .invoke_handler(builder.invoke_handler())
        .setup(|app| {
            // End-to-end tests point this at a temp folder; unset in normal use.
            let config_dir = match std::env::var_os("OXISORT_CONFIG_DIR") {
                Some(dir) if !dir.is_empty() => dir.into(),
                _ => app.path().app_config_dir()?,
            };
            let diagnostic = settings::load_app(&config_dir).diagnostic_log;
            diagnostic_log::start(app.handle(), &config_dir, diagnostic);
            app.manage(AppState::with_app(config_dir, app.handle().clone()));
            if window_state::enabled() {
                window_state::maximize_on_first_run(app)?;
            }
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = result {
        log::error!("error while running oxisort: {error}");
        eprintln!("error while running oxisort: {error}");
        std::process::exit(1);
    }
}
