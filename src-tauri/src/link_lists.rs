//! Remote mod lists hosted by Rentry or Steam Workshop.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use oxisort_core::{GameAdapter, GamePaths, RemoteVersion};
use reqwest::Url;
use reqwest::header::{COOKIE, REFERER, SET_COOKIE};
use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::error::CommandError;
use crate::mod_lists::ImportedList;
use crate::remote_db;

const TIMEOUT: Duration = Duration::from_secs(30);
const RENTRY_BASE: &str = "https://rentry.co";
const STEAM_BASE: &str = "https://api.steampowered.com";

#[derive(Debug, Serialize, specta::Type)]
pub struct SharedList {
    pub url: String,
    pub edit_code: String,
}

fn rentry_base() -> String {
    std::env::var("OXISORT_RENTRY_URL")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| RENTRY_BASE.into())
}

fn steam_base() -> String {
    std::env::var("OXISORT_STEAM_API_URL")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| STEAM_BASE.into())
}

pub fn rentry_raw_url(link: &str) -> Result<String, CommandError> {
    let parsed =
        Url::parse(link).map_err(|_| CommandError::Unavailable("Invalid Rentry URL".into()))?;
    if parsed.scheme() != "https"
        || !matches!(parsed.host_str(), Some("rentry.co" | "rentry.org"))
        || parsed.port().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(CommandError::Unavailable("Invalid Rentry URL".into()));
    }
    let slug = parsed
        .path()
        .trim_matches('/')
        .strip_suffix("/raw")
        .unwrap_or(parsed.path().trim_matches('/'));
    if slug.is_empty()
        || slug.contains('/')
        || !slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(CommandError::Unavailable("Invalid Rentry URL".into()));
    }
    Ok(format!(
        "{}/{slug}/raw",
        rentry_base().trim_end_matches('/')
    ))
}

pub fn read_rentry(link: &str) -> Result<String, CommandError> {
    remote_db::download_text(&rentry_raw_url(link)?, TIMEOUT)
}

pub fn read_link(link: &str) -> Result<String, CommandError> {
    let url = Url::parse(link).map_err(|_| CommandError::Unavailable("Invalid list URL".into()))?;
    if matches!(url.host_str(), Some("rentry.co" | "rentry.org")) {
        read_rentry(link)
    } else {
        crate::privatebin::read(link)
    }
}

fn csrf_cookie(headers: &reqwest::header::HeaderMap) -> Option<String> {
    headers
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find_map(|value| {
            value
                .split(';')
                .next()?
                .strip_prefix("csrftoken=")
                .map(str::to_owned)
        })
}

#[derive(Deserialize)]
struct RentryReply {
    status: String,
    url: Option<String>,
    edit_code: Option<String>,
}

pub fn share_rentry(text: &str) -> Result<SharedList, CommandError> {
    let base = rentry_base();
    let client = reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .build()
        .map_err(|error| CommandError::Network(error.to_string()))?;
    let token = get_csrf_token(&client, &base)?;
    let body = rentry_body(&token, text)?;
    let reply = post_rentry(&client, &base, &token, &body)?;
    parse_rentry_reply(&reply)
}

fn get_csrf_token(client: &reqwest::blocking::Client, base: &str) -> Result<String, CommandError> {
    let get = client
        .get(base)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|error| CommandError::Network(error.to_string()))?;
    csrf_cookie(get.headers())
        .ok_or_else(|| CommandError::Network("Rentry did not return a CSRF cookie".into()))
}

fn rentry_body(token: &str, text: &str) -> Result<String, CommandError> {
    let mut form = Url::parse("https://example.invalid/")
        .map_err(|error| CommandError::Internal(error.to_string()))?;
    form.query_pairs_mut()
        .append_pair("csrfmiddlewaretoken", token)
        .append_pair("text", text);
    Ok(form.query().unwrap_or_default().to_owned())
}

fn post_rentry(
    client: &reqwest::blocking::Client,
    base: &str,
    token: &str,
    body: &str,
) -> Result<String, CommandError> {
    client
        .post(format!("{}/api/new", base.trim_end_matches('/')))
        .header(COOKIE, format!("csrftoken={token}"))
        .header(REFERER, base)
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(body.to_owned())
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::text)
        .map_err(|error| CommandError::Network(error.to_string()))
}

fn parse_rentry_reply(text: &str) -> Result<SharedList, CommandError> {
    let reply: RentryReply = serde_json::from_str(text)
        .map_err(|error| CommandError::Network(format!("Invalid Rentry reply: {error}")))?;
    match (reply.status.as_str(), reply.url, reply.edit_code) {
        ("200", Some(url), Some(edit_code)) => Ok(SharedList { url, edit_code }),
        _ => Err(CommandError::Network("Rentry rejected the list".into())),
    }
}

pub fn collection_id(link: &str) -> Result<String, CommandError> {
    if !link.is_empty() && link.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(link.to_owned());
    }
    let parsed = Url::parse(link)
        .map_err(|_| CommandError::Unavailable("Invalid Workshop collection URL".into()))?;
    if parsed.scheme() != "https"
        || parsed.host_str() != Some("steamcommunity.com")
        || parsed.port().is_some()
        || !matches!(
            parsed.path(),
            "/sharedfiles/filedetails/" | "/workshop/filedetails/"
        )
    {
        return Err(CommandError::Unavailable(
            "Invalid Workshop collection URL".into(),
        ));
    }
    parsed
        .query_pairs()
        .find(|(key, _)| key == "id")
        .map(|(_, value)| value.to_string())
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(|| CommandError::Unavailable("Invalid Workshop collection URL".into()))
}

#[derive(Deserialize)]
struct CollectionReply {
    response: CollectionResponse,
}
#[derive(Deserialize)]
struct CollectionResponse {
    collectiondetails: Vec<CollectionDetails>,
}
#[derive(Deserialize)]
struct CollectionDetails {
    result: u32,
    #[serde(default)]
    children: Vec<CollectionChild>,
}
#[derive(Deserialize)]
struct CollectionChild {
    publishedfileid: String,
}

fn collection_children(text: &str) -> Result<Vec<String>, CommandError> {
    let reply: CollectionReply = serde_json::from_str(text)
        .map_err(|error| CommandError::Network(format!("Invalid Steam reply: {error}")))?;
    let details = reply
        .response
        .collectiondetails
        .into_iter()
        .next()
        .filter(|details| details.result == 1)
        .ok_or_else(|| CommandError::Unavailable("Workshop collection unavailable".into()))?;
    Ok(details
        .children
        .into_iter()
        .map(|child| child.publishedfileid)
        .collect())
}

pub fn fetch_collection(link: &str) -> Result<Vec<String>, CommandError> {
    let id = collection_id(link)?;
    let url = format!(
        "{}/ISteamRemoteStorage/GetCollectionDetails/v1/",
        steam_base().trim_end_matches('/')
    );
    let client = reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .build()
        .map_err(|error| CommandError::Network(error.to_string()))?;
    let text = client
        .post(&url)
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(format!("collectioncount=1&publishedfileids%5B0%5D={id}"))
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::text)
        .map_err(|error| CommandError::Network(error.to_string()))?;
    collection_children(&text)
}

/// Reads the Workshop collection at `link` and maps it onto the installed mods.
/// `cached` is the catalog already in memory; without it the saved one is used.
pub fn read_collection(
    link: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    base: &Path,
    key: &str,
    cached: Option<Arc<Catalog>>,
    is_installed: impl Fn(&str) -> bool,
) -> Result<ImportedList, CommandError> {
    let children = fetch_collection(link)?;
    let remote = adapter.installed_remote_versions(paths)?;
    let catalog = match cached {
        Some(found) => Some(found),
        None => crate::catalog::load(base, key, adapter)?.map(Arc::new),
    };
    Ok(map_collection(
        &children,
        &remote,
        catalog.as_deref(),
        is_installed,
    ))
}

pub fn map_collection(
    ids: &[String],
    installed: &[RemoteVersion],
    catalog: Option<&Catalog>,
    is_installed: impl Fn(&str) -> bool,
) -> ImportedList {
    let installed_by_remote: HashMap<&str, &str> = installed
        .iter()
        .map(|item| (item.remote_id.as_str(), item.mod_id.as_str()))
        .collect();
    let mut result = ImportedList {
        active: Vec::new(),
        missing: Vec::new(),
        copy_ids: Vec::new(),
    };
    for remote_id in ids {
        let catalog_item = catalog.and_then(|catalog| catalog.by_remote_id(remote_id));
        let mod_id = installed_by_remote
            .get(remote_id.as_str())
            .copied()
            .or_else(|| catalog_item.and_then(|item| item.mod_id.as_deref()));
        match mod_id {
            Some(id) if is_installed(id) => result.active.push(id.to_owned()),
            Some(id) => result.missing.push(id.to_owned()),
            None => result.missing.push(match catalog_item {
                Some(item) if !item.name.is_empty() => {
                    format!("Workshop {remote_id}: {}", item.name)
                }
                _ => format!("Workshop {remote_id}"),
            }),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_remote_links() {
        assert!(
            rentry_raw_url("https://rentry.co/abc")
                .unwrap()
                .ends_with("/abc/raw")
        );
        assert!(
            rentry_raw_url("https://rentry.org/abc/raw")
                .unwrap()
                .ends_with("/abc/raw")
        );
        assert!(rentry_raw_url("https://rentry.co.evil.test/abc").is_err());
        assert!(rentry_raw_url("http://rentry.co/abc").is_err());
        assert_eq!(
            collection_id("https://steamcommunity.com/sharedfiles/filedetails/?id=123").unwrap(),
            "123"
        );
        assert!(collection_id("https://evil.test/?id=123").is_err());
    }

    #[test]
    fn parses_remote_replies() {
        let reply = r#"{"response":{"collectiondetails":[{"result":1,"children":[{"publishedfileid":"12"}]}]}}"#;
        assert_eq!(collection_children(reply).unwrap(), ["12"]);
        assert_eq!(
            parse_rentry_reply(
                r#"{"status":"200","url":"https://rentry.co/x","edit_code":"secret"}"#
            )
            .unwrap()
            .edit_code,
            "secret"
        );
    }

    #[test]
    fn maps_known_and_unknown_collection_children() {
        let catalog = Catalog::new(
            vec![oxisort_core::CatalogMod {
                remote_id: "12".into(),
                mod_id: Some("test.missing".into()),
                name: "Missing".into(),
                requires: vec![],
                translation_of: vec![],
                blacklist: None,
            }],
            0,
        );
        let installed = vec![RemoteVersion {
            remote_id: "11".into(),
            mod_id: "test.installed".into(),
            local_updated: 0,
        }];
        let ids = vec!["11".into(), "12".into(), "13".into()];
        let result = map_collection(&ids, &installed, Some(&catalog), |id| {
            id == "test.installed"
        });
        assert_eq!(result.active, ["test.installed"]);
        assert_eq!(result.missing, ["test.missing", "Workshop 13"]);
    }
}
