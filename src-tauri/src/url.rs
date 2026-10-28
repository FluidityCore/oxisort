//! Opens URLs in the system's handler (browser, Steam).

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::error::CommandError;

/// End-to-end tests set this to a file that receives the URL instead of
/// opening it; unset in normal use.
const OPEN_URL_LOG_ENV: &str = "OXISORT_OPEN_URL_LOG";

pub fn open_url(app: &AppHandle, url: &str) -> Result<(), CommandError> {
    if let Some(log) = std::env::var_os(OPEN_URL_LOG_ENV).filter(|log| !log.is_empty()) {
        return append_line(Path::new(&log), url);
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| CommandError::File(format!("{url}: {error}")))
}

/// Opens a folder in the system's file manager. Like [`open_url`], end-to-end
/// tests get its path in the log instead.
pub fn open_dir(app: &AppHandle, dir: &Path) -> Result<(), CommandError> {
    if let Some(log) = std::env::var_os(OPEN_URL_LOG_ENV).filter(|log| !log.is_empty()) {
        return append_line(Path::new(&log), &dir.to_string_lossy());
    }
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|error| CommandError::File(format!("{}: {error}", dir.display())))
}

fn append_line(path: &Path, line: &str) -> Result<(), CommandError> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| writeln!(file, "{line}"))
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
}
