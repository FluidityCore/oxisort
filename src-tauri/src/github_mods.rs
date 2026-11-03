//! Mods installed from GitHub releases. Which ones they are (repository, tag
//! and asset) is kept per game in `<config dir>/<game_id>/github-mods.json`,
//! keyed by the mod's folder in the game's install folder; installing, changing
//! the version and updating them work on those records.
// Adapted from RimSort app/windows/github_mods_panel.py and app/utils/github/*.py (GPL-3.0).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use oxisort_core::{GameAdapter, GamePaths};
use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::github_releases::{self as releases, Asset, Release, Repo};
use crate::mod_install;
use crate::settings::{read_json, write_json};
use crate::state::AppState;

/// Serializes the read-modify-write of the records file.
static FILE_LOCK: Mutex<()> = Mutex::new(());

/// A mod installed from a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// Name of the mod's folder in the game's install folder.
    pub folder: String,
    /// `owner/name`.
    pub repo: String,
    pub tag: String,
    pub asset: String,
    /// Update it in the background when the app starts.
    #[serde(default)]
    pub auto_update: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    mods: Vec<Record>,
}

fn records_path(base: &Path, game_id: &str) -> PathBuf {
    base.join(game_id).join("github-mods.json")
}

/// Missing or unreadable files fall back to no records.
pub fn load(base: &Path, game_id: &str) -> Vec<Record> {
    read_json::<Stored>(&records_path(base, game_id)).mods
}

fn update_records(
    base: &Path,
    game_id: &str,
    change: impl FnOnce(&mut Vec<Record>) -> Result<(), CommandError>,
) -> Result<(), CommandError> {
    let _guard = FILE_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let mut mods = load(base, game_id);
    change(&mut mods)?;
    write_json(&records_path(base, game_id), &Stored { mods })
}

/// Notes that `record.folder` holds `record`'s release. A mod that was already
/// recorded keeps its auto-update choice.
fn upsert(mods: &mut Vec<Record>, record: Record) {
    match mods.iter_mut().find(|found| found.folder == record.folder) {
        Some(found) => {
            found.repo = record.repo;
            found.tag = record.tag;
            found.asset = record.asset;
        }
        None => mods.push(record),
    }
}

/// A mod installed from a release, as the panel shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct GithubMod {
    pub mod_id: String,
    pub name: String,
    pub repo: String,
    pub tag: String,
    pub asset: String,
    pub auto_update: bool,
}

/// A newer release of an installed mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct GithubUpdate {
    pub mod_id: String,
    pub name: String,
    /// The release installed now.
    pub installed: String,
    /// The newer release.
    pub tag: String,
}

/// A mod an update failed for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct UpdateFailure {
    pub name: String,
    pub reason: String,
}

/// What updating mods did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct UpdateReport {
    /// Names of the mods now on their latest release.
    pub updated: Vec<String>,
    pub failed: Vec<UpdateFailure>,
}

impl UpdateReport {
    /// A report where every one of these mods failed for `error`.
    pub fn failing(mod_ids: &[String], error: &CommandError) -> Self {
        let reason = describe(error);
        Self {
            updated: Vec::new(),
            failed: mod_ids
                .iter()
                .map(|name| UpdateFailure {
                    name: name.clone(),
                    reason: reason.clone(),
                })
                .collect(),
        }
    }
}

/// A scanned mod that lives in the game's install folder.
struct LocalMod {
    id: String,
    name: String,
    folder: String,
}

/// Releases already fetched in one operation, by repository.
type Cache = HashMap<String, Vec<Release>>;

/// A game's install folder and mods, as the last scan found them.
pub struct Env {
    adapter: Arc<dyn GameAdapter>,
    paths: GamePaths,
    config_dir: PathBuf,
    game_id: String,
    local: Vec<LocalMod>,
}

impl Env {
    pub fn new(state: &AppState, game_id: &str) -> Result<Self, CommandError> {
        let adapter = state.adapter(game_id)?;
        let paths = state.with_game(game_id, |game| game.paths.clone())?;
        let install = adapter.install_dir(&paths).ok_or_else(|| {
            CommandError::Unavailable("This game does not support local mod installation".into())
        })?;
        let local = state.with_game(game_id, |game| {
            // The first copy of each id, as everywhere else.
            let mut seen = HashSet::new();
            game.mods
                .iter()
                .filter(|found| seen.insert(found.id.id.as_str()))
                .filter(|found| found.path.parent() == Some(install.as_path()))
                .filter_map(|found| {
                    Some(LocalMod {
                        id: found.id.id.clone(),
                        name: found.name.clone(),
                        folder: found.path.file_name()?.to_str()?.to_owned(),
                    })
                })
                .collect()
        })?;
        Ok(Self {
            adapter,
            paths,
            config_dir: state.config_dir.clone(),
            game_id: game_id.to_owned(),
            local,
        })
    }

    /// The recorded mods that are still installed.
    fn entries(&self) -> Vec<(Record, &LocalMod)> {
        load(&self.config_dir, &self.game_id)
            .into_iter()
            .filter_map(|record| {
                let found = self.local.iter().find(|m| m.folder == record.folder)?;
                Some((record, found))
            })
            .collect()
    }

    fn entry(&self, mod_id: &str) -> Result<(Record, &LocalMod), CommandError> {
        self.entries()
            .into_iter()
            .find(|(_, found)| found.id == mod_id)
            .ok_or_else(|| {
                CommandError::Unavailable(format!(
                    "{mod_id} wasn't installed from a GitHub release"
                ))
            })
    }

    pub fn list(&self) -> Vec<GithubMod> {
        self.entries()
            .into_iter()
            .map(|(record, found)| GithubMod {
                mod_id: found.id.clone(),
                name: found.name.clone(),
                repo: record.repo,
                tag: record.tag,
                asset: record.asset,
                auto_update: record.auto_update,
            })
            .collect()
    }

    /// Installs a release of the repository `input` names (a GitHub URL or an
    /// `owner/name`) as a new mod folder named like the repository.
    pub fn install(&self, input: &str, tag: &str, asset: &str) -> Result<String, CommandError> {
        let repo = releases::parse_repo(input)?;
        let list = releases::fetch_releases(&repo)?;
        let found = releases::find_asset(&list, tag, asset)?;
        self.apply(&repo, &repo.name, tag, found, false)?;
        Ok(repo.name)
    }

    /// Replaces the installed mod with another release of its repository.
    pub fn switch(&self, mod_id: &str, tag: &str, asset: &str) -> Result<(), CommandError> {
        let (record, _) = self.entry(mod_id)?;
        let repo = releases::parse_repo(&record.repo)?;
        let list = releases::fetch_releases(&repo)?;
        let found = releases::find_asset(&list, tag, asset)?;
        self.apply(&repo, &record.folder, tag, found, true)
    }

    /// Downloads `asset` into `folder` and records it.
    fn apply(
        &self,
        repo: &Repo,
        folder: &str,
        tag: &str,
        asset: &Asset,
        replace: bool,
    ) -> Result<(), CommandError> {
        mod_install::install_release(
            self.adapter.as_ref(),
            &self.paths,
            &asset.url,
            folder,
            replace,
        )?;
        let record = Record {
            folder: folder.to_owned(),
            repo: repo.slug(),
            tag: tag.to_owned(),
            asset: asset.name.clone(),
            auto_update: false,
        };
        update_records(&self.config_dir, &self.game_id, |mods| {
            upsert(mods, record);
            Ok(())
        })
    }

    pub fn set_auto_update(&self, mod_id: &str, enabled: bool) -> Result<(), CommandError> {
        let (record, _) = self.entry(mod_id)?;
        update_records(&self.config_dir, &self.game_id, |mods| {
            if let Some(found) = mods.iter_mut().find(|found| found.folder == record.folder) {
                found.auto_update = enabled;
            }
            Ok(())
        })
    }

    /// The mods whose repository has a newer stable release than the installed
    /// one. Fails only if no repository could be asked.
    pub fn check_updates(&self) -> Result<Vec<GithubUpdate>, CommandError> {
        let mut cache = Cache::new();
        let (mut updates, mut asked) = (Vec::new(), false);
        let mut failure = None;
        for (record, found) in self.entries() {
            match newer(&mut cache, &record) {
                Ok(release) => {
                    asked = true;
                    updates.extend(release.map(|release| GithubUpdate {
                        mod_id: found.id.clone(),
                        name: found.name.clone(),
                        installed: record.tag.clone(),
                        tag: release.tag,
                    }));
                }
                Err(error) => failure = failure.or(Some(error)),
            }
        }
        match failure {
            Some(error) if !asked => Err(error),
            _ => Ok(updates),
        }
    }

    /// Updates the mods with these ids to their latest stable release.
    pub fn update(&self, mod_ids: &[String]) -> UpdateReport {
        let mut cache = Cache::new();
        let mut report = UpdateReport::default();
        let failed = |name: &str, error: CommandError| UpdateFailure {
            name: name.to_owned(),
            reason: describe(&error),
        };
        for mod_id in mod_ids {
            match self.entry(mod_id) {
                Err(error) => report.failed.push(failed(mod_id, error)),
                Ok((record, found)) => match self.update_one(&mut cache, &record) {
                    Ok(true) => report.updated.push(found.name.clone()),
                    Ok(false) => {}
                    Err(error) => report.failed.push(failed(&found.name, error)),
                },
            }
        }
        report
    }

    /// Updates the mods that opted into automatic updates.
    pub fn auto_update(&self) -> UpdateReport {
        let ids: Vec<String> = self
            .entries()
            .into_iter()
            .filter(|(record, _)| record.auto_update)
            .map(|(_, found)| found.id.clone())
            .collect();
        self.update(&ids)
    }

    /// Whether the mod had a newer release, which is now installed.
    fn update_one(&self, cache: &mut Cache, record: &Record) -> Result<bool, CommandError> {
        let Some(release) = newer(cache, record)? else {
            return Ok(false);
        };
        let asset = releases::matching_asset(&release, &record.asset);
        let repo = releases::parse_repo(&record.repo)?;
        self.apply(&repo, &record.folder, &release.tag, asset, true)?;
        Ok(true)
    }
}

/// The latest stable release of the record's repository when it isn't the installed one.
fn newer(cache: &mut Cache, record: &Record) -> Result<Option<Release>, CommandError> {
    if !cache.contains_key(&record.repo) {
        let repo = releases::parse_repo(&record.repo)?;
        cache.insert(record.repo.clone(), releases::fetch_releases(&repo)?);
    }
    Ok(releases::latest_stable(&cache[&record.repo])
        .filter(|latest| latest.tag != record.tag)
        .cloned())
}

pub(crate) fn describe(error: &CommandError) -> String {
    match error {
        CommandError::Unavailable(text)
        | CommandError::File(text)
        | CommandError::Network(text)
        | CommandError::Internal(text) => text.clone(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(folder: &str, tag: &str) -> Record {
        Record {
            folder: folder.into(),
            repo: "owner/repo".into(),
            tag: tag.into(),
            asset: format!("{folder}.zip"),
            auto_update: false,
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_new_game_has_no_records() {
        assert!(load(&temp_dir("github-none"), "rimworld").is_empty());
    }

    #[test]
    fn records_are_kept_per_game_and_survive_a_reload() {
        let base = temp_dir("github-records");
        update_records(&base, "rimworld", |mods| {
            upsert(mods, record("a", "v1"));
            upsert(mods, record("b", "v2"));
            Ok(())
        })
        .expect("saved");
        assert!(base.join("rimworld").join("github-mods.json").is_file());
        let mods = load(&base, "rimworld");
        assert_eq!(mods, [record("a", "v1"), record("b", "v2")]);
        assert!(load(&base, "zomboid").is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_new_release_keeps_the_auto_update_choice() {
        let mut mods = vec![Record {
            auto_update: true,
            ..record("a", "v1")
        }];
        upsert(&mut mods, record("a", "v2"));
        assert_eq!(mods.len(), 1);
        assert_eq!(mods[0].tag, "v2");
        assert!(mods[0].auto_update);
    }

    #[test]
    fn records_without_the_auto_update_field_still_load() {
        let base = temp_dir("github-old");
        let dir = base.join("rimworld");
        std::fs::create_dir_all(&dir).expect("folder");
        std::fs::write(
            dir.join("github-mods.json"),
            r#"{"mods":[{"folder":"a","repo":"o/r","tag":"v1","asset":"a.zip"}]}"#,
        )
        .expect("file");
        let mods = load(&base, "rimworld");
        assert_eq!(mods.len(), 1);
        assert!(!mods[0].auto_update);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_broken_file_falls_back_to_no_records() {
        let base = temp_dir("github-broken");
        let dir = base.join("rimworld");
        std::fs::create_dir_all(&dir).expect("folder");
        std::fs::write(dir.join("github-mods.json"), "{not json").expect("file");
        assert!(load(&base, "rimworld").is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }
}
