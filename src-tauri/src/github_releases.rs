//! The releases of a mod's GitHub repository: reading the repo from a URL,
//! listing its releases with the GitHub REST API and picking a zip asset.
// Adapted from RimSort app/utils/github/provider.py and updater.py (GPL-3.0).

use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::error::CommandError;
use crate::remote_db;

const API_URL_VAR: &str = "OXISORT_GITHUB_API_URL";
const DEFAULT_API_URL: &str = "https://api.github.com";
const USER_AGENT: &str = "Oxisort";
const API_TIMEOUT: Duration = Duration::from_secs(30);

/// A GitHub repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    pub owner: String,
    pub name: String,
}

impl Repo {
    /// `owner/name`, how records and the UI name the repository.
    pub fn slug(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }
}

/// A downloadable file attached to a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    /// Where it is downloaded from. The UI never sees it: the backend finds the
    /// asset again by release and name when asked to install it.
    #[serde(skip)]
    pub url: String,
}

/// A published release that has at least one zip asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Release {
    pub tag: String,
    /// Title of the release; the tag when it has none.
    pub name: String,
    /// Publication date as GitHub sends it (ISO 8601); empty when unknown.
    pub published_at: String,
    pub prerelease: bool,
    /// Zip assets only.
    pub assets: Vec<Asset>,
}

fn segment(text: &str) -> Option<&str> {
    let valid = !text.is_empty()
        && text != "."
        && text != ".."
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    valid.then_some(text)
}

fn invalid(input: &str) -> CommandError {
    CommandError::Unavailable(format!("{input} isn't a GitHub repository"))
}

/// The repository a GitHub URL (`https://github.com/owner/name`, with or
/// without `.git` or a deeper path) or an `owner/name` slug stands for.
pub fn parse_repo(input: &str) -> Result<Repo, CommandError> {
    let input = input.trim();
    let path = match input.split_once("://") {
        Some(("http" | "https", rest)) => {
            let (host, path) = rest.split_once('/').ok_or_else(|| invalid(input))?;
            if !matches!(host, "github.com" | "www.github.com") {
                return Err(invalid(input));
            }
            path.split(['?', '#']).next().unwrap_or("")
        }
        Some(_) => return Err(invalid(input)),
        None => input,
    };
    let mut parts = path.trim_matches('/').split('/');
    let (owner, name) = (parts.next(), parts.next());
    let name = name.map(|name| name.strip_suffix(".git").unwrap_or(name));
    match (owner.and_then(segment), name.and_then(segment)) {
        (Some(owner), Some(name)) => Ok(Repo {
            owner: owner.to_owned(),
            name: name.to_owned(),
        }),
        _ => Err(invalid(input)),
    }
}

fn is_zip_asset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.ends_with(".zip") && !name.starts_with("source code")
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn parse_asset(value: &Value) -> Option<Asset> {
    let name = text(value, "name");
    let url = text(value, "browser_download_url");
    (is_zip_asset(&name) && !url.is_empty()).then(|| Asset {
        name,
        size: value.get("size").and_then(Value::as_u64).unwrap_or(0),
        url,
    })
}

fn parse_release(value: &Value) -> Option<Release> {
    let tag = text(value, "tag_name");
    let draft = value.get("draft").and_then(Value::as_bool) == Some(true);
    let assets: Vec<Asset> = value
        .get("assets")
        .and_then(Value::as_array)
        .map(|assets| assets.iter().filter_map(parse_asset).collect())
        .unwrap_or_default();
    if tag.is_empty() || draft || assets.is_empty() {
        return None;
    }
    let title = text(value, "name");
    Some(Release {
        name: if title.is_empty() { tag.clone() } else { title },
        tag,
        published_at: text(value, "published_at"),
        prerelease: value.get("prerelease").and_then(Value::as_bool) == Some(true),
        assets,
    })
}

/// The releases in the JSON the API sent, newest first as it sends them. Drafts
/// and releases without a zip asset are left out.
pub fn parse_releases(json: &str) -> Result<Vec<Release>, CommandError> {
    let value: Value = serde_json::from_str(json)
        .map_err(|error| CommandError::Network(format!("Unexpected GitHub answer: {error}")))?;
    let list = value.as_array().ok_or_else(|| {
        CommandError::Network("Unexpected GitHub answer: not a list of releases".into())
    })?;
    Ok(list.iter().filter_map(parse_release).collect())
}

/// The API's address: `OXISORT_GITHUB_API_URL` (end-to-end tests point it at a
/// local server), else GitHub's.
fn api_url() -> String {
    remote_db::database_url(API_URL_VAR, Some(DEFAULT_API_URL))
        .unwrap_or_else(|| DEFAULT_API_URL.to_owned())
        .trim_end_matches('/')
        .to_owned()
}

/// Lists the releases of `repo`, unauthenticated. Blocks: run it off the main thread.
pub fn fetch_releases(repo: &Repo) -> Result<Vec<Release>, CommandError> {
    let url = format!(
        "{}/repos/{}/{}/releases?per_page=100",
        api_url(),
        repo.owner,
        repo.name
    );
    let json = remote_db::download_text_with_agent(&url, API_TIMEOUT, USER_AGENT)?;
    parse_releases(&json)
}

/// The newest release that isn't a pre-release.
pub fn latest_stable(releases: &[Release]) -> Option<&Release> {
    releases.iter().find(|release| !release.prerelease)
}

/// The asset called `name` in the release tagged `tag`.
pub fn find_asset<'a>(
    releases: &'a [Release],
    tag: &str,
    name: &str,
) -> Result<&'a Asset, CommandError> {
    releases
        .iter()
        .find(|release| release.tag == tag)
        .and_then(|release| release.assets.iter().find(|asset| asset.name == name))
        .ok_or_else(|| CommandError::Unavailable(format!("{name} isn't in release {tag}")))
}

/// The asset to install for an update: the one named like the installed one,
/// else the release's first.
pub fn matching_asset<'a>(release: &'a Release, installed: &str) -> &'a Asset {
    release
        .assets
        .iter()
        .find(|asset| asset.name == installed)
        .unwrap_or(&release.assets[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = r#"[
        {"tag_name": "v3", "name": "", "draft": true, "assets": [
            {"name": "mod.zip", "browser_download_url": "http://x/d.zip", "size": 1}]},
        {"tag_name": "v2.1-beta", "name": "Beta", "prerelease": true,
         "published_at": "2025-03-01T00:00:00Z", "assets": [
            {"name": "mod.zip", "browser_download_url": "http://x/b.zip", "size": 20}]},
        {"tag_name": "v2", "name": null, "published_at": "2025-02-01T00:00:00Z", "assets": [
            {"name": "Source code (zip)", "browser_download_url": "http://x/s.zip", "size": 5},
            {"name": "mod.tar.gz", "browser_download_url": "http://x/m.tgz", "size": 6},
            {"name": "mod.ZIP", "browser_download_url": "http://x/m.zip", "size": 30},
            {"name": "no-url.zip", "size": 7}]},
        {"tag_name": "v1", "name": "First", "assets": []}
    ]"#;

    #[test]
    fn reads_repositories_from_urls_and_slugs() {
        for input in [
            "https://github.com/owner/repo",
            "https://github.com/owner/repo.git",
            "https://www.github.com/owner/repo/releases/tag/v1?x=1",
            "http://github.com/owner/repo/",
            "owner/repo",
        ] {
            let repo = parse_repo(input).expect(input);
            assert_eq!(repo.slug(), "owner/repo", "{input}");
        }
    }

    #[test]
    fn rejects_other_hosts_and_unsafe_names() {
        for input in [
            "https://gitlab.com/owner/repo",
            "https://github.com/owner",
            "https://github.com/",
            "https://github.com.evil.org/owner/repo",
            "file:///owner/repo",
            "owner/../repo",
            "owner/re po",
            "",
        ] {
            assert!(parse_repo(input).is_err(), "{input}");
        }
    }

    #[test]
    fn keeps_published_releases_with_zip_assets() {
        let releases = parse_releases(JSON).expect("valid releases");
        let tags: Vec<&str> = releases.iter().map(|r| r.tag.as_str()).collect();
        assert_eq!(tags, ["v2.1-beta", "v2"]);
        assert_eq!(releases[1].name, "v2");
        let assets: Vec<&str> = releases[1].assets.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(assets, ["mod.ZIP"]);
        assert_eq!(releases[1].assets[0].size, 30);
        assert!(releases[0].prerelease);
    }

    #[test]
    fn rejects_answers_that_are_not_release_lists() {
        assert!(parse_releases("{\"message\": \"Not Found\"}").is_err());
        assert!(parse_releases("<html>").is_err());
        assert_eq!(parse_releases("[]").expect("empty list"), Vec::new());
    }

    #[test]
    fn picks_the_latest_stable_release_and_the_matching_asset() {
        let releases = parse_releases(JSON).expect("valid releases");
        let latest = latest_stable(&releases).expect("a stable release");
        assert_eq!(latest.tag, "v2");
        assert_eq!(matching_asset(latest, "mod.ZIP").name, "mod.ZIP");
        assert_eq!(matching_asset(latest, "old-name.zip").name, "mod.ZIP");
        assert_eq!(
            find_asset(&releases, "v2.1-beta", "mod.zip")
                .expect("asset")
                .url,
            "http://x/b.zip"
        );
        assert!(find_asset(&releases, "v2", "mod.zip").is_err());
        assert!(find_asset(&releases, "v9", "mod.zip").is_err());
    }
}
