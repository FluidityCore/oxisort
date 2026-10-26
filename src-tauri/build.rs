fn main() {
    tauri_build::build();
    embed_test_manifest();
}

/// Without a Common Controls v6 manifest, Windows test binaries that link
/// Tauri crash at startup with STATUS_ENTRYPOINT_NOT_FOUND.
fn embed_test_manifest() {
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env != "msvc" {
        return;
    }
    let manifest =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("windows-test-manifest.xml");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rustc-link-arg-tests=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg-tests=/MANIFESTINPUT:{}",
        manifest.display()
    );
}
