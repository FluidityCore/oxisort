//! Community load-order rules: downloaded on demand, cached per game in
//! `<config dir>/<game_id>/community-rules.json`, and parsed by the adapter.

use std::path::Path;

use oxisort_core::{GameAdapter, RuleSet};
use serde::Serialize;

use crate::database_source::{self, Database};
use crate::error::CommandError;
use crate::remote_db;

const DATABASE: Database = Database::CommunityRules;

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
    let Some((bytes, modified_at)) = remote_db::read_cache(base, game_id, DATABASE.file_name())
    else {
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
    database_source::update_cached(base, game_id, DATABASE, adapter, |bytes| {
        adapter.parse_community_rules(database_source::utf8(bytes)?)
    })
}

/// Number of distinct mods a rule set mentions.
pub fn mod_count(rules: &RuleSet) -> u32 {
    let mut ids: std::collections::HashSet<&str> =
        rules.relations.keys().map(String::as_str).collect();
    ids.extend(rules.tier_members.values().flatten().map(String::as_str));
    u32::try_from(ids.len()).unwrap_or(u32::MAX)
}
