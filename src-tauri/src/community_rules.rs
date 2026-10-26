//! Community load-order rules: downloaded on demand, cached per game in
//! `<config dir>/<game_id>/community-rules.json`, and parsed by the adapter.

use std::fs;
use std::path::Path;
use std::time::Duration;

use oxisort_core::{GameAdapter, RuleSet};
use serde::Serialize;

use crate::error::CommandError;
use crate::remote_db;
use crate::settings::{self, CommunityRulesSource};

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

/// The cached rules, or `None` if they were never downloaded.
pub fn load(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Option<(RuleSet, u64)>, CommandError> {
    let Some((bytes, modified_at)) = remote_db::read_cache(base, game_id, FILE_NAME) else {
        return Ok(None);
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    let rules = adapter.parse_community_rules(&text)?;
    Ok(Some((rules, modified_at)))
}

/// Reads the configured source, checks that the adapter can parse it, then caches it.
pub fn update(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<RuleSet, CommandError> {
    let source = settings::load(base, game_id).community_rules_source;
    let text = source_text(&source, game_id, adapter)?;
    let rules = adapter.parse_community_rules(&text)?;
    remote_db::write_cache(base, game_id, FILE_NAME, text.as_bytes())?;
    Ok(rules)
}

pub fn validate_source(
    source: &CommunityRulesSource,
    adapter: &dyn GameAdapter,
) -> Result<(), CommandError> {
    match source {
        CommunityRulesSource::Default => Ok(()),
        CommunityRulesSource::Url(url) => validate_url(url),
        CommunityRulesSource::File(path) => {
            let text = read_local(path)?;
            adapter.parse_community_rules(&text)?;
            Ok(())
        }
    }
}

fn source_text(
    source: &CommunityRulesSource,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<String, CommandError> {
    match source {
        CommunityRulesSource::Default => {
            let url = adapter.community_rules_url().ok_or_else(|| {
                CommandError::Unavailable(format!("{game_id} has no community rules"))
            })?;
            remote_db::download_text(url, DOWNLOAD_TIMEOUT)
        }
        CommunityRulesSource::Url(url) => {
            validate_url(url)?;
            remote_db::download_text(url, DOWNLOAD_TIMEOUT)
        }
        CommunityRulesSource::File(path) => read_local(path),
    }
}

fn validate_url(url: &str) -> Result<(), CommandError> {
    let parsed = reqwest::Url::parse(url).ok();
    if parsed
        .as_ref()
        .is_some_and(|url| matches!(url.scheme(), "http" | "https") && url.host().is_some())
    {
        Ok(())
    } else {
        Err(CommandError::Unavailable(
            "Community rules URL must be a valid http:// or https:// URL".into(),
        ))
    }
}

fn read_local(path: &Path) -> Result<String, CommandError> {
    fs::read_to_string(path).map_err(|error| {
        CommandError::File(format!("Community rules file {}: {error}", path.display()))
    })
}

/// Number of distinct mods a rule set mentions.
pub fn mod_count(rules: &RuleSet) -> u32 {
    let mut ids: std::collections::HashSet<&str> =
        rules.relations.keys().map(String::as_str).collect();
    ids.extend(rules.tier_members.values().flatten().map(String::as_str));
    u32::try_from(ids.len()).unwrap_or(u32::MAX)
}
