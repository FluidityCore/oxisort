use std::path::{Path, PathBuf};
use std::process::Command;

/// Valve's Steam API library on 64-bit Windows, inside `steamworks-sys`.
const STEAM_API: &str = "steam_api64.dll";
const STEAM_API_SOURCE: &str = "lib/steam/redistributable_bin/win64/steam_api64.dll";

fn main() {
    if let Err(error) = copy_steam_api() {
        panic!("couldn't copy {STEAM_API} from steamworks-sys: {error}");
    }
}

/// The helper needs `steam_api64.dll` next to its exe. Rather than committing
/// it, copy the one that ships with the `steamworks-sys` crate into the
/// profile folder (`target/<profile>`), where cargo puts the helper — and,
/// in the same build, `oxisort.exe`, which starts it.
fn copy_steam_api() -> Result<(), String> {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dest = profile_dir()?.join(STEAM_API);
    println!("cargo:rerun-if-changed={}", dest.display());
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("../../../Cargo.lock").display()
    );
    let source = steamworks_sys_dir(manifest_dir)?.join(STEAM_API_SOURCE);
    std::fs::copy(&source, &dest)
        .map(|_| ())
        .map_err(|error| format!("{}: {error}", source.display()))
}

/// The folder the helper exe is built into. `OUT_DIR` is
/// `<target>/<profile>/build/<package>-<hash>/out`.
fn profile_dir() -> Result<PathBuf, String> {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").map_err(|error| error.to_string())?);
    out_dir
        .ancestors()
        .nth(3)
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("unexpected OUT_DIR: {}", out_dir.display()))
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
