//! Where each remote database comes from: the game's own URL, a URL the user
//! chose, or a local file. One source type and one resolver serve every
//! database, so a new database only names its cache file and parser here.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use oxisort_core::{AdapterError, GameAdapter};
use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::remote_db;
use crate::settings::{self, GameSettings};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum DatabaseSource {
    #[default]
    Default,
    Url(String),
    File(PathBuf),
}

/// The remote databases a game can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Database {
    CommunityRules,
    Catalog,
    Replacements,
    NoVersionWarning,
}

impl Database {
    pub const ALL: [Self; 4] = [
        Self::CommunityRules,
        Self::Catalog,
        Self::Replacements,
        Self::NoVersionWarning,
    ];

    /// Name used in error messages.
    pub fn label(self) -> &'static str {
        match self {
            Self::CommunityRules => "Community rules",
            Self::Catalog => "Steam DB",
            Self::Replacements => "Use This Instead",
            Self::NoVersionWarning => "No Version Warning",
        }
    }

    /// The cache file, inside the game's config folder.
    pub fn file_name(self) -> &'static str {
        match self {
            Self::CommunityRules => "community-rules.json",
            Self::Catalog => "catalog.json",
            Self::Replacements => "replacements.json.gz",
            Self::NoVersionWarning => "no_version_warning.xml",
        }
    }

    /// The catalog is tens of megabytes: allow a slow connection.
    fn timeout(self) -> Duration {
        Duration::from_secs(if self == Self::Catalog { 300 } else { 30 })
    }

    /// End-to-end tests point this at a local server; unset in normal use.
    fn url_var(self) -> &'static str {
        match self {
            Self::CommunityRules => "OXISORT_COMMUNITY_RULES_URL",
            Self::Catalog => "OXISORT_CATALOG_URL",
            Self::Replacements => "OXISORT_REPLACEMENTS_URL",
            Self::NoVersionWarning => "OXISORT_NO_VERSION_WARNING_URL",
        }
    }

    fn adapter_url(self, adapter: &dyn GameAdapter) -> Option<&'static str> {
        match self {
            Self::CommunityRules => adapter.community_rules_url(),
            Self::Catalog => adapter.catalog_url(),
            Self::Replacements => adapter.replacements_url(),
            Self::NoVersionWarning => adapter.no_version_warning_url(),
        }
    }

    /// The databases the game has its own URL for. The end-to-end override
    /// doesn't count: it stands in for a game's URL, it doesn't add one.
    pub fn offered_by(adapter: &dyn GameAdapter) -> Vec<Self> {
        Self::ALL
            .into_iter()
            .filter(|database| database.adapter_url(adapter).is_some())
            .collect()
    }

    /// The game's own URL for this database, if it has one.
    pub fn default_url(self, adapter: &dyn GameAdapter) -> Option<String> {
        remote_db::database_url(self.url_var(), self.adapter_url(adapter))
    }

    /// Checks that the adapter can parse `bytes` as this database.
    pub fn check(self, adapter: &dyn GameAdapter, bytes: &[u8]) -> Result<(), AdapterError> {
        match self {
            Self::CommunityRules => adapter.parse_community_rules(utf8(bytes)?).map(drop),
            Self::Catalog => adapter.parse_catalog(bytes).map(drop),
            Self::Replacements => adapter.parse_replacements(bytes).map(drop),
            Self::NoVersionWarning => adapter.parse_no_version_warning(bytes).map(drop),
        }
    }
}

/// Community rules are text; the adapter's parser takes a `&str`.
pub fn utf8(bytes: &[u8]) -> Result<&str, AdapterError> {
    std::str::from_utf8(bytes).map_err(|error| AdapterError::Malformed {
        path: PathBuf::new(),
        message: error.to_string(),
    })
}

impl GameSettings {
    /// The configured source of `database`.
    pub fn source(&self, database: Database) -> &DatabaseSource {
        match database {
            Database::CommunityRules => &self.community_rules_source,
            Database::Catalog => &self.catalog_source,
            Database::Replacements => &self.replacements_source,
            Database::NoVersionWarning => &self.no_version_warning_source,
        }
    }

    pub fn set_source(&mut self, database: Database, source: DatabaseSource) {
        match database {
            Database::CommunityRules => self.community_rules_source = source,
            Database::Catalog => self.catalog_source = source,
            Database::Replacements => self.replacements_source = source,
            Database::NoVersionWarning => self.no_version_warning_source = source,
        }
    }
}

/// Checks a source before it is saved: a URL must be a valid http(s) one, a
/// file must exist and hold something the adapter can parse.
pub fn validate(
    database: Database,
    source: &DatabaseSource,
    adapter: &dyn GameAdapter,
) -> Result<(), CommandError> {
    match source {
        DatabaseSource::Default => Ok(()),
        DatabaseSource::Url(url) => validate_url(database, url),
        DatabaseSource::File(path) => {
            database.check(adapter, &read_file(database, path)?)?;
            Ok(())
        }
    }
}

/// Reads the database from `source`; the default one comes from the game's URL.
pub fn read(
    database: Database,
    source: &DatabaseSource,
    game_id: &str,
    adapter: &dyn GameAdapter,
) -> Result<Vec<u8>, CommandError> {
    match source {
        DatabaseSource::Default => {
            let url = database.default_url(adapter).ok_or_else(|| {
                CommandError::Unavailable(format!("{game_id} has no {}", database.label()))
            })?;
            remote_db::download(&url, database.timeout())
        }
        DatabaseSource::Url(url) => {
            validate_url(database, url)?;
            remote_db::download(url, database.timeout())
        }
        DatabaseSource::File(path) => read_file(database, path),
    }
}

/// Reads the game's configured source of `database`, checks that `parse`
/// accepts it, then caches it.
pub fn update_cached<T>(
    base: &Path,
    game_id: &str,
    database: Database,
    adapter: &dyn GameAdapter,
    parse: impl FnOnce(&[u8]) -> Result<T, AdapterError>,
) -> Result<T, CommandError> {
    let source = settings::load(base, game_id).source(database).clone();
    let bytes = read(database, &source, game_id, adapter)?;
    let parsed = parse(&bytes).inspect_err(|error| {
        log::warn!(
            "{game_id}: the downloaded {} can't be read: {error}",
            database.label()
        );
    })?;
    remote_db::write_cache(base, game_id, database.file_name(), &bytes)?;
    Ok(parsed)
}

fn validate_url(database: Database, url: &str) -> Result<(), CommandError> {
    let valid = reqwest::Url::parse(url)
        .ok()
        .is_some_and(|url| matches!(url.scheme(), "http" | "https") && url.host().is_some());
    if valid {
        Ok(())
    } else {
        Err(CommandError::Unavailable(format!(
            "{} URL must be a valid http:// or https:// URL",
            database.label()
        )))
    }
}

fn read_file(database: Database, path: &Path) -> Result<Vec<u8>, CommandError> {
    fs::read(path).map_err(|error| {
        CommandError::File(format!(
            "{} file {}: {error}",
            database.label(),
            path.display()
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::ExampleGame;

    #[test]
    fn a_url_must_be_http_or_https_with_a_host() {
        for url in ["file:///db.json", "not a url", "ftp://host/db", "http://"] {
            let source = DatabaseSource::Url(url.into());
            let error = validate(Database::Catalog, &source, &ExampleGame).expect_err(url);
            assert!(
                matches!(&error, CommandError::Unavailable(message)
                    if message.starts_with("Steam DB URL") && message.contains("http://")),
                "{url}: {error:?}"
            );
        }
        let ok = DatabaseSource::Url("https://example.com/db.json".into());
        assert!(validate(Database::Catalog, &ok, &ExampleGame).is_ok());
    }

    #[test]
    fn a_missing_file_names_the_database_and_the_path() {
        let source = DatabaseSource::File("missing-db.json".into());
        let error = validate(Database::Replacements, &source, &ExampleGame).expect_err("missing");
        assert!(matches!(&error, CommandError::File(message)
            if message.contains("Use This Instead") && message.contains("missing-db.json")));
    }

    #[test]
    fn the_default_source_needs_the_game_to_have_that_database() {
        let error = read(
            Database::NoVersionWarning,
            &DatabaseSource::Default,
            "example",
            &ExampleGame,
        )
        .expect_err("example has none");
        assert!(matches!(&error, CommandError::Unavailable(message)
            if message == "example has no No Version Warning"));
    }

    #[test]
    fn a_game_offers_the_databases_it_has_a_url_for() {
        assert_eq!(
            Database::offered_by(&oxisort_rimworld::RimWorld),
            Database::ALL
        );
        assert!(Database::offered_by(&oxisort_zomboid::Zomboid).is_empty());
        assert!(Database::offered_by(&ExampleGame).is_empty());
    }

    #[test]
    fn each_database_has_its_own_cache_file() {
        let mut names: Vec<_> = Database::ALL.iter().map(|db| db.file_name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Database::ALL.len());
    }

    #[test]
    fn a_source_is_stored_per_database() {
        let mut settings = GameSettings::default();
        let url = DatabaseSource::Url("https://example.com/x".into());
        settings.set_source(Database::Replacements, url.clone());
        assert_eq!(settings.source(Database::Replacements), &url);
        assert_eq!(settings.source(Database::Catalog), &DatabaseSource::Default);
    }
}
