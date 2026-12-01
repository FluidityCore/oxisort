//! The portal API's answers, with the fields Oxisort uses
//! (wiki.factorio.com/Mod_portal_API). Unknown fields are ignored.
//!
//! The catalog holds some odd entries (no latest release, very old releases
//! without dependencies), so a `null` reads as the field's default, and a
//! release or mod that lacks what Oxisort needs is left out instead of
//! failing the whole list.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

/// `null` reads as the type's default.
fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// A value that doesn't have the expected shape reads as absent.
fn lenient<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(value.and_then(|value| serde_json::from_value(value).ok()))
}

/// The items of a list that have the expected shape; the others are dropped.
fn lenient_list<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let values = Option::<Vec<serde_json::Value>>::deserialize(deserializer)?;
    Ok(values
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| serde_json::from_value(value).ok())
        .collect())
}

/// One release of a mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct PortalRelease {
    /// Portal path of the zip, starting with `/download/`.
    pub download_url: String,
    /// `{name}_{version}.zip`.
    pub file_name: String,
    pub version: String,
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = String)]
    pub sha1: String,
    #[serde(default)]
    pub released_at: Option<String>,
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = ReleaseInfo)]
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
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = Vec<String>)]
    pub dependencies: Vec<String>,
}

/// A mod as the portal lists it (`GET /api/mods`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct PortalMod {
    pub name: String,
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = String)]
    pub title: String,
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = String)]
    pub owner: String,
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = String)]
    pub summary: String,
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = u64)]
    pub downloads_count: u64,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub score: Option<f64>,
    /// Path on [`super::ASSETS_URL`].
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default, deserialize_with = "lenient")]
    #[specta(type = Option<PortalRelease>)]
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
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = Vec<String>)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub license: Option<PortalLicense>,
    #[serde(default, deserialize_with = "null_default")]
    #[specta(type = bool)]
    pub deprecated: bool,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default, deserialize_with = "lenient_list")]
    #[specta(type = Vec<PortalRelease>)]
    pub releases: Vec<PortalRelease>,
}

/// `GET /api/mods`; the pagination is ignored since Oxisort asks for every
/// mod at once.
#[derive(Deserialize)]
pub(crate) struct ModList {
    #[serde(default, deserialize_with = "lenient_list")]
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

    /// Shapes seen in the real catalog (25,539 mods, December 2026): no
    /// latest release, a score of 0, fields Oxisort doesn't use, an old
    /// release without `dependencies`; plus what a bad entry could be.
    #[test]
    fn reads_the_odd_entries_of_the_real_catalog() {
        let list: ModList = serde_json::from_str(fixtures::ODD_LIST).expect("valid fixture");
        let names: Vec<&str> = list.results.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["no-release", "null-fields", "extras"]);
        assert_eq!(list.results[0].latest_release, None);
        assert_eq!(list.results[0].score, Some(0.0));
        assert_eq!(list.results[1].title, "");
        assert_eq!(list.results[1].downloads_count, 0);
        assert_eq!(
            list.results[1].latest_release, None,
            "a release without a zip is left out"
        );
        assert_eq!(
            list.results[2]
                .latest_release
                .as_ref()
                .map(|r| r.version.as_str()),
            Some("1.0.0")
        );
    }

    #[test]
    fn reads_an_old_mod_without_dependencies_or_license() {
        let full: PortalModFull = serde_json::from_str(fixtures::OLD_FULL).expect("valid fixture");
        assert_eq!(
            full.releases.len(),
            2,
            "the release without a version is left out"
        );
        assert!(full.releases[0].info_json.dependencies.is_empty());
        assert_eq!(
            full.releases[0].info_json.factorio_version.as_deref(),
            Some("0.12")
        );
        assert!(full.tags.is_empty() && full.license.is_none() && !full.deprecated);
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
