//! Updates every database a game has in one go, for the "update on startup"
//! option: each database in its own thread, one failure never stops the rest.

use std::path::Path;
use std::thread;

use oxisort_core::GameAdapter;
use serde::Serialize;

use crate::catalog::{self, Catalog};
use crate::community_rules;
use crate::database_source::{Database, DatabaseSource};
use crate::error::CommandError;
use crate::no_version_warning;
use crate::replacements;
use crate::settings::{self, GameSettings};

#[derive(Debug, Serialize, specta::Type)]
pub struct DatabaseFailure {
    pub database: Database,
    pub error: CommandError,
}

/// What an update-all did: the databases it refreshed and the ones that failed.
#[derive(Debug, Serialize, specta::Type)]
pub struct DatabasesUpdate {
    pub updated: Vec<Database>,
    pub failed: Vec<DatabaseFailure>,
}

/// The report, plus the new catalog so the app can start using it.
pub struct Outcome {
    pub report: DatabasesUpdate,
    pub catalog: Option<Catalog>,
}

type Update = Result<Option<Catalog>, CommandError>;

/// A database with the game's own source needs the game to have one.
fn applies(database: Database, settings: &GameSettings, adapter: &dyn GameAdapter) -> bool {
    *settings.source(database) != DatabaseSource::Default || database.default_url(adapter).is_some()
}

fn update_one(base: &Path, game_id: &str, adapter: &dyn GameAdapter, database: Database) -> Update {
    match database {
        Database::CommunityRules => community_rules::update(base, game_id, adapter).map(|_| None),
        Database::Catalog => catalog::update(base, game_id, adapter).map(Some),
        Database::Replacements => replacements::update(base, game_id, adapter).map(|_| None),
        Database::NoVersionWarning => {
            no_version_warning::update(base, game_id, adapter).map(|_| None)
        }
    }
}

pub fn update_all(base: &Path, game_id: &str, adapter: &dyn GameAdapter) -> Outcome {
    let settings = settings::load(base, game_id);
    let results = thread::scope(|scope| {
        let running: Vec<_> = Database::ALL
            .into_iter()
            .filter(|&database| applies(database, &settings, adapter))
            .map(|database| {
                let work = scope.spawn(move || update_one(base, game_id, adapter, database));
                (database, work)
            })
            .collect();
        running
            .into_iter()
            .map(|(database, work)| {
                let result = work.join().unwrap_or_else(|_| {
                    Err(CommandError::Internal(format!(
                        "{} update stopped unexpectedly",
                        database.label()
                    )))
                });
                (database, result)
            })
            .collect::<Vec<_>>()
    });
    collect(results)
}

fn collect(results: Vec<(Database, Update)>) -> Outcome {
    let mut outcome = Outcome {
        report: DatabasesUpdate {
            updated: Vec::new(),
            failed: Vec::new(),
        },
        catalog: None,
    };
    for (database, result) in results {
        match result {
            Ok(catalog) => {
                outcome.report.updated.push(database);
                outcome.catalog = outcome.catalog.or(catalog);
            }
            Err(error) => {
                log::warn!("{} update failed: {error:?}", database.label());
                outcome
                    .report
                    .failed
                    .push(DatabaseFailure { database, error });
            }
        }
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::ExampleGame;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("oxisort-update-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create dir");
        dir
    }

    #[test]
    fn a_game_without_databases_updates_nothing() {
        let dir = temp_dir("none");
        let outcome = update_all(&dir, "example", &ExampleGame);
        assert!(outcome.report.updated.is_empty() && outcome.report.failed.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn each_database_is_reported_on_its_own() {
        let dir = temp_dir("mixed");
        let rules = dir.join("rules.json");
        std::fs::write(&rules, "{}").expect("write rules");
        let mut settings = GameSettings::default();
        settings.set_source(Database::CommunityRules, DatabaseSource::File(rules));
        settings.set_source(Database::Catalog, DatabaseSource::Url("not a url".into()));
        settings::save(&dir, "example", &settings).expect("save settings");

        let outcome = update_all(&dir, "example", &ExampleGame);

        assert_eq!(outcome.report.updated, [Database::CommunityRules]);
        assert_eq!(outcome.report.failed.len(), 1);
        assert_eq!(outcome.report.failed[0].database, Database::Catalog);
        assert!(matches!(
            outcome.report.failed[0].error,
            CommandError::Unavailable(_)
        ));
        assert!(dir.join("example/community-rules.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
