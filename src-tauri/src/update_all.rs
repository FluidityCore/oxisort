//! Looking for newer versions of every installed mod at once and updating all
//! of them: GitHub mods get their latest release, Workshop mods are downloaded
//! again with SteamCMD when it is installed and through Steam otherwise.
//!
//! The sources of updates sit behind [`UpdateSources`], so the decisions here
//! are tested with fake ones; the real ones are in `commands/updates.rs`.

use serde::Serialize;

use crate::commands::subscribe::{self, SubscribeFailure};
use crate::commands::updates::ModUpdate;
use crate::error::CommandError;
use crate::github_mods::{self, GithubUpdate, UpdateReport};
use crate::steam_helper::Outcome;

/// Everything the game's mods can be updated from.
pub trait UpdateSources {
    /// Installed GitHub mods with a newer release.
    fn github_updates(&self) -> Result<Vec<GithubUpdate>, CommandError>;
    /// Updates these GitHub mods to their latest release.
    fn update_github(&self, mod_ids: &[String]) -> UpdateReport;
    /// Installed Workshop mods that changed on Steam since they were installed.
    fn workshop_updates(&self) -> Result<Vec<ModUpdate>, CommandError>;
    fn steamcmd_installed(&self) -> bool;
    /// Starts downloading these Workshop items with SteamCMD, in the background.
    fn steamcmd_download(&self, ids: &[String]) -> Result<(), CommandError>;
    /// Asks Steam to download these Workshop items again.
    fn steam_download(&self, ids: &[String]) -> Result<Outcome, CommandError>;
}

/// The mods that have an update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct AvailableUpdates {
    pub workshop: Vec<ModUpdate>,
    pub github: Vec<GithubUpdate>,
    /// Why GitHub couldn't be asked, when the Workshop could.
    pub github_error: Option<String>,
}

/// What downloads a Workshop update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
pub enum WorkshopRoute {
    /// A background download the caller follows with the SteamCMD status.
    SteamCmd,
    /// Steam downloads the items itself, in the background.
    Steam,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct WorkshopUpdate {
    /// `None` when there was nothing to update.
    pub route: Option<WorkshopRoute>,
    /// Ids whose download was started.
    pub started: Vec<String>,
    pub failed: Vec<SubscribeFailure>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct UpdateAllReport {
    pub github: UpdateReport,
    pub workshop: WorkshopUpdate,
}

/// The updates of every source. The Workshop must be reachable; GitHub only
/// reports why it wasn't, so the other source's updates still show.
pub fn check(sources: &dyn UpdateSources) -> Result<AvailableUpdates, CommandError> {
    let workshop = sources.workshop_updates()?;
    let (github, github_error) = match sources.github_updates() {
        Ok(found) => (found, None),
        Err(error) => (Vec::new(), Some(github_mods::describe(&error))),
    };
    Ok(AvailableUpdates {
        workshop,
        github,
        github_error,
    })
}

/// Updates these GitHub mods and Workshop items. A failure of one source never
/// stops the other.
pub fn update_all(
    sources: &dyn UpdateSources,
    github_ids: &[String],
    workshop_ids: &[String],
) -> UpdateAllReport {
    let github = if github_ids.is_empty() {
        UpdateReport::default()
    } else {
        sources.update_github(github_ids)
    };
    UpdateAllReport {
        github,
        workshop: update_workshop(sources, workshop_ids),
    }
}

fn update_workshop(sources: &dyn UpdateSources, ids: &[String]) -> WorkshopUpdate {
    // One item can hold several outdated mods (Project Zomboid): fetch it once.
    let mut seen = std::collections::HashSet::new();
    let unique: Vec<String> = ids.iter().filter(|id| seen.insert(*id)).cloned().collect();
    let ids = unique.as_slice();
    if ids.is_empty() {
        return WorkshopUpdate::default();
    }
    if sources.steamcmd_installed() {
        let started = sources.steamcmd_download(ids).map(|()| ids.to_vec());
        return finished(WorkshopRoute::SteamCmd, ids, started);
    }
    let started = sources.steam_download(ids).map(|outcome| {
        let result = subscribe::result(ids, &outcome);
        (result.subscribed, result.failed)
    });
    match started {
        Ok((subscribed, failed)) => WorkshopUpdate {
            route: Some(WorkshopRoute::Steam),
            started: subscribed,
            failed,
        },
        Err(error) => finished(WorkshopRoute::Steam, ids, Err(error)),
    }
}

/// A route that either started every item or failed as a whole.
fn finished(
    route: WorkshopRoute,
    ids: &[String],
    started: Result<Vec<String>, CommandError>,
) -> WorkshopUpdate {
    match started {
        Ok(started) => WorkshopUpdate {
            route: Some(route),
            started,
            failed: Vec::new(),
        },
        Err(error) => {
            let reason = github_mods::describe(&error);
            WorkshopUpdate {
                route: Some(route),
                started: Vec::new(),
                failed: ids
                    .iter()
                    .map(|id| SubscribeFailure {
                        workshop_id: id.clone(),
                        reason: reason.clone(),
                    })
                    .collect(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::github_mods::UpdateFailure;
    use crate::steam_helper::Failure;

    /// Fake sources that answer with canned data and note what they were asked.
    #[derive(Default)]
    struct Fake {
        github: Vec<GithubUpdate>,
        github_fails: bool,
        workshop: Vec<ModUpdate>,
        workshop_fails: bool,
        steamcmd: bool,
        steamcmd_refuses: bool,
        steam: Option<Outcome>,
        calls: RefCell<Vec<String>>,
    }

    impl Fake {
        fn note(&self, call: String) {
            self.calls.borrow_mut().push(call);
        }

        fn calls(&self) -> Vec<String> {
            self.calls.borrow().clone()
        }
    }

    impl UpdateSources for Fake {
        fn github_updates(&self) -> Result<Vec<GithubUpdate>, CommandError> {
            if self.github_fails {
                return Err(CommandError::Network("GitHub is down".into()));
            }
            Ok(self.github.clone())
        }

        fn update_github(&self, mod_ids: &[String]) -> UpdateReport {
            self.note(format!("github {}", mod_ids.join(",")));
            UpdateReport {
                updated: mod_ids.to_vec(),
                failed: vec![UpdateFailure {
                    name: "broken".into(),
                    reason: "bad zip".into(),
                }],
            }
        }

        fn workshop_updates(&self) -> Result<Vec<ModUpdate>, CommandError> {
            if self.workshop_fails {
                return Err(CommandError::Network("Steam is down".into()));
            }
            Ok(self.workshop.clone())
        }

        fn steamcmd_installed(&self) -> bool {
            self.steamcmd
        }

        fn steamcmd_download(&self, ids: &[String]) -> Result<(), CommandError> {
            self.note(format!("steamcmd {}", ids.join(",")));
            if self.steamcmd_refuses {
                return Err(CommandError::Unavailable("A download is running".into()));
            }
            Ok(())
        }

        fn steam_download(&self, ids: &[String]) -> Result<Outcome, CommandError> {
            self.note(format!("steam {}", ids.join(",")));
            self.steam
                .clone()
                .ok_or_else(|| CommandError::Unavailable("Steam isn't running".into()))
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    fn github(mod_id: &str) -> GithubUpdate {
        GithubUpdate {
            mod_id: mod_id.into(),
            name: mod_id.into(),
            installed: "v1".into(),
            tag: "v2".into(),
        }
    }

    fn workshop(mod_id: &str, remote_id: &str) -> ModUpdate {
        ModUpdate {
            mod_id: mod_id.into(),
            title: mod_id.into(),
            local_updated: 1,
            remote_updated: 2,
            remote_id: remote_id.into(),
            url: String::new(),
        }
    }

    #[test]
    fn checking_lists_the_updates_of_both_sources() {
        let sources = Fake {
            github: vec![github("gh.mod")],
            workshop: vec![workshop("ws.mod", "11")],
            ..Fake::default()
        };
        let found = check(&sources).expect("checked");
        assert_eq!(found.github, vec![github("gh.mod")]);
        assert_eq!(found.workshop, vec![workshop("ws.mod", "11")]);
        assert_eq!(found.github_error, None);
    }

    #[test]
    fn checking_keeps_the_workshop_updates_when_github_is_down() {
        let sources = Fake {
            workshop: vec![workshop("ws.mod", "11")],
            github_fails: true,
            ..Fake::default()
        };
        let found = check(&sources).expect("checked");
        assert_eq!(found.workshop.len(), 1);
        assert!(found.github.is_empty());
        assert_eq!(found.github_error.as_deref(), Some("GitHub is down"));
    }

    #[test]
    fn checking_fails_when_the_workshop_cannot_be_asked() {
        let sources = Fake {
            workshop_fails: true,
            ..Fake::default()
        };
        assert!(matches!(check(&sources), Err(CommandError::Network(_))));
    }

    #[test]
    fn updates_github_and_downloads_the_workshop_with_steamcmd_when_installed() {
        let sources = Fake {
            steamcmd: true,
            ..Fake::default()
        };
        let report = update_all(&sources, &ids(&["gh.mod"]), &ids(&["11", "22"]));
        assert_eq!(report.github.updated, ids(&["gh.mod"]));
        assert_eq!(report.github.failed.len(), 1);
        assert_eq!(report.workshop.route, Some(WorkshopRoute::SteamCmd));
        assert_eq!(report.workshop.started, ids(&["11", "22"]));
        assert!(report.workshop.failed.is_empty());
        assert_eq!(sources.calls(), ["github gh.mod", "steamcmd 11,22"]);
    }

    #[test]
    fn falls_back_to_steam_without_steamcmd_and_reports_each_item() {
        let sources = Fake {
            steam: Some(Outcome {
                succeeded: ids(&["11"]),
                failed: vec![Failure {
                    id: "22".into(),
                    reason: "Access denied".into(),
                }],
            }),
            ..Fake::default()
        };
        let report = update_all(&sources, &[], &ids(&["11", "22"]));
        assert_eq!(report.workshop.route, Some(WorkshopRoute::Steam));
        assert_eq!(report.workshop.started, ids(&["11"]));
        assert_eq!(
            report.workshop.failed,
            vec![SubscribeFailure {
                workshop_id: "22".into(),
                reason: "Access denied".into(),
            }]
        );
        assert_eq!(sources.calls(), ["steam 11,22"]);
    }

    #[test]
    fn a_route_that_cannot_start_fails_every_item_with_the_reason() {
        for steamcmd in [true, false] {
            let sources = Fake {
                steamcmd,
                steamcmd_refuses: true,
                ..Fake::default()
            };
            let report = update_all(&sources, &[], &ids(&["11", "22"]));
            assert!(report.workshop.started.is_empty());
            let reasons: Vec<&str> = report
                .workshop
                .failed
                .iter()
                .map(|failure| failure.reason.as_str())
                .collect();
            let expected = if steamcmd {
                "A download is running"
            } else {
                "Steam isn't running"
            };
            assert_eq!(reasons, [expected, expected]);
        }
    }

    #[test]
    fn asks_no_source_when_there_is_nothing_to_update() {
        let sources = Fake {
            steamcmd: true,
            ..Fake::default()
        };
        let report = update_all(&sources, &[], &[]);
        assert_eq!(report, UpdateAllReport::default());
        assert!(sources.calls().is_empty());
    }

    #[test]
    fn an_item_listed_by_several_mods_is_downloaded_once() {
        let sources = Fake {
            steamcmd: true,
            ..Fake::default()
        };
        update_all(&sources, &[], &ids(&["11", "22", "11"]));
        assert_eq!(sources.calls(), ["steamcmd 11,22"]);
    }
}
