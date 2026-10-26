//! Shared download and per-game cache helpers for remote databases.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use crate::error::CommandError;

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
