//! Downloads SteamCMD from Valve into Oxisort's folder and unpacks it with the
//! system's `tar` (Windows 10+ ships one that also reads `.zip`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::Layout;
use crate::error::CommandError;
use crate::process::hide_console;
use crate::remote_db;

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(120);
const BASE_URL: &str = "https://steamcdn-a.akamaihd.net/client/installer";

/// Valve's installer archive for an operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Installer {
    file_name: &'static str,
}

fn installer_for(os: &str) -> Option<Installer> {
    let file_name = match os {
        "windows" => "steamcmd.zip",
        "linux" => "steamcmd_linux.tar.gz",
        "macos" => "steamcmd_osx.tar.gz",
        _ => return None,
    };
    Some(Installer { file_name })
}

/// Installs SteamCMD in `layout`, replacing any copy already there. Downloaded
/// items are kept. Blocks: run it off the main thread.
pub fn install(layout: &Layout) -> Result<(), CommandError> {
    let installer = installer_for(std::env::consts::OS).ok_or_else(|| {
        CommandError::Unavailable("SteamCMD isn't available for this operating system".into())
    })?;
    let dir = layout.install_dir();
    let file_error =
        |error: std::io::Error| CommandError::File(format!("{}: {error}", dir.display()));
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(file_error)?;
    }
    fs::create_dir_all(&dir).map_err(file_error)?;
    let url = format!("{BASE_URL}/{}", installer.file_name);
    let archive = dir.join(installer.file_name);
    let bytes = remote_db::download(&url, DOWNLOAD_TIMEOUT)?;
    fs::write(&archive, bytes).map_err(file_error)?;
    extract(&archive, &dir)?;
    fs::remove_file(&archive).map_err(file_error)?;
    if layout.program().is_file() {
        return Ok(());
    }
    Err(CommandError::Internal(format!(
        "SteamCMD wasn't found in {} after unpacking it",
        dir.display()
    )))
}

fn extract(archive: &Path, into: &Path) -> Result<(), CommandError> {
    let program = tar_program();
    let mut command = Command::new(&program);
    command.arg("-xf").arg(archive).arg("-C").arg(into);
    hide_console(&mut command);
    let output = command.output().map_err(|error| {
        CommandError::Unavailable(format!(
            "SteamCMD can't be unpacked: {} isn't available ({error})",
            program.display()
        ))
    })?;
    if output.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    Err(CommandError::File(format!(
        "unpacking {} failed: {}",
        archive.display(),
        reason.trim()
    )))
}

/// On Windows the `tar` in System32 reads zips; one earlier in `PATH` (e.g. a
/// GNU tar from Git) may not.
fn tar_program() -> PathBuf {
    let system_tar = std::env::var_os("SystemRoot")
        .map(|root| Path::new(&root).join("System32").join("tar.exe"))
        .filter(|tar| cfg!(windows) && tar.is_file());
    system_tar.unwrap_or_else(|| PathBuf::from("tar"))
}

/// Deletes SteamCMD's depot cache, which can grow large and go stale.
pub fn clear_cache(layout: &Layout) -> Result<(), CommandError> {
    let cache = layout.depot_cache();
    match fs::remove_dir_all(&cache) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(CommandError::File(format!("{}: {error}", cache.display())))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_supported_system_has_an_archive() {
        for (os, name) in [
            ("windows", "steamcmd.zip"),
            ("linux", "steamcmd_linux.tar.gz"),
            ("macos", "steamcmd_osx.tar.gz"),
        ] {
            assert_eq!(installer_for(os).map(|found| found.file_name), Some(name));
        }
        assert_eq!(installer_for("plan9"), None);
    }

    #[test]
    fn clearing_a_missing_cache_is_fine() {
        let layout = Layout::new(
            Path::new("no-such-config-folder"),
            &super::super::SteamCmdSettings::default(),
        );
        assert!(clear_cache(&layout).is_ok());
    }
}
