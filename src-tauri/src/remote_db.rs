//! Shared download and per-game cache helpers for remote databases.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use oxisort_core::AdapterError;
use serde::Serialize;

use crate::error::CommandError;

const DATABASE_TIMEOUT: Duration = Duration::from_secs(30);

/// When a cached database was downloaded and how many entries it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct DatabaseInfo {
    /// Seconds since the Unix epoch.
    pub downloaded_at: u64,
    pub count: u32,
}

impl DatabaseInfo {
    pub fn new(count: usize, downloaded_at: u64) -> Self {
        Self {
            downloaded_at,
            count: u32::try_from(count).unwrap_or(u32::MAX),
        }
    }
}

/// Seconds since the Unix epoch.
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// The URL to download a database from: the `url_var` environment variable
/// (end-to-end tests point it at a local server), else the adapter's.
pub fn database_url(url_var: &str, adapter_url: Option<&str>) -> Option<String> {
    match std::env::var(url_var) {
        Ok(url) if !url.is_empty() => Some(url),
        _ => adapter_url.map(str::to_string),
    }
}

/// A cached database parsed by `parse`, with its download time, or `None` if
/// never downloaded.
pub fn load_cached<T>(
    base: &Path,
    game_id: &str,
    file_name: &str,
    parse: impl FnOnce(&[u8]) -> Result<T, AdapterError>,
) -> Result<Option<(T, u64)>, CommandError> {
    let Some((bytes, modified_at)) = read_cache(base, game_id, file_name) else {
        return Ok(None);
    };
    Ok(Some((parse(&bytes)?, modified_at)))
}

/// Downloads `url`, checks that `parse` accepts it, then caches it.
pub fn update_cached<T>(
    base: &Path,
    game_id: &str,
    file_name: &str,
    url: &str,
    parse: impl FnOnce(&[u8]) -> Result<T, AdapterError>,
) -> Result<T, CommandError> {
    let bytes = download(url, DATABASE_TIMEOUT)?;
    let parsed = parse(&bytes)?;
    write_cache(base, game_id, file_name, &bytes)?;
    Ok(parsed)
}

/// Downloads a remote database as raw bytes.
pub fn download(url: &str, timeout: Duration) -> Result<Vec<u8>, CommandError> {
    request(url, timeout)?
        .bytes()
        .map(|bytes| bytes.to_vec())
        .map_err(|error| network_error(url, error))
}

/// Downloads text using reqwest's response decoding.
pub fn download_text(url: &str, timeout: Duration) -> Result<String, CommandError> {
    download_text_with_agent(url, timeout, "Oxisort")
}

/// Downloads text from APIs that require an identifying User-Agent.
pub fn download_text_with_agent(
    url: &str,
    timeout: Duration,
    agent: &str,
) -> Result<String, CommandError> {
    request_with_agent(url, timeout, agent)?
        .text()
        .map_err(|error| network_error(url, error))
}

fn request(url: &str, timeout: Duration) -> Result<reqwest::blocking::Response, CommandError> {
    request_with_agent(url, timeout, "Oxisort")
}

fn request_with_agent(
    url: &str,
    timeout: Duration,
    agent: &str,
) -> Result<reqwest::blocking::Response, CommandError> {
    reqwest::blocking::Client::builder()
        .timeout(timeout)
        .user_agent(agent)
        .build()
        .map_err(|error| network_error(url, error))?
        .get(url)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|error| network_error(url, error))
}

fn network_error(url: &str, error: reqwest::Error) -> CommandError {
    CommandError::Network(format!("{url}: {error}"))
}

/// Returns the per-game path for a cached remote database.
pub fn cache_path(base: &Path, game_id: &str, file_name: &str) -> PathBuf {
    base.join(game_id).join(file_name)
}

/// Reads cached bytes and their modification time; unreadable files are absent.
pub fn read_cache(base: &Path, game_id: &str, file_name: &str) -> Option<(Vec<u8>, u64)> {
    let path = cache_path(base, game_id, file_name);
    let bytes = fs::read(&path).ok()?;
    Some((bytes, modified_secs(&path)))
}

/// Writes bytes to a per-game cache file, creating its parent directory.
pub fn write_cache(
    base: &Path,
    game_id: &str,
    file_name: &str,
    bytes: &[u8],
) -> Result<(), CommandError> {
    let path = cache_path(base, game_id, file_name);
    let file_error =
        |error: std::io::Error| CommandError::File(format!("{}: {error}", path.display()));
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(file_error)?;
    }
    fs::write(&path, bytes).map_err(file_error)
}

fn modified_secs(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::cache_path;
    use std::path::Path;

    #[test]
    fn cache_path_is_scoped_by_game_and_file_name() {
        assert_eq!(
            cache_path(Path::new("data"), "rimworld", "catalog.json"),
            Path::new("data/rimworld/catalog.json")
        );
    }
}
