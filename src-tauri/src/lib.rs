mod commands;
mod error;
mod state;

use tauri_specta::{Builder, collect_commands};

use crate::commands::mods;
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
            mods::save_active,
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

    let result = tauri::Builder::default()
        .manage(AppState::new())
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("error while running oxisort: {error}");
        std::process::exit(1);
    }
}
