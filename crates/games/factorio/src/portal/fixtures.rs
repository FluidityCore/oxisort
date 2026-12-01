//! Hand-written portal answers for tests, and a [`PortalHttp`] serving them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use super::{PortalError, PortalHttp, Session};

/// `GET /api/mods?page_size=max`.
pub const LIST: &str = r#"{"pagination":{"count":4,"page":1,"page_count":1,"page_size":4},
"results":[
 {"name":"test-mod-a","title":"Test Mod A","owner":"tester","summary":"Adds rails to the test",
  "downloads_count":100,"category":"content","score":1.5,"thumbnail":"/assets/test-a.thumb.png",
  "latest_release":{"download_url":"/download/test-mod-a/1","file_name":"test-mod-a_2.0.0.zip",
   "version":"2.0.0","sha1":"x","info_json":{"factorio_version":"2.0"}}},
 {"name":"rails-plus","title":"Plus","owner":"someone","summary":"","downloads_count":50},
 {"name":"mod-rails","title":"Rails Extended","owner":"someone","summary":"","downloads_count":500},
 {"name":"rails","title":"Rails","owner":"someone","summary":"","downloads_count":10}
]}"#;

/// Odd entries of the real catalog (`latest_release` is `null` for 21 of its
/// 25,539 mods; the list has no `thumbnail`), a score of 0, fields Oxisort
/// doesn't use, `null` instead of text, and entries that can't be read.
pub const ODD_LIST: &str = r#"{"pagination":{"count":5},"results":[
 {"name":"no-release","title":"No release","owner":"someone","summary":"","downloads_count":5962,
  "category":"no-category","score":0,"latest_release":null},
 {"name":"null-fields","title":null,"owner":null,"summary":null,"downloads_count":null,
  "latest_release":{"download_url":"/download/null-fields/1","version":"1.0.0"}},
 {"title":"No name at all","owner":"someone"},
 {"name":"extras","title":"Extras","owner":"someone","summary":"s","downloads_count":3,
  "last_highlighted_at":"2024-01-01T00:00:00Z","requires_space_age":true,
  "latest_release":{"download_url":"/download/extras/1","file_name":"extras_1.0.0.zip",
   "version":"1.0.0","sha1":"x","released_at":"2024-01-01T00:00:00Z","feature_flags":["quality"],
   "info_json":{"factorio_version":"2.0"}}}
]}"#;

/// A mod from 2016: releases whose `info_json` has no dependencies, no tags,
/// no license, and one release that can't be used.
pub const OLD_FULL: &str = r#"{"name":"old-mod","title":"Old mod","owner":"someone",
"summary":"From 2016","downloads_count":10,"description":null,"tags":null,
"releases":[
 {"download_url":"/download/old-mod/1","file_name":"old-mod_0.1.0.zip","version":"0.1.0",
  "sha1":"o1","released_at":"2016-06-14T11:26:30.000000Z","info_json":{"factorio_version":"0.12"}},
 {"download_url":"/download/old-mod/2","file_name":"old-mod_0.1.1.zip","version":"0.1.1",
  "sha1":null,"info_json":{"dependencies":null,"factorio_version":"0.12"}},
 {"download_url":"/download/old-mod/3","file_name":"old-mod_broken.zip"}
]}"#;

/// `test-mod-a`: one release per game version 1.1, 2.0 and 2.2.
pub const FULL_A: &str = r#"{"name":"test-mod-a","title":"Test Mod A","owner":"tester",
"summary":"Adds rails to the test","downloads_count":100,"description":"Long text",
"license":{"title":"MIT","url":"https://example.invalid/mit"},"tags":["transportation"],
"releases":[
 {"download_url":"/download/test-mod-a/1","file_name":"test-mod-a_1.0.0.zip","version":"1.0.0",
  "sha1":"a1","info_json":{"factorio_version":"1.1","dependencies":["base >= 1.1"]}},
 {"download_url":"/download/test-mod-a/2","file_name":"test-mod-a_2.0.0.zip","version":"2.0.0",
  "sha1":"a2","info_json":{"factorio_version":"2.0","dependencies":["base >= 2.0",
   "test-lib-b >= 1.2.0","? test-optional-c","(?) test-hidden-d","! test-enemy-e",
   "~ test-unordered-f","space-age"]}},
 {"download_url":"/download/test-mod-a/3","file_name":"test-mod-a_3.0.0.zip","version":"3.0.0",
  "sha1":"a3","info_json":{"factorio_version":"2.2","dependencies":["base >= 2.2"]}}
]}"#;

const FULL_B: &str = r#"{"name":"test-lib-b","title":"Test Lib B","releases":[
 {"download_url":"/download/test-lib-b/1","file_name":"test-lib-b_1.1.0.zip","version":"1.1.0",
  "sha1":"b1","info_json":{"factorio_version":"2.0","dependencies":["base"]}},
 {"download_url":"/download/test-lib-b/2","file_name":"test-lib-b_1.3.0.zip","version":"1.3.0",
  "sha1":"b2","info_json":{"factorio_version":"2.0",
   "dependencies":["base","test-core-g >= 1.0.0","test-missing-h","test-mod-a"]}}
]}"#;

const FULL_F: &str = r#"{"name":"test-unordered-f","releases":[
 {"download_url":"/download/test-unordered-f/1","file_name":"test-unordered-f_0.5.0.zip",
  "version":"0.5.0","sha1":"f1","info_json":{"factorio_version":"2.0","dependencies":[]}}
]}"#;

/// Serves [`LIST`] and the full pages; downloads come from `files` (by
/// download path) and anything else is the login page.
#[derive(Default)]
pub struct FakePortal {
    pub files: HashMap<String, Vec<u8>>,
    pub requests: RefCell<Vec<String>>,
    pub offline: bool,
}

impl FakePortal {
    pub fn page(path: &str) -> Option<&'static str> {
        if path.starts_with("/api/mods?page_size=max&namelist=") {
            return Some(LIST);
        }
        match path {
            "/api/mods?page_size=max" => Some(LIST),
            "/api/mods/test-mod-a/full" => Some(FULL_A),
            "/api/mods/test-lib-b/full" => Some(FULL_B),
            "/api/mods/test-unordered-f/full" => Some(FULL_F),
            _ => None,
        }
    }
}

impl PortalHttp for FakePortal {
    fn get_json(&self, path: &str) -> Result<String, PortalError> {
        self.requests.borrow_mut().push(path.to_string());
        if self.offline {
            return Err(PortalError::Network("offline".into()));
        }
        Self::page(path)
            .map(String::from)
            .ok_or_else(|| PortalError::NotFound(path.to_string()))
    }

    fn download(&self, url: &str, _session: &Session, dest: &Path) -> Result<(), PortalError> {
        let bytes = self.files.get(url).ok_or(PortalError::NeedsSession)?;
        fs::write(dest, bytes)?;
        Ok(())
    }
}
