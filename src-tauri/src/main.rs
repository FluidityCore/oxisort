// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Steamworks only ever runs in this short-lived helper mode, before Tauri starts.
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if let Some(code) = oxisort_lib::steam_helper::run_if_requested(&args) {
        std::process::exit(code);
    }
    oxisort_lib::run()
}
