//! Installs local archives and remote repositories into an adapter's mod folder.
// Adapted from RimSort app/views/main_content_panel.py and app/windows/github_mods_panel.py (GPL-3.0).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use oxisort_core::{GameAdapter, GamePaths, ModRoot};

use crate::error::CommandError;
use crate::process::tar_program;
use crate::remote_db;
use crate::zip_archive::{self, safe_entry};

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(120);

struct Staging(PathBuf);

impl Staging {
    fn new(parent: &Path) -> Result<Self, CommandError> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| CommandError::Internal(error.to_string()))?
            .as_nanos();
        let path = parent.join(format!(".oxisort-install-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).map_err(file_error)?;
        Ok(Self(path))
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn file_error(error: std::io::Error) -> CommandError {
    CommandError::File(error.to_string())
}

fn http_url(url: &str) -> Result<(), CommandError> {
    let host = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .and_then(|rest| rest.split(['/', '?', '#']).next());
    if host.is_some_and(|host| !host.is_empty() && !host.contains('@') && !host.contains(' ')) {
        Ok(())
    } else {
        Err(CommandError::Unavailable(
            "Only HTTP(S) URLs are supported".into(),
        ))
    }
}

fn folder_name(name: &str) -> Result<String, CommandError> {
    if name.starts_with("http://") || name.starts_with("https://") {
        let path = name.split_once("://").map(|(_, rest)| rest.split_once('/'));
        if !matches!(path, Some(Some((_, tail))) if !tail.trim_matches('/').is_empty()) {
            return Err(CommandError::Unavailable(
                "URL has no mod folder name".into(),
            ));
        }
    }
    let name = name
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .split(['?', '#'])
        .next()
        .unwrap_or("");
    let name = name.strip_suffix(".git").unwrap_or(name);
    let name = name.strip_suffix(".zip").unwrap_or(name);
    if name.is_empty() || name == "." || name == ".." || name.contains(['\\', ':']) {
        Err(CommandError::Unavailable(
            "Cannot determine a safe mod folder name".into(),
        ))
    } else {
        Ok(name.to_owned())
    }
}

fn run(tool: &Path, args: &[&str], cwd: Option<&Path>) -> Result<Output, CommandError> {
    let mut command = Command::new(tool);
    command.args(args);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    crate::process::hide_console(&mut command);
    let output = command.output().map_err(|error| {
        CommandError::Unavailable(format!("{} is unavailable: {error}", tool.display()))
    })?;
    if output.status.success() {
        Ok(output)
    } else {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(CommandError::Unavailable(format!(
            "{} failed: {detail}",
            tool.display()
        )))
    }
}

fn archive_layout(extracted: &Path) -> Result<PathBuf, CommandError> {
    let entries: Vec<_> = fs::read_dir(extracted)
        .map_err(file_error)?
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name() != "__MACOSX")
        .collect();
    if entries.len() == 1 && entries[0].path().is_dir() {
        Ok(entries[0].path())
    } else if entries.is_empty() {
        Err(CommandError::Unavailable("Archive is empty".into()))
    } else {
        Ok(extracted.to_path_buf())
    }
}

fn safe_archive(archive: &Path) -> Result<(), CommandError> {
    let archive = archive.to_string_lossy();
    let listed = run(&tar_program(), &["-tf", &archive], None)?;
    if !String::from_utf8_lossy(&listed.stdout)
        .lines()
        .all(safe_entry)
    {
        return Err(CommandError::Unavailable(
            "Archive contains an unsafe path".into(),
        ));
    }
    let verbose = run(&tar_program(), &["-tvf", &archive], None)?;
    if !String::from_utf8_lossy(&verbose.stdout)
        .lines()
        .all(|line| line.starts_with('-') || line.starts_with('d'))
    {
        return Err(CommandError::Unavailable(
            "Archive contains an unsafe link or special file".into(),
        ));
    }
    Ok(())
}

fn validate_mod(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    root: &Path,
    name: &str,
) -> Result<(), CommandError> {
    let mut probe = paths.clone();
    let install_dir = adapter.install_dir(paths).ok_or_else(|| {
        CommandError::Unavailable("This game does not support local mod installation".into())
    })?;
    let label = paths
        .mod_roots
        .iter()
        .find(|item| item.path == install_dir)
        .map(|item| item.label.clone())
        .ok_or_else(|| {
            CommandError::Unavailable("Install folder is not a scannable mod root".into())
        })?;
    probe.mod_roots = vec![ModRoot {
        label,
        path: root.to_path_buf(),
    }];
    if adapter
        .scan_mods(&probe)
        .mods
        .iter()
        .any(|found| found.path == root.join(name))
    {
        Ok(())
    } else {
        Err(CommandError::Unavailable(
            "The archive or repository does not contain a scannable mod".into(),
        ))
    }
}

/// Where the mod `name` goes. An existing folder is an error unless it is
/// being replaced.
fn destination(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    name: &str,
    replace: bool,
) -> Result<PathBuf, CommandError> {
    let dir = adapter.install_dir(paths).ok_or_else(|| {
        CommandError::Unavailable("This game does not support local mod installation".into())
    })?;
    fs::create_dir_all(&dir).map_err(file_error)?;
    let target = dir.join(name);
    if target.exists() && !replace {
        Err(CommandError::Unavailable(format!(
            "Mod folder already exists: {}",
            target.display()
        )))
    } else {
        Ok(target)
    }
}

fn archive_name(source: &str, is_url: bool) -> Result<String, CommandError> {
    if is_url {
        http_url(source)?;
        return folder_name(source);
    }
    let file = Path::new(source)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| CommandError::Unavailable("Invalid archive file name".into()))?;
    folder_name(file)
}

fn archive_file(source: &str, is_url: bool, staging: &Staging) -> Result<PathBuf, CommandError> {
    let archive = if is_url {
        let archive = staging.0.join("download.zip");
        fs::write(&archive, remote_db::download(source, DOWNLOAD_TIMEOUT)?).map_err(file_error)?;
        archive
    } else {
        PathBuf::from(source)
    };
    if !archive.is_file() {
        return Err(CommandError::File(format!(
            "Archive not found: {}",
            archive.display()
        )));
    }
    Ok(archive)
}

/// Zips are read in process; other formats (e.g. a `.7z` that Windows' bsdtar
/// reads) still go through the system's `tar`, after the same safety checks.
fn extract_archive(archive: &Path, staging: &Staging) -> Result<PathBuf, CommandError> {
    let extracted = staging.0.join("extracted");
    if zip_archive::is_zip(archive) {
        fs::create_dir(&extracted).map_err(file_error)?;
        zip_archive::extract(archive, &extracted)?;
        return Ok(extracted);
    }
    safe_archive(archive)?;
    fs::create_dir(&extracted).map_err(file_error)?;
    run(
        &tar_program(),
        &[
            "-xf",
            &archive.to_string_lossy(),
            "-C",
            &extracted.to_string_lossy(),
        ],
        None,
    )?;
    Ok(extracted)
}

fn stage_mod(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    staging: &Staging,
    extracted: &Path,
    name: &str,
) -> Result<PathBuf, CommandError> {
    let nested = archive_layout(extracted)?;
    let root = staging.0.join("scan");
    fs::create_dir(&root).map_err(file_error)?;
    let candidate = root.join(name);
    fs::rename(extracted, &candidate).map_err(file_error)?;
    if validate_mod(adapter, paths, &root, name).is_err() && nested != extracted {
        let wrapper = candidate.join(
            nested
                .file_name()
                .ok_or_else(|| CommandError::File("Invalid archive layout".into()))?,
        );
        let inner = staging.0.join("inner");
        fs::rename(wrapper, &inner).map_err(file_error)?;
        fs::remove_dir_all(&candidate).map_err(file_error)?;
        fs::rename(inner, &candidate).map_err(file_error)?;
    }
    validate_mod(adapter, paths, &root, name)?;
    Ok(candidate)
}

pub fn install_zip(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    source: &str,
    is_url: bool,
) -> Result<String, CommandError> {
    let name = archive_name(source, is_url)?;
    install_archive(adapter, paths, &name, source, is_url, false)?;
    Ok(name)
}

/// Installs the zip at `url` as the mod folder `name`. With `replace`, the
/// folder already there goes to the recycle bin once the new mod is unpacked
/// and checked, so a bad download leaves the installed mod alone.
pub fn install_release(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    url: &str,
    name: &str,
    replace: bool,
) -> Result<(), CommandError> {
    http_url(url)?;
    install_archive(adapter, paths, &folder_name(name)?, url, true, replace)
}

fn install_archive(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    name: &str,
    source: &str,
    is_url: bool,
    replace: bool,
) -> Result<(), CommandError> {
    let target = destination(adapter, paths, name, replace)?;
    let staging = Staging::new(
        target
            .parent()
            .ok_or_else(|| CommandError::File("Invalid install folder".into()))?,
    )?;
    let archive = archive_file(source, is_url, &staging)?;
    let extracted = extract_archive(&archive, &staging)?;
    let candidate = stage_mod(adapter, paths, &staging, &extracted, name)?;
    swap_in(&candidate, &target, discard_folder)
}

/// Moves `candidate` to `target`, first discarding the folder already there.
fn swap_in(
    candidate: &Path,
    target: &Path,
    discard: impl FnOnce(&Path) -> Result<(), CommandError>,
) -> Result<(), CommandError> {
    if target.exists() {
        discard(target)?;
    }
    fs::rename(candidate, target).map_err(file_error)
}

fn discard_folder(folder: &Path) -> Result<(), CommandError> {
    trash::delete(folder)
        .map_err(|error| CommandError::File(format!("{}: {error}", folder.display())))
}

pub fn install_git(
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    url: &str,
) -> Result<String, CommandError> {
    http_url(url)?;
    let name = folder_name(url)?;
    let target = destination(adapter, paths, &name, false)?;
    let staging = Staging::new(
        target
            .parent()
            .ok_or_else(|| CommandError::File("Invalid install folder".into()))?,
    )?;
    let root = staging.0.join("scan");
    fs::create_dir(&root).map_err(file_error)?;
    let clone_url = git_source(url);
    run(
        Path::new("git"),
        &["clone", "--depth", "1", &clone_url, &name],
        Some(&root),
    )?;
    validate_mod(adapter, paths, &root, &name)?;
    fs::rename(root.join(&name), &target).map_err(file_error)?;
    Ok(name)
}

fn git_source(url: &str) -> String {
    #[cfg(debug_assertions)]
    if url == "https://example.invalid/oxisort-test-repo.git"
        && let Some(path) = std::env::var_os("OXISORT_GIT_TEST_REPO")
    {
        return path.to_string_lossy().into_owned();
    }
    url.to_owned()
}

pub fn update_git(folder: &Path) -> Result<(), CommandError> {
    if !folder.join(".git").is_dir() {
        return Err(CommandError::Unavailable(
            "This mod is not a Git checkout".into(),
        ));
    }
    run(Path::new("git"), &["pull", "--ff-only"], Some(folder)).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_non_http_urls() {
        assert!(http_url("https://example.org/mod.zip").is_ok());
        assert!(http_url("file:///tmp/mod.zip").is_err());
        assert!(http_url("https://user@example.org/mod.zip").is_err());
    }
    #[test]
    fn names_folders() {
        assert_eq!(
            folder_name("https://example.org/mod.git").ok().as_deref(),
            Some("mod")
        );
        assert_eq!(
            folder_name("C:/mods/my-mod.zip").ok().as_deref(),
            Some("my-mod")
        );
        assert!(folder_name("https://example.org/").is_err());
    }
    #[test]
    fn rejects_traversal() {
        for name in ["../outside", "/absolute", "C:/drive", "a\\outside"] {
            assert!(!safe_entry(name));
        }
        assert!(safe_entry("wrapped/About/About.xml"));
    }
    fn folder_with(root: &Path, name: &str, file: &str) -> PathBuf {
        let folder = root.join(name);
        fs::create_dir_all(&folder).expect("folder");
        fs::write(folder.join(file), name).expect("file");
        folder
    }

    #[test]
    fn replacing_discards_the_old_folder_before_moving_the_new_one_in() {
        let staging = Staging::new(&std::env::temp_dir()).expect("temporary folder");
        let candidate = folder_with(&staging.0, "new", "new.txt");
        let target = folder_with(&staging.0, "mod", "old.txt");
        let discarded = std::cell::Cell::new(false);
        swap_in(&candidate, &target, |old| {
            discarded.set(true);
            fs::remove_dir_all(old).map_err(file_error)
        })
        .expect("replaced");
        assert!(discarded.get());
        assert!(target.join("new.txt").is_file());
        assert!(!target.join("old.txt").exists());
        assert!(!candidate.exists());
    }

    #[test]
    fn a_new_folder_discards_nothing_and_a_failed_discard_keeps_the_old_one() {
        let staging = Staging::new(&std::env::temp_dir()).expect("temporary folder");
        let candidate = folder_with(&staging.0, "new", "new.txt");
        let target = staging.0.join("mod");
        swap_in(&candidate, &target, |_| panic!("nothing to discard")).expect("installed");
        assert!(target.join("new.txt").is_file());
        let second = folder_with(&staging.0, "second", "second.txt");
        let refused = swap_in(&second, &target, |_| {
            Err(CommandError::File("recycle bin unavailable".into()))
        });
        assert!(refused.is_err());
        assert!(target.join("new.txt").is_file());
        assert!(second.join("second.txt").is_file());
    }

    #[test]
    fn detects_single_wrapper_and_root_layouts() {
        let staging = Staging::new(&std::env::temp_dir()).expect("temporary folder");
        let root = staging.0.join("archive");
        fs::create_dir(&root).expect("archive folder");
        fs::create_dir(root.join("Wrapped")).expect("wrapper");
        assert_eq!(archive_layout(&root).expect("layout"), root.join("Wrapped"));
        fs::write(root.join("readme.txt"), "mod").expect("root file");
        assert_eq!(archive_layout(&root).expect("layout"), root);
    }
}
