//! Oxisort's own log: `<config dir>/logs/oxisort.log`, rotated by size. Normal
//! level keeps warnings and errors; the diagnostic setting adds debug detail,
//! and applies at once because it only moves the global `log` level.

use std::path::{Path, PathBuf};

use log::{Level, LevelFilter, Metadata};
use tauri::Wry;
use tauri::plugin::TauriPlugin;
use tauri_plugin_log::{Builder, RotationStrategy, Target, TargetKind, TimezoneStrategy};

const LOG_FILE_STEM: &str = "oxisort";
const MAX_FILE_BYTES: u128 = 5 * 1024 * 1024;
const FILES_KEPT: usize = 3;

/// Where the log files live.
pub fn logs_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("logs")
}

/// The level the app logs at: debug detail only when the user asked for it.
pub fn level_for(diagnostic: bool) -> LevelFilter {
    if diagnostic {
        LevelFilter::Debug
    } else {
        LevelFilter::Warn
    }
}

/// Switches the level of the running app, with no restart.
pub fn apply(diagnostic: bool) {
    log::set_max_level(level_for(diagnostic));
}

/// Oxisort's own records at any level, other crates' only from warnings up, so
/// debug mode isn't flooded by the HTTP and window libraries.
fn wanted(metadata: &Metadata) -> bool {
    metadata.level() <= Level::Warn || metadata.target().starts_with("oxisort")
}

/// The logger plugin. It must be registered before anything logs.
fn plugin(config_dir: &Path) -> TauriPlugin<Wry> {
    let file = Target::new(TargetKind::Folder {
        path: logs_dir(config_dir),
        file_name: Some(LOG_FILE_STEM.into()),
    });
    Builder::new()
        .clear_targets()
        .target(file)
        .max_file_size(MAX_FILE_BYTES)
        .rotation_strategy(RotationStrategy::KeepSome(FILES_KEPT))
        .timezone_strategy(TimezoneStrategy::UseLocal)
        .level(LevelFilter::Debug)
        .filter(wanted)
        .build()
}

/// Registers the logger and sets the saved level. The plugin opens at debug;
/// [`apply`] lowers it before anything but this function logs. Logging is a
/// convenience: when the file can't be opened the app runs without it.
pub fn start(app: &tauri::AppHandle, config_dir: &Path, diagnostic: bool) {
    match app.plugin(plugin(config_dir)) {
        Ok(()) => {
            apply(diagnostic);
            log::debug!("Oxisort {} started", env!("CARGO_PKG_VERSION"));
        }
        Err(error) => eprintln!("couldn't start the log: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_raises_the_level_to_debug() {
        assert_eq!(level_for(false), LevelFilter::Warn);
        assert_eq!(level_for(true), LevelFilter::Debug);
    }

    #[test]
    fn logs_live_in_the_config_folder() {
        assert_eq!(
            logs_dir(Path::new("config")),
            Path::new("config").join("logs")
        );
    }
}
