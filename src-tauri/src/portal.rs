//! The Factorio mod portal over HTTPS, and installing from it into the game.
//! The logic lives in `oxisort_factorio::portal`; this module only does the
//! HTTP, the recycle bin and the active list.
//!
//! The user's session is read from the game's `player-data.json` only when
//! downloading, kept in memory, sent only to mods.factorio.com, and never
//! logged, cached, saved or returned to the UI.

use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use oxisort_factorio::portal::{
    PORTAL_HOST, PORTAL_URL, PortalError, PortalHttp, Session, check_download,
};
use reqwest::blocking::Client;
use reqwest::{StatusCode, Url};

const API_TIMEOUT: Duration = Duration::from_secs(60);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

pub struct ReqwestPortal {
    client: Client,
}

impl ReqwestPortal {
    pub fn new() -> Result<Self, PortalError> {
        let client = Client::builder()
            .user_agent(concat!("Oxisort/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(DOWNLOAD_TIMEOUT)
            .build()
            .map_err(network)?;
        Ok(Self { client })
    }
}

/// Without the URL, which may hold the session.
fn network(error: reqwest::Error) -> PortalError {
    PortalError::Network(error.without_url().to_string())
}

impl PortalHttp for ReqwestPortal {
    fn get_json(&self, path_and_query: &str) -> Result<String, PortalError> {
        let url = format!("{PORTAL_URL}{path_and_query}");
        log::debug!("mod portal: GET {path_and_query}");
        let response = self
            .client
            .get(&url)
            .timeout(API_TIMEOUT)
            .send()
            .map_err(network)?;
        if response.status() == StatusCode::NOT_FOUND {
            return Err(PortalError::NotFound(path_and_query.to_string()));
        }
        response
            .error_for_status()
            .and_then(|response| response.text())
            .map_err(network)
    }

    fn download(
        &self,
        download_url: &str,
        session: &Session,
        dest: &Path,
    ) -> Result<(), PortalError> {
        let url = download_url_with(download_url, session)?;
        log::debug!("mod portal: downloading {download_url}");
        let mut response = self.client.get(url).send().map_err(network)?;
        if matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        ) {
            return Err(PortalError::NeedsSession);
        }
        response = response.error_for_status().map_err(network)?;
        let final_path = response.url().path().to_string();
        let mut file = File::create(dest)?;
        response.copy_to(&mut file).map_err(network)?;
        drop(file);
        check_download(&final_path, &head(dest)?)
    }
}

/// The portal URL of `download_url` with the session in its query. Only a
/// `/download/` path on the portal itself is accepted.
fn download_url_with(download_url: &str, session: &Session) -> Result<Url, PortalError> {
    let unexpected = || PortalError::Malformed("unexpected download path".into());
    if !download_url.starts_with("/download/") {
        return Err(unexpected());
    }
    let mut url = Url::parse(PORTAL_URL)
        .and_then(|base| base.join(download_url))
        .map_err(|_| unexpected())?;
    let on_portal = url.host_str() == Some(PORTAL_HOST) && url.scheme() == "https";
    if !on_portal || !url.path().starts_with("/download/") {
        return Err(unexpected());
    }
    url.query_pairs_mut()
        .append_pair("username", &session.username)
        .append_pair("token", &session.token);
    Ok(url)
}

fn head(path: &Path) -> Result<Vec<u8>, PortalError> {
    let mut head = Vec::with_capacity(4);
    File::open(path)?.take(4).read_to_end(&mut head)?;
    Ok(head)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Session {
        Session {
            username: "tester".into(),
            token: "t0k3n".into(),
        }
    }

    #[test]
    fn sends_the_session_only_to_the_portal() {
        let url = download_url_with("/download/test-mod-a/abc", &session()).expect("valid");
        assert_eq!(url.host_str(), Some("mods.factorio.com"));
        assert_eq!(url.path(), "/download/test-mod-a/abc");
        assert_eq!(url.query(), Some("username=tester&token=t0k3n"));
        for path in [
            "https://example.invalid/download/x",
            "//example.invalid/download/x",
            "/api/mods",
            "/download/../../x",
        ] {
            assert!(download_url_with(path, &session()).is_err(), "{path}");
        }
    }

    #[test]
    fn errors_never_hold_the_session() {
        let error = download_url_with("/elsewhere", &session()).expect_err("rejected");
        assert!(!format!("{error:?} {error}").contains("t0k3n"));
    }
}
