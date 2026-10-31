//! Collection publishing stays inside this MIT helper; no Steamworks in the app.
use std::ffi::CString;
use std::io::{self, Read};
use std::mem::{MaybeUninit, size_of};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::Deserialize;
use steamworks::{AppId, Client, FileType, PublishedFileId, SteamAPIInitError};
use steamworks_sys as sys;

use crate::{PUMP_INTERVAL, Report};

pub const FLAG: &str = "--steam-export-collection";
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Deserialize)]
pub struct Request {
    pub title: String,
    pub description: String,
    pub visibility: u32,
    pub collection_id: Option<String>,
    pub items: Vec<String>,
}

pub fn run(args: &[String]) -> Report {
    match read_request(args) {
        Ok((app, request)) => connect(app, request),
        Err(message) => Report::Failed { message },
    }
}

fn read_request(args: &[String]) -> Result<(u32, Request), String> {
    if args.len() != 2 {
        return Err("Expected an App ID and JSON on stdin".into());
    }
    let app = args[1].parse().map_err(|_| "Invalid App ID")?;
    let mut json = String::new();
    io::stdin()
        .read_to_string(&mut json)
        .map_err(|e| e.to_string())?;
    let request: Request = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    validate(&request)?;
    Ok((app, request))
}

fn validate(request: &Request) -> Result<(), String> {
    if request.title.trim().is_empty()
        || request.title.len() > 128
        || request.description.len() > 8000
        || request.visibility > 2
        || request.title.contains('\0')
        || request.description.contains('\0')
    {
        return Err("Invalid collection title, description or visibility".into());
    }
    let valid = |id: &str| {
        !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
            && id.parse::<u64>().is_ok_and(|id| id > 0)
    };
    if request.items.is_empty()
        || request.items.iter().any(|id| !valid(id))
        || request
            .collection_id
            .as_deref()
            .is_some_and(|id| !valid(id))
    {
        return Err("Invalid or empty Workshop item ids".into());
    }
    Ok(())
}

fn connect(app: u32, request: Request) -> Report {
    let client = match Client::init_app(app) {
        Ok(client) => client,
        Err(SteamAPIInitError::NoSteamClient(message)) => {
            return Report::SteamNotRunning { message };
        }
        Err(error) => {
            return Report::Failed {
                message: error.to_string(),
            };
        }
    };
    let (id, legal) = match identify(&client, app, &request) {
        Ok(value) => value,
        Err(message) => return Report::Failed { message },
    };
    let result = publish(&client, app, id, &request);
    Report::Collection {
        collection_id: id.to_string(),
        needs_legal_agreement: legal || result.as_ref().is_ok_and(|legal| *legal),
        error: result.err(),
    }
}

fn identify(client: &Client, app: u32, request: &Request) -> Result<(u64, bool), String> {
    if let Some(id) = &request.collection_id {
        return id
            .parse()
            .map(|id| (id, false))
            .map_err(|_| "Invalid collection id".into());
    }
    let (sender, receiver) = mpsc::channel();
    client
        .ugc()
        .create_item(AppId(app), FileType::Collection, move |result| {
            let _ = sender.send(
                result
                    .map(|(id, legal)| (id.0, legal))
                    .map_err(|e| e.to_string()),
            );
        });
    receive(client, &receiver)
}

fn receive<T>(client: &Client, receiver: &mpsc::Receiver<Result<T, String>>) -> Result<T, String> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        client.run_callbacks();
        if let Ok(result) = receiver.try_recv() {
            return result;
        }
        std::thread::sleep(PUMP_INTERVAL);
    }
    Err("Steam didn't answer in time".into())
}

fn children(client: &Client, app: u32, id: u64) -> Result<Vec<u64>, String> {
    let (sender, receiver) = mpsc::channel();
    let owner = client.user().steam_id();
    client
        .ugc()
        .query_item(PublishedFileId(id))
        .map_err(|e| e.to_string())?
        .include_children(true)
        .fetch(move |result| {
            let checked = result.map_err(|e| e.to_string()).and_then(|query| {
                let item = query.get(0).ok_or("Collection not found")?;
                if item.owner != owner
                    || item.consumer_app_id != Some(AppId(app))
                    || item.file_type != FileType::Collection
                {
                    return Err("The item is not your collection for this game".into());
                }
                query
                    .get_children(0)
                    .map(|ids| ids.into_iter().map(|id| id.0).collect())
                    .ok_or_else(|| "Couldn't read collection children".into())
            });
            let _ = sender.send(checked);
        });
    receive(client, &receiver)
}

fn publish(client: &Client, app: u32, id: u64, request: &Request) -> Result<bool, String> {
    let old = if request.collection_id.is_some() {
        children(client, app, id)?
    } else {
        vec![]
    };
    // Leave new/partially updated collections private until all children are confirmed.
    update(client, app, id, request, 2)?;
    let deadline = Instant::now() + Duration::from_secs(240);
    for child in old {
        dependency(client, id, child, false, deadline)?;
    }
    // Sequential calls preserve the active load order, including when replacing an old order.
    for child in &request.items {
        dependency(
            client,
            id,
            child.parse().map_err(|_| "Invalid item id")?,
            true,
            deadline,
        )?;
    }
    update(client, app, id, request, request.visibility)
}

fn update(
    client: &Client,
    app: u32,
    id: u64,
    request: &Request,
    visibility: u32,
) -> Result<bool, String> {
    let title = CString::new(request.title.as_str()).map_err(|e| e.to_string())?;
    let description = CString::new(request.description.as_str()).map_err(|e| e.to_string())?;
    // SAFETY: the client is initialized for this thread; strings live through each SDK call.
    let call = unsafe {
        let ugc = sys::SteamAPI_SteamUGC_v021();
        let handle = sys::SteamAPI_ISteamUGC_StartItemUpdate(ugc, app, id);
        let visibility = match visibility {
            0 => sys::ERemoteStoragePublishedFileVisibility::k_ERemoteStoragePublishedFileVisibilityPublic,
            1 => sys::ERemoteStoragePublishedFileVisibility::k_ERemoteStoragePublishedFileVisibilityFriendsOnly,
            _ => sys::ERemoteStoragePublishedFileVisibility::k_ERemoteStoragePublishedFileVisibilityPrivate,
        };
        if !sys::SteamAPI_ISteamUGC_SetItemTitle(ugc, handle, title.as_ptr())
            || !sys::SteamAPI_ISteamUGC_SetItemDescription(ugc, handle, description.as_ptr())
            || !sys::SteamAPI_ISteamUGC_SetItemVisibility(ugc, handle, visibility)
        {
            return Err("Steam rejected the collection metadata".into());
        }
        sys::SteamAPI_ISteamUGC_SubmitItemUpdate(ugc, handle, std::ptr::null())
    };
    let answer: sys::SubmitItemUpdateResult_t = unsafe {
        wait_raw(
            client,
            call,
            sys::SubmitItemUpdateResult_t_k_iCallback as i32,
        )?
    };
    check(answer.m_eResult)?;
    Ok(answer.m_bUserNeedsToAcceptWorkshopLegalAgreement)
}

fn dependency(
    client: &Client,
    parent: u64,
    child: u64,
    add: bool,
    deadline: Instant,
) -> Result<(), String> {
    if Instant::now() >= deadline {
        return Err("Collection export timed out; retry updating it".into());
    }
    // Valve documents AddDependency/RemoveDependency as collection membership operations.
    // SAFETY: initialized client; callback type and id match the exact SDK method.
    unsafe {
        let ugc = sys::SteamAPI_SteamUGC_v021();
        let result = if add {
            let call = sys::SteamAPI_ISteamUGC_AddDependency(ugc, parent, child);
            let answer: sys::AddUGCDependencyResult_t = wait_raw(
                client,
                call,
                sys::AddUGCDependencyResult_t_k_iCallback as i32,
            )?;
            answer.m_eResult
        } else {
            let call = sys::SteamAPI_ISteamUGC_RemoveDependency(ugc, parent, child);
            let answer: sys::RemoveUGCDependencyResult_t = wait_raw(
                client,
                call,
                sys::RemoveUGCDependencyResult_t_k_iCallback as i32,
            )?;
            answer.m_eResult
        };
        check(result).map_err(|error| format!("Item {child}: {error}"))
    }
}

fn check(result: sys::EResult) -> Result<(), String> {
    if result == sys::EResult::k_EResultOK {
        Ok(())
    } else {
        Err(format!("Steam: {result:?}"))
    }
}

/// SAFETY: T must be the SDK result struct matching callback for this call.
unsafe fn wait_raw<T>(client: &Client, call: u64, callback: i32) -> Result<T, String> {
    let deadline = Instant::now() + TIMEOUT;
    let mut answer = MaybeUninit::<T>::uninit();
    let mut failed = false;
    while call != 0 && Instant::now() < deadline {
        // SAFETY: live client; SDK only writes into a correctly sized callback buffer.
        unsafe {
            let utils = sys::SteamAPI_SteamUtils_v010();
            if sys::SteamAPI_ISteamUtils_IsAPICallCompleted(utils, call, &mut failed) {
                let ok = sys::SteamAPI_ISteamUtils_GetAPICallResult(
                    utils,
                    call,
                    answer.as_mut_ptr().cast(),
                    size_of::<T>() as i32,
                    callback,
                    &mut failed,
                );
                if ok && !failed {
                    return Ok(answer.assume_init());
                }
                return Err("Steam collection request failed".into());
            }
        }
        client.run_callbacks();
        std::thread::sleep(PUMP_INTERVAL);
    }
    Err("Steam didn't answer the collection request in time".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_report_matches_the_app_protocol_and_retains_partial_ids() {
        let report = Report::Collection {
            collection_id: "33".into(),
            error: Some("Item 22 failed".into()),
            needs_legal_agreement: true,
        };
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"status": "collection", "collection_id": "33",
            "error": "Item 22 failed", "needs_legal_agreement": true})
        );
        assert_eq!(crate::exit_code(&report), 1);
        let done = Report::Collection {
            collection_id: "33".into(),
            error: None,
            needs_legal_agreement: false,
        };
        assert_eq!(crate::exit_code(&done), 0);
    }

    #[test]
    #[ignore = "Creates a private collection on the signed-in account; explicit opt-in only"]
    fn live_private_collection_round_trip() {
        let app = std::env::var("OXISORT_LIVE_STEAM_APP")
            .expect("explicit App ID")
            .parse()
            .unwrap();
        let items: Vec<String> = std::env::var("OXISORT_LIVE_STEAM_ITEMS")
            .expect("explicit item ids")
            .split(',')
            .map(String::from)
            .collect();
        let request = live_request(None, items.clone());
        let report = connect(app, request);
        let Report::Collection {
            collection_id,
            error,
            ..
        } = report
        else {
            panic!("{report:?}");
        };
        eprintln!("Private test collection: {collection_id}");
        let client = Client::init_app(app).unwrap();
        let id: u64 = collection_id.parse().unwrap();
        let tested = verify_live_update(&client, app, id, items, error);
        let (sender, receiver) = mpsc::channel();
        client
            .ugc()
            .delete_item(PublishedFileId(id), move |result| {
                let _ = sender.send(result.map_err(|e| e.to_string()));
            });
        let deleted = receive(&client, &receiver);
        eprintln!("Cleanup {collection_id}: {deleted:?}");
        assert!(deleted.is_ok(), "Collection left PRIVATE: {collection_id}");
        assert!(tested.is_ok(), "{tested:?}");
    }

    fn live_request(id: Option<String>, items: Vec<String>) -> Request {
        Request {
            title: "Oxisort private export test - delete".into(),
            description: "Temporary private integration test".into(),
            visibility: 2,
            collection_id: id,
            items,
        }
    }

    fn verify_live_update(
        client: &Client,
        app: u32,
        id: u64,
        mut items: Vec<String>,
        error: Option<String>,
    ) -> Result<(), String> {
        if let Some(error) = error {
            return Err(error);
        }
        verify_live_children(client, app, id, &items)?;
        items.reverse();
        publish(
            client,
            app,
            id,
            &live_request(Some(id.to_string()), items.clone()),
        )?;
        verify_live_children(client, app, id, &items)?;
        items.truncate(1);
        publish(
            client,
            app,
            id,
            &live_request(Some(id.to_string()), items.clone()),
        )?;
        verify_live_children(client, app, id, &items)
    }

    fn verify_live_children(
        client: &Client,
        app: u32,
        id: u64,
        items: &[String],
    ) -> Result<(), String> {
        let actual = children(client, app, id)?;
        let expected: Vec<u64> = items.iter().map(|id| id.parse().unwrap()).collect();
        if actual != expected {
            return Err(format!("Order mismatch: {actual:?} vs {expected:?}"));
        }
        Ok(())
    }

    #[test]
    fn validates_wire_request_and_preserves_order() {
        let mut request: Request = serde_json::from_str(r#"{"title":"Test","description":"a\nb","visibility":2,"collection_id":null,"items":["22","11"]}"#).unwrap();
        assert!(validate(&request).is_ok());
        assert_eq!(request.items, ["22", "11"]);
        request.visibility = 3;
        assert!(validate(&request).is_err());
        request.visibility = 2;
        request.items = vec!["0".into()];
        assert!(validate(&request).is_err());
        request.items = vec!["11".into()];
        request.title = "bad\0title".into();
        assert!(validate(&request).is_err());
    }
}
