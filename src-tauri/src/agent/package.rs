//! Whether Windows redirects the CLI's file writes, as it does for commands
//! run from a packaged (MSIX) app such as Claude Desktop: new files under
//! AppData land in the package's private copy
//! (`%LOCALAPPDATA%\Packages\<package>\LocalCache\...`), so Oxisort and the
//! game would never see them. Those commands don't get the package identity,
//! so the only reliable test is to write a file and see where it lands.

use std::path::Path;

/// The package whose private copy receives new files in `config_dir`, if any.
#[cfg(windows)]
pub(super) fn redirecting(config_dir: &Path) -> Option<String> {
    let local = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    let relative = config_dir.strip_prefix(local.parent()?).ok()?;
    let name = format!(".cli-probe-{}", std::process::id());
    let probe = config_dir.join(&name);
    std::fs::create_dir_all(config_dir).ok()?;
    std::fs::write(&probe, b"").ok()?;
    let found = package_holding(&local.join("Packages"), &relative.join(&name));
    let _ = std::fs::remove_file(&probe);
    found
}

#[cfg(not(windows))]
pub(super) fn redirecting(_config_dir: &Path) -> Option<String> {
    None
}

/// The package folder under `packages` whose `LocalCache` holds `relative`.
#[cfg(windows)]
fn package_holding(packages: &Path, relative: &Path) -> Option<String> {
    std::fs::read_dir(packages)
        .ok()?
        .flatten()
        .find(|entry| entry.path().join("LocalCache").join(relative).exists())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
}

/// Why the CLI refuses to run when `package` redirects its writes.
pub(super) fn refusal(package: &str) -> String {
    format!(
        "oxisort-cli is running inside the packaged Windows app {package} (for example Claude \
         Desktop): Windows redirects the files it writes to a private copy, so Oxisort and the \
         game would never see its changes, and it could read stale copies. Run it from a \
         regular terminal instead, such as Claude Code or Codex in Windows Terminal."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_from_a_regular_process_are_not_redirected() {
        let dir = std::env::temp_dir().join(format!("oxisort-probe-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(redirecting(&dir), None);
        assert!(std::fs::read_dir(&dir).is_ok_and(|mut entries| entries.next().is_none()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
