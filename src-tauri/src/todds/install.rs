//! Downloads the latest todds release from GitHub into Oxisort's folder and
//! unpacks it with the system's `tar` (which also reads `.zip`). The latest
//! release is asked of GitHub rather than pinned, so installing again updates
//! todds without a new Oxisort.

use std::fs;
use std::time::Duration;

use serde::Deserialize;

use super::Layout;
use crate::error::CommandError;
use crate::process::extract_archive;
use crate::remote_db;

const RELEASE_URL: &str = "https://api.github.com/repos/todds-encoder/todds/releases/latest";
const API_TIMEOUT: Duration = Duration::from_secs(30);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct Asset {
    name: String,
    browser_download_url: String,
}

/// The part of a release asset's name (`todds_<this>_<version>.zip`) that says
/// which system it is for.
fn asset_system(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        // Windows on ARM runs the x86 build.
        ("windows", _) => Some("Windows"),
        ("linux", "x86_64") => Some("Linux_x86_64"),
        ("macos", "aarch64") => Some("Darwin_arm"),
        ("macos", "x86_64") => Some("Darwin_i386"),
        _ => None,
    }
}

fn choose_asset<'a>(assets: &'a [Asset], os: &str, arch: &str) -> Option<&'a Asset> {
    let prefix = format!("todds_{}_", asset_system(os, arch)?);
    assets
        .iter()
        .find(|asset| asset.name.starts_with(&prefix) && asset.name.ends_with(".zip"))
}

fn parse_release(json: &str) -> Result<Release, CommandError> {
    serde_json::from_str(json).map_err(|error| {
        CommandError::Internal(format!(
            "GitHub's answer about todds isn't understood: {error}"
        ))
    })
}

/// Installs the latest todds in `layout`, replacing any copy already there,
/// and returns its version. Blocks: run it off the main thread.
pub fn install(layout: &Layout) -> Result<String, CommandError> {
    let release = parse_release(&remote_db::download_text(RELEASE_URL, API_TIMEOUT)?)?;
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    let asset = choose_asset(&release.assets, os, arch).ok_or_else(|| {
        CommandError::Unavailable(format!(
            "todds {} has no download for this system ({os} {arch})",
            release.tag_name
        ))
    })?;
    let dir = layout.install_dir();
    let file_error =
        |error: std::io::Error| CommandError::File(format!("{}: {error}", dir.display()));
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(file_error)?;
    }
    fs::create_dir_all(dir).map_err(file_error)?;
    let bytes = remote_db::download(&asset.browser_download_url, DOWNLOAD_TIMEOUT)?;
    let archive = dir.join(&asset.name);
    fs::write(&archive, bytes).map_err(file_error)?;
    extract_archive(&archive, dir, "todds")?;
    fs::remove_file(&archive).map_err(file_error)?;
    let program = layout.unpacked_program();
    if !program.is_file() {
        return Err(CommandError::Internal(format!(
            "todds wasn't found in {} after unpacking it",
            dir.display()
        )));
    }
    make_executable(&program).map_err(file_error)?;
    layout.save_version(&release.tag_name)?;
    Ok(release.tag_name)
}

#[cfg(unix)]
fn make_executable(program: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(program, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_executable(_program: &std::path::Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> Asset {
        Asset {
            name: name.into(),
            browser_download_url: format!("https://example.test/{name}"),
        }
    }

    fn release_assets() -> Vec<Asset> {
        [
            "todds_Darwin_arm_0.4.1.zip",
            "todds_Darwin_i386_0.4.1.zip",
            "todds_Linux_x86_64_0.4.1.zip",
            "todds_Windows_0.4.1.zip",
        ]
        .map(asset)
        .into()
    }

    #[test]
    fn each_supported_system_gets_its_own_archive() {
        let assets = release_assets();
        for (os, arch, name) in [
            ("windows", "x86_64", "todds_Windows_0.4.1.zip"),
            ("windows", "aarch64", "todds_Windows_0.4.1.zip"),
            ("linux", "x86_64", "todds_Linux_x86_64_0.4.1.zip"),
            ("macos", "aarch64", "todds_Darwin_arm_0.4.1.zip"),
            ("macos", "x86_64", "todds_Darwin_i386_0.4.1.zip"),
        ] {
            let chosen = choose_asset(&assets, os, arch).map(|found| found.name.as_str());
            assert_eq!(chosen, Some(name), "{os} {arch}");
        }
    }

    #[test]
    fn an_unsupported_system_or_missing_archive_has_none() {
        let assets = release_assets();
        assert_eq!(choose_asset(&assets, "linux", "aarch64"), None);
        assert_eq!(choose_asset(&assets, "plan9", "x86_64"), None);
        assert_eq!(choose_asset(&assets[..1], "windows", "x86_64"), None);
    }

    #[test]
    fn a_release_is_its_tag_and_assets() {
        let json = r#"{"tag_name":"0.4.1","name":"x","assets":[
            {"name":"todds_Windows_0.4.1.zip","size":1,"browser_download_url":"https://x/w.zip"}]}"#;
        let release = parse_release(json).expect("release");
        assert_eq!(release.tag_name, "0.4.1");
        assert_eq!(
            release.assets,
            [Asset {
                name: "todds_Windows_0.4.1.zip".into(),
                browser_download_url: "https://x/w.zip".into(),
            }]
        );
    }

    #[test]
    fn an_answer_that_is_not_a_release_is_an_error() {
        assert!(matches!(
            parse_release(r#"{"message":"rate limited"}"#),
            Err(CommandError::Internal(_))
        ));
    }
}
