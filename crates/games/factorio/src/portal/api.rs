//! The portal API's answers, with the fields Oxisort uses
//! (wiki.factorio.com/Mod_portal_API). Unknown fields are ignored.

use serde::{Deserialize, Serialize};

/// One release of a mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortalRelease {
    /// Portal path of the zip, starting with `/download/`.
    pub download_url: String,
    /// `{name}_{version}.zip`.
    pub file_name: String,
    pub version: String,
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub released_at: Option<String>,
    #[serde(default)]
    pub info_json: ReleaseInfo,
}

/// The parts of the release's `info.json` the portal repeats.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ReleaseInfo {
    /// The game's major.minor the release is made for, e.g. `2.0`.
    #[serde(default)]
    pub factorio_version: Option<String>,
    /// As written in `info.json`, e.g. `? some-mod >= 1.2.0`. The mod list
    /// (`/api/mods`) leaves them out.
    #[serde(default)]
    pub dependencies: Vec<String>,
}

/// A mod as the portal lists it (`GET /api/mods`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct PortalMod {
    pub name: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub downloads_count: u64,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub score: Option<f64>,
    /// Path on [`super::ASSETS_URL`].
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub latest_release: Option<PortalRelease>,
}

impl PortalMod {
    /// The thumbnail's full URL.
    pub fn thumbnail_url(&self) -> Option<String> {
        let path = self.thumbnail.as_deref()?;
        let path = path.trim();
        (!path.is_empty() && !path.contains("://"))
            .then(|| format!("{}/{}", super::ASSETS_URL, path.trim_start_matches('/')))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortalLicense {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: Option<String>,
}

/// A mod with its details and every release (`GET /api/mods/{name}/full`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct PortalModFull {
    #[serde(flatten)]
    pub summary: PortalMod,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub changelog: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub license: Option<PortalLicense>,
    #[serde(default)]
    pub deprecated: bool,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub releases: Vec<PortalRelease>,
}

/// `GET /api/mods`; the pagination is ignored since Oxisort asks for every
/// mod at once.
#[derive(Deserialize)]
pub(crate) struct ModList {
    #[serde(default)]
    pub results: Vec<PortalMod>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::fixtures;

    #[test]
    fn reads_a_full_mod() {
        let full: PortalModFull = serde_json::from_str(fixtures::FULL_A).expect("valid fixture");
        assert_eq!(full.summary.name, "test-mod-a");
        assert_eq!(full.releases.len(), 3);
        assert_eq!(
            full.releases[1].info_json.factorio_version.as_deref(),
            Some("2.0")
        );
        assert_eq!(full.license.map(|l| l.title).as_deref(), Some("MIT"));
    }

    #[test]
    fn reads_the_mod_list() {
        let list: ModList = serde_json::from_str(fixtures::LIST).expect("valid fixture");
        assert_eq!(list.results.len(), 4);
        assert!(list.results[0].latest_release.is_some());
    }

    #[test]
    fn thumbnails_live_on_the_assets_host() {
        let list: ModList = serde_json::from_str(fixtures::LIST).expect("valid fixture");
        assert_eq!(
            list.results[0].thumbnail_url().as_deref(),
            Some("https://assets-mod.factorio.com/assets/test-a.thumb.png")
        );
        assert_eq!(list.results[1].thumbnail_url(), None);
    }
}
