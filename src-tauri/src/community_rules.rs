//! Community load-order rules: downloaded on demand, cached per game in
//! `<config dir>/<game_id>/community-rules.json`, and parsed by the adapter.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use oxisort_core::{GameAdapter, RuleSet};
use serde::Serialize;

use crate::error::CommandError;

const FILE_NAME: &str = "community-rules.json";
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);

/// What the UI needs: when the rules were downloaded, how many mods they
/// cover in total, and the rules for the installed mods.
#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct CommunityRules {
    /// Seconds since the Unix epoch.
    pub downloaded_at: u64,
    pub total_mods: u32,
    pub rules: RuleSet,
}

fn cache_path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join(FILE_NAME)
}

/// The cached rules, or `None` if they were never downloaded.
pub fn load(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Option<(RuleSet, u64)>, CommandError> {
    let path = cache_path(base, game_id);
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(None);
    };
    let rules = adapter.parse_community_rules(&text)?;
    Ok(Some((rules, modified_secs(&path))))
}

/// Downloads, checks that the adapter can parse it, then caches it.
pub fn update(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<RuleSet, CommandError> {
    let url = adapter
        .community_rules_url()
        .ok_or_else(|| CommandError::Internal(format!("{game_id} has no community rules")))?;
    let text = download(url)?;
    let rules = adapter.parse_community_rules(&text)?;
    let path = cache_path(base, game_id);
    let file_error =
        |error: std::io::Error| CommandError::File(format!("{}: {error}", path.display()));
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(file_error)?;
    }
    fs::write(&path, text).map_err(file_error)?;
    Ok(rules)
}

fn download(url: &str) -> Result<String, CommandError> {
    let network = |error: reqwest::Error| CommandError::Network(format!("{url}: {error}"));
    reqwest::blocking::Client::builder()
        .timeout(DOWNLOAD_TIMEOUT)
        .build()
        .map_err(network)?
        .get(url)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::text)
        .map_err(network)
}

/// Number of distinct mods a rule set mentions.
pub fn mod_count(rules: &RuleSet) -> u32 {
    let mut ids: std::collections::HashSet<&str> =
        rules.relations.keys().map(String::as_str).collect();
    ids.extend(rules.tier_members.values().flatten().map(String::as_str));
    u32::try_from(ids.len()).unwrap_or(u32::MAX)
}

fn modified_secs(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |elapsed| elapsed.as_secs())
}
