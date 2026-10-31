//! Advisory locks shared by the desktop app and its stdio server.
use std::fs::{File, OpenOptions};
use std::path::Path;

use crate::error::CommandError;

pub(crate) fn exclusive(path: &Path) -> Result<File, CommandError> {
    let failure = |error| CommandError::File(format!("{}: {error}", path.display()));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(failure)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(failure)?;
    file.lock().map_err(failure)?;
    Ok(file)
}
