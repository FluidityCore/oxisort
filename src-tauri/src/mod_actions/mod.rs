//! Delete and convert actions on installed mods: delete keeping the `.dds`
//! textures, delete or re-install Workshop mods through Steam, re-download
//! SteamCMD mods, and convert mods between local, Workshop and SteamCMD.
//!
//! Adapted from RimSort app/views/deletion_menu.py and the "Workshop mods
//! options" of app/views/mods_panel.py (GPL-3.0).
//!
//! The folders go to the recycle bin through [`crate::commands::deletion`];
//! Steam is asked through the helper ([`crate::steam_helper`]) and SteamCMD
//! through its download job ([`crate::steamcmd`]).

pub mod files;
pub mod kind;
mod steam;

use std::path::PathBuf;

use serde::Serialize;

use crate::steamcmd::job::{DownloadJob, ItemState};

pub(crate) use self::steam::blocking;
pub use self::steam::{
    convert_to_local, convert_to_workshop, delete_and_unsubscribe, delete_keeping_dds, resubscribe,
};

/// A mod an action couldn't be done to.
#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct ModActionFailure {
    pub mod_id: String,
    pub reason: String,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct ModActionResult {
    /// Ids of the mods the action was done to.
    pub done: Vec<String>,
    pub failed: Vec<ModActionFailure>,
}

impl ModActionResult {
    pub(crate) fn fail(&mut self, mod_id: &str, reason: impl Into<String>) {
        self.failed.push(ModActionFailure {
            mod_id: mod_id.to_string(),
            reason: reason.into(),
        });
    }

    pub(crate) fn merge(&mut self, other: Self) {
        self.done.extend(other.done);
        self.failed.extend(other.failed);
    }
}

/// Deletes the local copy of each item the download got and linked, which
/// SteamCMD now provides. A copy of an item that already had something in the
/// mods folder is kept, since that item wasn't linked.
pub fn remove_replaced(job: &DownloadJob, replaces: &[(String, PathBuf)]) {
    let status = job.status();
    for (id, folder) in replaces {
        let linked = status.items.iter().any(|item| {
            item.id == *id && item.state == ItemState::Downloaded && item.detail.is_none()
        });
        if !linked {
            continue;
        }
        if let Err(error) = trash::delete(folder) {
            let reason = format!("downloaded, but the local copy couldn't be deleted: {error}");
            job.mark(id, ItemState::Failed, Some(reason));
        }
    }
}
