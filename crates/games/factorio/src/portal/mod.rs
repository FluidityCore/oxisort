//! The official mod portal, mods.factorio.com: browsing (no account),
//! choosing a compatible release, resolving required dependencies, and
//! installing zips downloaded with the user's own session or dropped by the
//! user. HTTP sits behind [`PortalHttp`], so everything here is tested with
//! JSON fixtures.
//!
//! Oxisort never checks the game's licence or origin, and downloads only
//! with the session the game itself saved (`player-data.json`).

mod api;
mod compat;
mod downloads;
mod install;
mod plan;
mod search;
mod session;
mod updates;

use std::path::Path;

pub use api::{PortalLicense, PortalMod, PortalModFull, PortalRelease, ReleaseInfo};
pub use compat::{is_compatible, newest_release};
pub use downloads::{DownloadedMod, new_mod_zips};
pub use install::{
    DropError, DropReport, DroppedFile, InstalledMod, Placed, check_download, download_release,
    install_dropped, still_missing, validate_zip,
};
pub use plan::{
    InstallPlan, LocalMods, MissingDependency, MissingReason, PlanConflict, PlannedMod,
    resolve_plan,
};
pub use search::{
    CACHE_MAX_AGE_SECS, PortalCache, PortalSearchHit, PortalSearchPage, fetch_full, portal_list,
    read_cache, search, write_cache,
};
pub use session::{PLAYER_DATA, Session, read_session};
pub use updates::{PortalUpdate, find_updates, plan_updates};

/// The portal; the only host that ever receives the user's session.
pub const PORTAL_HOST: &str = "mods.factorio.com";
pub const PORTAL_URL: &str = "https://mods.factorio.com";
/// Host of the thumbnails, whose paths the API gives relative.
pub const ASSETS_URL: &str = "https://assets-mod.factorio.com";

/// The portal page of a mod, for the user to open in a browser.
pub fn page_url(name: &str) -> String {
    format!("{PORTAL_URL}/mod/{name}")
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PortalError {
    /// The portal couldn't be reached or answered with an error. Never holds
    /// the session.
    #[error("mod portal: {0}")]
    Network(String),
    /// The portal has no such mod.
    #[error("the mod portal has no mod named {0}")]
    NotFound(String),
    /// The download needs the user to be logged in to the portal (it sent
    /// the login page instead of a zip).
    #[error("downloading from the mod portal needs a Factorio session")]
    NeedsSession,
    /// The portal answered with something that isn't what the API documents.
    #[error("unexpected mod portal answer: {0}")]
    Malformed(String),
    /// A downloaded file doesn't match the release's sha1.
    #[error("{0} doesn't match the portal's checksum")]
    Checksum(String),
    /// A zip that isn't the expected Factorio mod.
    #[error("{0}")]
    NotAMod(String),
    #[error("{0}")]
    File(String),
}

impl From<std::io::Error> for PortalError {
    fn from(error: std::io::Error) -> Self {
        Self::File(error.to_string())
    }
}

/// HTTP access to the portal. Implementations send requests only to
/// [`PORTAL_HOST`] and never log the session or put it in an error.
pub trait PortalHttp {
    /// The body of a GET to `path_and_query` on the portal (e.g.
    /// `/api/mods/some-mod/full`). A missing page is [`PortalError::NotFound`].
    fn get_json(&self, path_and_query: &str) -> Result<String, PortalError>;
    /// Downloads a release's `download_url` (a portal path starting with
    /// `/download/`) with the user's session into `dest`. A login page
    /// instead of a zip is [`PortalError::NeedsSession`] (see
    /// [`check_download`]).
    fn download(
        &self,
        download_url: &str,
        session: &Session,
        dest: &Path,
    ) -> Result<(), PortalError>;
}

#[cfg(test)]
mod fixtures;
