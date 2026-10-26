//! Remembers the main window's size, position and maximized state between runs.
//!
//! The first run, with nothing saved yet, opens it maximized. The Workshop
//! browser is left out: it is a transient window of remote pages.

use tauri::{App, Manager, Runtime, plugin::TauriPlugin};
use tauri_plugin_window_state::{Builder, DEFAULT_FILENAME, StateFlags};

use crate::workshop_browser;

/// End-to-end tests set this so a run neither reads nor writes the saved state,
/// and the window opens at its configured size. Unset in normal use.
const DISABLE_ENV: &str = "OXISORT_NO_WINDOW_STATE";

/// Whether the window state is tracked in this run.
pub fn enabled() -> bool {
    std::env::var_os(DISABLE_ENV).is_none_or(|value| value.is_empty())
}

/// The plugin; it restores each window when it is created and saves them on exit.
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new()
        .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
        .with_denylist(&[workshop_browser::WINDOW_LABEL])
        .build()
}

/// Maximizes the main window when no state has been saved yet. Windows made
/// from the config exist before `setup` runs, so the plugin has already
/// restored a saved state by now and a first run is the only case left.
pub fn maximize_on_first_run<R: Runtime>(app: &App<R>) -> tauri::Result<()> {
    if app.path().app_config_dir()?.join(DEFAULT_FILENAME).exists() {
        return Ok(());
    }
    match app.get_webview_window("main") {
        Some(window) => window.maximize(),
        None => Ok(()),
    }
}
