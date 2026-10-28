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
    if let Some(logged) = log_instead(url) {
        return logged;
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| CommandError::File(format!("{url}: {error}")))
}

/// Opens a folder, or a file with its default program, in the system. Like
/// [`open_url`], end-to-end tests get its path in the log instead.
pub fn open_dir(app: &AppHandle, dir: &Path) -> Result<(), CommandError> {
    if let Some(logged) = log_instead(&dir.to_string_lossy()) {
        return logged;
    }
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|error| CommandError::File(format!("{}: {error}", dir.display())))
}

/// Shows a file in its folder in the system's file manager. Under the
/// end-to-end log the line is `reveal <path>`.
pub fn reveal_file(app: &AppHandle, path: &Path) -> Result<(), CommandError> {
    if let Some(logged) = log_instead(&format!("reveal {}", path.display())) {
        return logged;
    }
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
}

/// Under the end-to-end log, the result of recording `line` instead of acting.
fn log_instead(line: &str) -> Option<Result<(), CommandError>> {
    let log = std::env::var_os(OPEN_URL_LOG_ENV).filter(|log| !log.is_empty())?;
    Some(append_line(Path::new(&log), line))
}

fn append_line(path: &Path, line: &str) -> Result<(), CommandError> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| writeln!(file, "{line}"))
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
}
