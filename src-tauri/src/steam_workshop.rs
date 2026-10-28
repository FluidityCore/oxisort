//! Steam Workshop metadata for any Steam game: when each published item was
//! last updated, read from Steam's public Web API (no key needed).
//!
//! Adapted from RimSort app/utils/steam/webapi/wrapper.py (GPL-3.0).

use std::time::Duration;

use serde::Deserialize;

use crate::error::CommandError;

const DEFAULT_API_URL: &str = "https://api.steampowered.com";
/// End-to-end tests point this at a local server; unset in normal use.
const API_URL_VAR: &str = "OXISORT_STEAM_API_URL";
const DETAILS_PATH: &str = "/ISteamRemoteStorage/GetPublishedFileDetails/v1/";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// Items asked per request.
const BATCH_SIZE: usize = 100;

/// What Steam knows about one published item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteItem {
    pub id: String,
    pub title: String,
    /// Seconds since the Unix epoch.
    pub time_updated: u64,
}

/// The item's page in the Steam community.
pub fn page_url(id: &str) -> String {
    format!("https://steamcommunity.com/sharedfiles/filedetails/?id={id}")
}

/// The item's change notes in the Steam community.
pub fn changelog_url(id: &str) -> String {
    format!("https://steamcommunity.com/sharedfiles/filedetails/changelog/{id}")
}

/// Details for the items Steam still lists. Ids that aren't plain numbers are
/// never sent; items Steam no longer has are left out.
pub fn fetch_items(ids: &[String]) -> Result<Vec<RemoteItem>, CommandError> {
    let url = details_url();
    let network = |error: reqwest::Error| CommandError::Network(format!("{url}: {error}"));
    let client = reqwest::blocking::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(network)?;
    let ids: Vec<&str> = ids
        .iter()
        .map(String::as_str)
        .filter(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))
        .collect();
    let mut items = Vec::with_capacity(ids.len());
    for batch in ids.chunks(BATCH_SIZE) {
        let text = client
            .post(&url)
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(request_body(batch))
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .and_then(reqwest::blocking::Response::text)
            .map_err(network)?;
        items.extend(parse_items(&text)?);
    }
    Ok(items)
}

fn details_url() -> String {
    let base = match std::env::var(API_URL_VAR) {
        Ok(url) if !url.is_empty() => url,
        _ => DEFAULT_API_URL.to_string(),
    };
    format!("{}{DETAILS_PATH}", base.trim_end_matches('/'))
}

/// `itemcount=2&publishedfileids[0]=1&publishedfileids[1]=2`, form-encoded.
fn request_body(ids: &[&str]) -> String {
    let mut body = format!("itemcount={}", ids.len());
    for (index, id) in ids.iter().enumerate() {
        body.push_str(&format!("&publishedfileids%5B{index}%5D={id}"));
    }
    body
}

#[derive(Deserialize)]
struct Reply {
    response: Response,
}

#[derive(Deserialize)]
struct Response {
    #[serde(default)]
    publishedfiledetails: Vec<Details>,
}

#[derive(Deserialize)]
struct Details {
    publishedfileid: String,
    #[serde(default)]
    title: String,
    /// Absent for items Steam no longer lists (removed, private…).
    time_updated: Option<u64>,
}

fn parse_items(text: &str) -> Result<Vec<RemoteItem>, CommandError> {
    let reply: Reply = serde_json::from_str(text)
        .map_err(|error| CommandError::Network(format!("unexpected Steam reply: {error}")))?;
    Ok(reply
        .response
        .publishedfiledetails
        .into_iter()
        .filter_map(|details| {
            Some(RemoteItem {
                id: details.publishedfileid,
                title: details.title,
                time_updated: details.time_updated?,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPLY: &str = r#"{"response":{"result":1,"resultcount":3,"publishedfiledetails":[
        {"publishedfileid":"111","result":1,"title":"First \"mod\"","time_updated":1700000000,"file_size":"12"},
        {"publishedfileid":"222","result":1,"time_updated":1600000000},
        {"publishedfileid":"333","result":9}
    ]}}"#;

    #[test]
    fn reads_time_and_title_and_skips_unlisted_items() {
        assert_eq!(
            parse_items(REPLY).expect("valid reply"),
            vec![
                RemoteItem {
                    id: "111".into(),
                    title: "First \"mod\"".into(),
                    time_updated: 1_700_000_000,
                },
                RemoteItem {
                    id: "222".into(),
                    title: String::new(),
                    time_updated: 1_600_000_000,
                },
            ]
        );
    }

    #[test]
    fn empty_reply_has_no_items() {
        assert!(
            parse_items(r#"{"response":{"result":1,"resultcount":0}}"#)
                .expect("valid reply")
                .is_empty()
        );
    }

    #[test]
    fn unexpected_replies_are_network_errors() {
        for text in ["", "<html>Bad gateway</html>", r#"{"error":"nope"}"#] {
            assert!(
                matches!(parse_items(text), Err(CommandError::Network(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn request_body_lists_every_id() {
        assert_eq!(
            request_body(&["1", "22"]),
            "itemcount=2&publishedfileids%5B0%5D=1&publishedfileids%5B1%5D=22"
        );
    }

    #[test]
    fn changelog_url_points_to_the_change_notes() {
        assert_eq!(
            changelog_url("111"),
            "https://steamcommunity.com/sharedfiles/filedetails/changelog/111"
        );
    }

    #[test]
    fn page_url_points_to_the_steam_page() {
        assert_eq!(
            page_url("111"),
            "https://steamcommunity.com/sharedfiles/filedetails/?id=111"
        );
    }
}
