//! The Workshop browser: a window on the game's Workshop pages with a small
//! Oxisort toolbar (back, address, Subscribe, download list) drawn over the page.
//!
//! The pages are remote content, so the window gets no capability (see
//! `capabilities/default.json`, which only lists the `main` window): Tauri
//! denies it every command and plugin. The toolbar can't call Rust either;
//! its buttons (Subscribe, Add to the download list) navigate to marker URLs
//! that [`classify`] catches before the page loads, and the app forwards them
//! to the main window only if they name the page being shown (see
//! [`marker_matches_page`]). The main window, which is Oxisort's own, is the
//! one that changes the download list.

use std::sync::{Arc, Mutex};
use std::thread;

use reqwest::Url;
use serde::{Deserialize, Serialize};
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::error::CommandError;
use crate::link_lists;
use crate::state::AppState;
use crate::workshop_downloads::{self, PageStatus};

/// Label of the browser window. The main window is `main`, the only one with
/// capabilities.
pub const WINDOW_LABEL: &str = "workshop";

/// Event the main window listens to; its payload is a [`SubscribeRequest`].
pub const SUBSCRIBE_EVENT: &str = "workshop-subscribe";

/// Event the main window listens to; its payload is an [`AddRequest`].
pub const ADD_EVENT: &str = "workshop-add";

/// Path the toolbar navigates to when Subscribe is pressed; `id` names the item.
const SUBSCRIBE_MARKER: &str = "/__oxisort__/subscribe";

/// Path the toolbar navigates to when an Add button is pressed; `id` names the
/// item and `mode` is [`MODE_ALL`] or [`MODE_MISSING`].
const ADD_MARKER: &str = "/__oxisort__/add";
const MODE_ALL: &str = "all";
const MODE_MISSING: &str = "missing";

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

/// Sent to the main window when the user presses an Add button in the browser:
/// put this item, or the items of this collection, on the download list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AddRequest {
    pub game_id: String,
    pub item_id: String,
    /// Leave out the items that are installed already.
    pub only_missing: bool,
}

/// What to do with a navigation of the browser window.
#[derive(Debug, PartialEq, Eq)]
pub enum Navigation {
    /// A page of the Workshop or of Steam's sign-in.
    Allow,
    /// The toolbar's Subscribe button, for this item.
    Subscribe(String),
    /// The toolbar's Add buttons, for this item or collection.
    Add { item_id: String, only_missing: bool },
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
    match url.path() {
        SUBSCRIBE_MARKER => marker_item(url).map_or(Navigation::External, Navigation::Subscribe),
        ADD_MARKER => classify_add(url),
        _ => Navigation::Allow,
    }
}

fn classify_add(url: &Url) -> Navigation {
    let only_missing = match query_value(url, "mode").as_deref() {
        Some(MODE_ALL) => false,
        Some(MODE_MISSING) => true,
        _ => return Navigation::External,
    };
    match marker_item(url) {
        Some(item_id) => Navigation::Add {
            item_id,
            only_missing,
        },
        None => Navigation::External,
    }
}

/// The valid item id a marker URL names.
fn marker_item(url: &Url) -> Option<String> {
    query_value(url, "id").filter(|id| is_item_id(id))
}

fn query_value(url: &Url, name: &str) -> Option<String> {
    let (_, value) = url.query_pairs().find(|(key, _)| key == name)?;
    Some(value.into_owned())
}

/// Whether `id` is a published file id: digits only, so it can't name a path.
pub fn is_item_id(id: &str) -> bool {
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

/// The words on the toolbar, in the interface's language. The script runs in
/// remote pages and can't ask the app, so they go in with it. `add_all`,
/// `add_missing` and `list` hold `{count}` where the number goes.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ToolbarLabels {
    pub back: String,
    pub address: String,
    pub installed: String,
    pub added: String,
    pub add_to_list: String,
    pub add_all: String,
    pub add_missing: String,
    pub subscribe: String,
    pub list: String,
}

/// The toolbar script, preceded by the labels it shows.
fn toolbar_script(labels: &ToolbarLabels) -> Result<String, CommandError> {
    let json =
        serde_json::to_string(labels).map_err(|error| CommandError::Internal(error.to_string()))?;
    Ok(format!(
        "window.__oxisortLabels = {json};
{TOOLBAR_SCRIPT}"
    ))
}

/// Opens the browser window on `start_url`, or brings the open one to the front.
pub fn open(
    app: &AppHandle,
    game_id: &str,
    title: &str,
    start_url: &str,
    labels: &ToolbarLabels,
) -> Result<(), CommandError> {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        return window
            .set_focus()
            .map_err(|error| CommandError::Internal(error.to_string()));
    }
    let url = start_url
        .parse()
        .map_err(|_| CommandError::Internal(format!("invalid Workshop URL: {start_url}")))?;
    let script = toolbar_script(labels)?;
    let handle = app.clone();
    let game = game_id.to_string();
    let shown_game = game_id.to_string();
    let current = CurrentPage::default();
    let loading = current.clone();
    WebviewWindowBuilder::new(app, WINDOW_LABEL, WebviewUrl::External(url))
        .title(title)
        .inner_size(1100.0, 800.0)
        .initialization_script(script)
        .on_navigation(move |url| allow_navigation(&handle, &game, &current, url))
        .on_page_load(move |window, payload| {
            if let Ok(mut page) = loading.lock() {
                *page = Some(payload.url().to_string());
            }
            if payload.event() == PageLoadEvent::Finished {
                show_page(&window, &shown_game, payload.url().as_str());
            }
        })
        .build()
        .map(drop)
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// What the main window is asked to do for a genuine marker.
#[derive(Debug, PartialEq, Eq)]
enum Forward {
    Subscribe(SubscribeRequest),
    Add(AddRequest),
}

/// The request a marker stands for, if it is genuine: it must name the page
/// being shown (see [`marker_matches_page`]), so a page can't use its own
/// links to subscribe to, or list, other items.
fn forwarded(current_url: Option<&str>, marker: &Navigation, game_id: &str) -> Option<Forward> {
    let game_id = game_id.to_string();
    match marker {
        Navigation::Subscribe(item_id) if marker_matches_page(current_url, item_id) => {
            Some(Forward::Subscribe(SubscribeRequest {
                game_id,
                item_id: item_id.clone(),
            }))
        }
        Navigation::Add {
            item_id,
            only_missing,
        } if marker_matches_page(current_url, item_id) => Some(Forward::Add(AddRequest {
            game_id,
            item_id: item_id.clone(),
            only_missing: *only_missing,
        })),
        _ => None,
    }
}

/// Navigation handler: lets Workshop pages load, turns the toolbar's markers
/// into requests to the main window, and sends other links to the system browser.
fn allow_navigation(app: &AppHandle, game_id: &str, current: &CurrentPage, url: &Url) -> bool {
    match classify(url) {
        Navigation::Allow => true,
        Navigation::External => {
            // The link is cancelled either way; failing to open it only loses a click.
            let _ = crate::url::open_url(app, url.as_str());
            false
        }
        marker => {
            let page = current.lock().ok().and_then(|page| page.clone());
            // Without the main window nobody can act on it, and there is nothing to report to.
            let _ = match forwarded(page.as_deref(), &marker, game_id) {
                Some(Forward::Subscribe(request)) => app.emit_to("main", SUBSCRIBE_EVENT, request),
                Some(Forward::Add(request)) => app.emit_to("main", ADD_EVENT, request),
                None => Ok(()),
            };
            false
        }
    }
}

/// Tells the toolbar which page it is on, so it can offer Subscribe, then,
/// once Steam says what the page stands for, what the download list can add.
fn show_page(window: &WebviewWindow, game_id: &str, url: &str) {
    let item_id = item_id_from_url(url);
    let page = serde_json::json!({ "url": url, "itemId": item_id });
    // A page that is already gone has no toolbar to update.
    let _ = window.eval(format!("window.__oxisortToolbar?.show({page})"));
    show_list_status(window, game_id, url);
}

/// Shows the toolbar how the download list stands for the page at `url`:
/// its badges and what the Add buttons would add.
fn show_list_status(window: &WebviewWindow, game_id: &str, url: &str) {
    let Some(item_id) = item_id_from_url(url) else {
        return;
    };
    let window = window.clone();
    let game_id = game_id.to_string();
    let url = url.to_string();
    // Steam's answer takes a while, and the page may change in the meantime.
    thread::spawn(move || {
        let Ok(resolved) = workshop_downloads::resolve(&item_id) else {
            return;
        };
        let state = window.app_handle().state::<AppState>();
        let (installed, listed) = workshop_downloads::marks(&state, &game_id);
        let status = workshop_downloads::page_status(&resolved, &installed, &listed);
        let still_shown = window.url().is_ok_and(|now| now.as_str() == url);
        if still_shown {
            push_status(&window, &url, &status, listed.len());
        }
    });
}

fn push_status(window: &WebviewWindow, url: &str, status: &PageStatus, listed: usize) {
    let page = serde_json::json!({ "url": url, "status": status, "listed": listed });
    let _ = window.eval(format!("window.__oxisortToolbar?.showList({page})"));
}

/// Updates the open browser window after the download list of `game_id` changed.
pub fn refresh(app: &AppHandle, game_id: &str) {
    // Called from a command's thread: asking the window for its URL from the
    // thread that runs its events would block.
    if let Some(window) = app.get_webview_window(WINDOW_LABEL)
        && let Ok(url) = window.url()
    {
        show_list_status(&window, game_id, url.as_str());
    }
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
    fn the_add_marker_names_an_item_and_a_mode() {
        let add = |query: &str| {
            navigation(&format!(
                "https://steamcommunity.com/__oxisort__/add?{query}"
            ))
        };
        let item = |item_id: &str, only_missing| Navigation::Add {
            item_id: item_id.into(),
            only_missing,
        };
        assert_eq!(add("id=2009463077&mode=all"), item("2009463077", false));
        assert_eq!(add("mode=missing&id=12"), item("12", true));
        for query in [
            "",
            "id=12",
            "mode=all",
            "id=x&mode=all",
            "id=12&mode=some",
            "id=&mode=all",
        ] {
            assert_eq!(add(query), Navigation::External, "{query}");
        }
        let elsewhere = "https://example.com/__oxisort__/add?id=1&mode=all";
        assert_eq!(navigation(elsewhere), Navigation::External);
    }

    fn add_marker(item_id: &str) -> Navigation {
        Navigation::Add {
            item_id: item_id.into(),
            only_missing: true,
        }
    }

    #[test]
    fn a_marker_for_the_page_being_shown_reaches_the_main_window() {
        let page = Some("https://steamcommunity.com/sharedfiles/filedetails/?id=11");
        let request = AddRequest {
            game_id: "rimworld".into(),
            item_id: "11".into(),
            only_missing: true,
        };
        assert_eq!(
            forwarded(page, &add_marker("11"), "rimworld"),
            Some(Forward::Add(request))
        );
        let subscribe = forwarded(page, &Navigation::Subscribe("11".into()), "rimworld");
        assert!(matches!(subscribe, Some(Forward::Subscribe(_))));
    }

    #[test]
    fn a_page_cannot_add_or_subscribe_to_anything_but_itself() {
        let page = Some("https://steamcommunity.com/sharedfiles/filedetails/?id=11");
        let browse = Some("https://steamcommunity.com/workshop/browse/?appid=294100");
        for current in [page, browse, None] {
            assert_eq!(forwarded(current, &add_marker("22"), "rimworld"), None);
            let subscribe = Navigation::Subscribe("22".into());
            assert_eq!(forwarded(current, &subscribe, "rimworld"), None);
        }
        assert_eq!(forwarded(browse, &add_marker("11"), "rimworld"), None);
        assert_eq!(forwarded(page, &Navigation::Allow, "rimworld"), None);
        assert_eq!(forwarded(page, &Navigation::External, "rimworld"), None);
    }

    #[test]
    fn only_published_file_ids_are_ids() {
        for id in ["1", "2009463077"] {
            assert!(is_item_id(id), "{id}");
        }
        for id in ["", "a", "1a", "-1", "1 2", "../1", "1/2"] {
            assert!(!is_item_id(id), "{id}");
        }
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
