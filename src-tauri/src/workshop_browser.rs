//! The Workshop browser: a window on the game's Workshop pages with a small
//! Oxisort toolbar (back, address, Subscribe) drawn over the page.
//!
//! The pages are remote content, so the window gets no capability (see
//! `capabilities/default.json`, which only lists the `main` window): Tauri
//! denies it every command and plugin. The toolbar can't call Rust either;
//! its Subscribe button navigates to a marker URL that [`classify`] catches
//! before the page loads, and the app forwards it to the main window only if
//! it names the page being shown (see [`marker_matches_page`]).

use std::sync::{Arc, Mutex};

use reqwest::Url;
use serde::Serialize;
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::error::CommandError;
use crate::link_lists;

/// Label of the browser window. The main window is `main`, the only one with
/// capabilities.
pub const WINDOW_LABEL: &str = "workshop";

/// Event the main window listens to; its payload is a [`SubscribeRequest`].
pub const SUBSCRIBE_EVENT: &str = "workshop-subscribe";

/// Path the toolbar navigates to when Subscribe is pressed; `id` names the item.
const SUBSCRIBE_MARKER: &str = "/__oxisort__/subscribe";

/// Hosts the browser may show: the Workshop and Steam's sign-in.
const ALLOWED_HOSTS: [&str; 2] = ["steamcommunity.com", "steampowered.com"];

/// Toolbar script, run in every page the window loads.
const TOOLBAR_SCRIPT: &str = include_str!("workshop_toolbar.js");

/// Sent to the main window when the user presses Subscribe in the browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubscribeRequest {
    pub game_id: String,
    pub item_id: String,
}

/// What to do with a navigation of the browser window.
#[derive(Debug, PartialEq, Eq)]
pub enum Navigation {
    /// A page of the Workshop or of Steam's sign-in.
    Allow,
    /// The toolbar's Subscribe button, for this item.
    Subscribe(String),
    /// Anything else belongs in the system browser.
    External,
}

/// The published file id of a Workshop item (or collection) page URL.
pub fn item_id_from_url(url: &str) -> Option<String> {
    Url::parse(url).ok()?;
    link_lists::collection_id(url).ok()
}

/// URL of the page the browser window shows, shared by its page-load and
/// navigation handlers.
type CurrentPage = Arc<Mutex<Option<String>>>;

/// Whether a Subscribe marker for `item_id` is genuine: it must name the item
/// or collection of the page being shown. Any link in a page's own content can
/// point at the marker URL, so this stops a page from subscribing to others.
pub fn marker_matches_page(current_url: Option<&str>, item_id: &str) -> bool {
    current_url.and_then(item_id_from_url).as_deref() == Some(item_id)
}

/// Decides what to do when the browser window is about to load `url`.
pub fn classify(url: &Url) -> Navigation {
    if url.scheme() != "https" || !url.host_str().is_some_and(is_allowed_host) {
        return Navigation::External;
    }
    if url.path() == SUBSCRIBE_MARKER {
        let id = url.query_pairs().find(|(key, _)| key == "id");
        return match id.filter(|(_, id)| is_item_id(id)) {
            Some((_, id)) => Navigation::Subscribe(id.into_owned()),
            None => Navigation::External,
        };
    }
    Navigation::Allow
}

fn is_item_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_allowed_host(host: &str) -> bool {
    ALLOWED_HOSTS.iter().any(|allowed| {
        host == *allowed
            || host
                .strip_suffix(allowed)
                .is_some_and(|prefix| prefix.ends_with('.'))
    })
}

/// Opens the browser window on `start_url`, or brings the open one to the front.
pub fn open(
    app: &AppHandle,
    game_id: &str,
    title: &str,
    start_url: &str,
) -> Result<(), CommandError> {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        return window
            .set_focus()
            .map_err(|error| CommandError::Internal(error.to_string()));
    }
    let url = start_url
        .parse()
        .map_err(|_| CommandError::Internal(format!("invalid Workshop URL: {start_url}")))?;
    let handle = app.clone();
    let game = game_id.to_string();
    let current = CurrentPage::default();
    let loading = current.clone();
    WebviewWindowBuilder::new(app, WINDOW_LABEL, WebviewUrl::External(url))
        .title(title)
        .inner_size(1100.0, 800.0)
        .initialization_script(TOOLBAR_SCRIPT)
        .on_navigation(move |url| allow_navigation(&handle, &game, &current, url))
        .on_page_load(move |window, payload| {
            if let Ok(mut page) = loading.lock() {
                *page = Some(payload.url().to_string());
            }
            if payload.event() == PageLoadEvent::Finished {
                show_page(&window, payload.url().as_str());
            }
        })
        .build()
        .map(drop)
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// Navigation handler: lets Workshop pages load, turns the toolbar's marker
/// into a request to the main window, and sends other links to the system browser.
fn allow_navigation(app: &AppHandle, game_id: &str, current: &CurrentPage, url: &Url) -> bool {
    match classify(url) {
        Navigation::Allow => true,
        Navigation::Subscribe(item_id) => {
            let page = current.lock().ok().and_then(|page| page.clone());
            if !marker_matches_page(page.as_deref(), &item_id) {
                return false;
            }
            let request = SubscribeRequest {
                game_id: game_id.to_string(),
                item_id,
            };
            // Without the main window nobody can subscribe, and there is nothing to report to.
            let _ = app.emit_to("main", SUBSCRIBE_EVENT, request);
            false
        }
        Navigation::External => {
            // The link is cancelled either way; failing to open it only loses a click.
            let _ = crate::url::open_url(app, url.as_str());
            false
        }
    }
}

/// Tells the toolbar which page it is on and whether it can subscribe to it.
fn show_page(window: &WebviewWindow, url: &str) {
    let page = serde_json::json!({ "url": url, "itemId": item_id_from_url(url) });
    // A page that is already gone has no toolbar to update.
    let _ = window.eval(format!("window.__oxisortToolbar?.show({page})"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn navigation(url: &str) -> Navigation {
        classify(&Url::parse(url).expect("test URL"))
    }

    #[test]
    fn reads_the_item_id_of_workshop_pages() {
        let page = "https://steamcommunity.com/sharedfiles/filedetails/?id=2009463077";
        assert_eq!(item_id_from_url(page), Some("2009463077".into()));
        let legacy = "https://steamcommunity.com/workshop/filedetails/?id=12&searchtext=a";
        assert_eq!(item_id_from_url(legacy), Some("12".into()));
        let tracked = "https://steamcommunity.com/sharedfiles/filedetails/?l=english&id=7";
        assert_eq!(item_id_from_url(tracked), Some("7".into()));
    }

    #[test]
    fn other_pages_have_no_item_id() {
        for url in [
            "https://steamcommunity.com/workshop/browse/?appid=294100",
            "https://steamcommunity.com/sharedfiles/filedetails/",
            "https://steamcommunity.com/sharedfiles/filedetails/?id=abc",
            "https://example.com/sharedfiles/filedetails/?id=12",
            "http://steamcommunity.com/sharedfiles/filedetails/?id=12",
            "2009463077",
            "not a url",
        ] {
            assert_eq!(item_id_from_url(url), None, "{url}");
        }
    }

    #[test]
    fn workshop_and_sign_in_pages_load_in_the_window() {
        for url in [
            "https://steamcommunity.com/workshop/browse/?appid=294100",
            "https://store.steampowered.com/login/",
            "https://steamcommunity.com/sharedfiles/filedetails/?id=1",
        ] {
            assert_eq!(navigation(url), Navigation::Allow, "{url}");
        }
    }

    #[test]
    fn the_first_workshop_page_loads_in_the_window() {
        let start = "https://steamcommunity.com/workshop/browse/?appid=294100&searchtext=&browsesort=textsearch";
        assert_eq!(navigation(start), Navigation::Allow);
    }

    #[test]
    fn other_links_go_to_the_system_browser() {
        for url in [
            "https://example.com/",
            "https://evilsteamcommunity.com/",
            "https://steamcommunity.com.evil.example/",
            "http://steamcommunity.com/workshop/",
            "file:///C:/Windows/win.ini",
        ] {
            assert_eq!(navigation(url), Navigation::External, "{url}");
        }
    }

    #[test]
    fn the_subscribe_marker_names_an_item() {
        let marker = "https://steamcommunity.com/__oxisort__/subscribe?id=2009463077";
        assert_eq!(
            navigation(marker),
            Navigation::Subscribe("2009463077".into())
        );
        for url in [
            "https://steamcommunity.com/__oxisort__/subscribe",
            "https://steamcommunity.com/__oxisort__/subscribe?id=x",
            "https://example.com/__oxisort__/subscribe?id=1",
        ] {
            assert_eq!(navigation(url), Navigation::External, "{url}");
        }
    }

    #[test]
    fn a_marker_only_subscribes_to_the_page_being_shown() {
        let page = Some("https://steamcommunity.com/sharedfiles/filedetails/?id=11&l=english");
        assert!(marker_matches_page(page, "11"));
        assert!(!marker_matches_page(page, "22"));
        let browse = Some("https://steamcommunity.com/workshop/browse/?appid=294100");
        assert!(!marker_matches_page(browse, "11"));
        assert!(!marker_matches_page(None, "11"));
    }

    #[test]
    fn only_the_main_window_has_capabilities() {
        let text = include_str!("../capabilities/default.json");
        let capability: serde_json::Value = serde_json::from_str(text).expect("capability JSON");
        assert_eq!(capability["windows"], serde_json::json!(["main"]));
        assert!(capability.get("remote").is_none());
        assert_ne!(WINDOW_LABEL, "main");
    }
}
