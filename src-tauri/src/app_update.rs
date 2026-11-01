//! Checks the latest GitHub release of Oxisort.
// Adapted from RimSort app/views/main_content_panel.py (GPL-3.0).

use std::cmp::Ordering;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::remote_db;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct AppUpdate {
    pub current: String,
    pub latest: String,
    pub url: String,
    pub newer: bool,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
}

fn release_api_url() -> Result<String, CommandError> {
    if cfg!(debug_assertions)
        && let Some(url) =
            std::env::var_os("OXISORT_RELEASES_URL").filter(|value| !value.is_empty())
    {
        return Ok(url.to_string_lossy().into_owned());
    }
    let path = REPOSITORY
        .trim_end_matches('/')
        .strip_prefix("https://github.com/")
        .ok_or_else(|| unavailable("invalid repository URL"))?;
    Ok(format!(
        "https://api.github.com/repos/{path}/releases/latest"
    ))
}

fn unavailable(detail: &str) -> CommandError {
    log::warn!("update check failed: {detail}");
    CommandError::Network(format!("Couldn't check for updates: {detail}"))
}

pub fn check() -> Result<AppUpdate, CommandError> {
    let api = release_api_url()?;
    let text = remote_db::download_text_with_agent(
        &api,
        Duration::from_secs(10),
        "Oxisort update checker",
    )
    .map_err(|error| match error {
        CommandError::Network(detail) => unavailable(&detail),
        _ => unavailable("request failed"),
    })?;
    let release: Release =
        serde_json::from_str(&text).map_err(|error| unavailable(&error.to_string()))?;
    let latest = release
        .tag_name
        .strip_prefix('v')
        .unwrap_or(&release.tag_name);
    let newer = compare_versions(latest, CURRENT)
        .ok_or_else(|| unavailable("invalid release version"))?
        == Ordering::Greater;
    if !release.html_url.starts_with("https://github.com/") {
        return Err(unavailable("invalid release URL"));
    }
    Ok(AppUpdate {
        current: CURRENT.into(),
        latest: latest.into(),
        url: release.html_url,
        newer,
    })
}

fn parse_version(value: &str) -> Option<([u64; 3], Option<&str>)> {
    let (numbers, prerelease) = value
        .split_once('-')
        .map_or((value, None), |(a, b)| (a, Some(b)));
    let mut parts = numbers.split('.').map(str::parse::<u64>);
    let version = [
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    ];
    (parts.next().is_none() && prerelease.is_none_or(|tag| !tag.is_empty()))
        .then_some((version, prerelease))
}

fn compare_versions(left: &str, right: &str) -> Option<Ordering> {
    let (left_numbers, left_pre) = parse_version(left)?;
    let (right_numbers, right_pre) = parse_version(right)?;
    Some(
        left_numbers
            .cmp(&right_numbers)
            .then_with(|| match (left_pre, right_pre) {
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
                (None, None) => Ordering::Equal,
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_versions_sort_correctly() {
        assert_eq!(compare_versions("1.2.4", "1.2.3"), Some(Ordering::Greater));
        assert_eq!(
            compare_versions("2.0.0-rc.1", "2.0.0"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_versions("2.0.0", "2.0.0-rc.1"),
            Some(Ordering::Greater)
        );
        assert_eq!(compare_versions("1.2.3", "1.2.3"), Some(Ordering::Equal));
        assert_eq!(compare_versions("bad", "1.2.3"), None);
    }
}
