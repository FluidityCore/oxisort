//! Keeps Oxisort to one running instance: opening it again exits the new
//! process and brings the existing main window to the front.

use tauri::{AppHandle, Manager, Runtime, plugin::TauriPlugin};

/// End-to-end tests set this so their apps, and a developer's open one, don't
/// reject each other. Unset in normal use.
const ALLOW_MULTIPLE_ENV: &str = "OXISORT_ALLOW_MULTIPLE_INSTANCES";

/// Whether only one instance may run in this run.
pub fn enabled() -> bool {
    std::env::var_os(ALLOW_MULTIPLE_ENV).is_none_or(|value| value.is_empty())
}

/// The plugin; it must be registered before any other plugin.
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_single_instance::init(|app, _args, _cwd| show_main_window(app))
}

/// Shows the main window, unminimized and focused. Runs in the first instance
/// when a second one starts.
fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    // The window is only a convenience for the user: a failure here has no
    // consequence worth surfacing.
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}
