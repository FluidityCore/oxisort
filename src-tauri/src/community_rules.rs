//! Community load-order rules: downloaded on demand, cached per game in
//! `<config dir>/<game_id>/community-rules.json`, and parsed by the adapter.

use std::path::Path;
use std::time::Duration;

use oxisort_core::{GameAdapter, RuleSet};
use serde::Serialize;

use crate::error::CommandError;
use crate::remote_db;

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

/// Downloads, checks that the adapter can parse it, then caches it.
pub fn update(
    base: &Path,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<RuleSet, CommandError> {
    let url = adapter
        .community_rules_url()
        .ok_or_else(|| CommandError::Internal(format!("{game_id} has no community rules")))?;
    let text = remote_db::download_text(url, DOWNLOAD_TIMEOUT)?;
    let rules = adapter.parse_community_rules(&text)?;
    remote_db::write_cache(base, game_id, FILE_NAME, text.as_bytes())?;
    Ok(rules)
}

/// Number of distinct mods a rule set mentions.
pub fn mod_count(rules: &RuleSet) -> u32 {
    let mut ids: std::collections::HashSet<&str> =
        rules.relations.keys().map(String::as_str).collect();
    ids.extend(rules.tier_members.values().flatten().map(String::as_str));
    u32::try_from(ids.len()).unwrap_or(u32::MAX)
}
