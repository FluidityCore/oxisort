//! `cargo test` keeps `ui/src/bindings.ts` in sync with the Tauri commands.

use oxisort_lib::{BINDINGS_PATH, specta_builder};

#[test]
fn export_typescript_bindings() {
    specta_builder()
        .export(specta_typescript::Typescript::default(), BINDINGS_PATH)
        .expect("export TypeScript bindings");
}
