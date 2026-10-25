use std::path::{Path, PathBuf};
use std::process::Command;

/// Where Valve's Steam API library is copied for Windows builds. Kept in sync
/// with `tauri.windows.conf.json`, which bundles it next to the exe and makes
/// `tauri_build` copy it next to every build's exe.
const STEAM_API_COPY: &str = "gen/steam/steam_api64.dll";

fn main() {
    if let Err(error) = copy_steam_api() {
        panic!("couldn't copy steam_api64.dll from steamworks-sys: {error}");
    }
    tauri_build::build();
    embed_test_manifest();
}

/// The Steamworks helper needs `steam_api64.dll` next to the exe. Rather than
/// committing it, take the copy that ships with the `steamworks-sys` crate.
fn copy_steam_api() -> Result<(), String> {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dest = manifest_dir.join(STEAM_API_COPY);
    println!("cargo:rerun-if-changed={}", dest.display());
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("../Cargo.lock").display()
    );
    let source = steamworks_sys_dir(manifest_dir)?
        .join("lib/steam/redistributable_bin/win64/steam_api64.dll");
    let parent = dest.parent().ok_or("no parent folder")?;
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    std::fs::copy(&source, &dest)
        .map(|_| ())
        .map_err(|error| format!("{}: {error}", source.display()))
}

/// Source folder of the `steamworks-sys` package, as cargo resolved it.
fn steamworks_sys_dir(manifest_dir: &Path) -> Result<PathBuf, String> {
    let cargo = std::env::var("CARGO").map_err(|error| error.to_string())?;
    let target = std::env::var("TARGET").map_err(|error| error.to_string())?;
    // Only the target's dependencies are downloaded, so don't ask for others.
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--offline"])
        .args(["--filter-platform", &target])
        .arg("--manifest-path")
        .arg(manifest_dir.join("Cargo.toml"))
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    let manifest = metadata["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|package| package["name"] == "steamworks-sys")
        .and_then(|package| package["manifest_path"].as_str())
        .ok_or("steamworks-sys isn't a dependency")?;
    Path::new(manifest)
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("{manifest} has no parent folder"))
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
