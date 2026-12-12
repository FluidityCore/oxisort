//! The tools an agent (or a person) uses to manage mods from a terminal,
//! through the `oxisort-cli` binary. A load order being edited is a draft:
//! nothing reaches the game until `list save`, and the draft is kept on disk
//! between commands so each one can run in its own process.
mod cli;
mod log;
mod notes;
mod package;
mod patches;
mod rules;
mod saves;
mod search;
mod session;
#[cfg(test)]
mod tests;
mod workshop;

use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::Value;

use crate::error::CommandError;
use crate::state::AppState;

pub use cli::main;

/// Runs the tools against one config folder, as the app sees it.
pub struct Agent {
    session: Mutex<session::Session>,
}

impl Agent {
    pub fn new(config_dir: PathBuf) -> Self {
        Self {
            session: Mutex::new(session::Session::new(AppState::new(config_dir))),
        }
    }

    /// Runs one tool with the draft held in memory, as a long-lived session does.
    pub fn execute(&self, name: &str, arguments: Value) -> Result<Value, CommandError> {
        self.lock()?.execute(name, arguments)
    }

    /// Runs one tool with the game's draft read from disk first and written back after,
    /// so separate processes share it.
    pub fn execute_persisted(&self, name: &str, arguments: Value) -> Result<Value, CommandError> {
        let mut session = self.lock()?;
        let key = session::target_key(&arguments)?;
        session.restore(&key);
        let result = session.execute(name, arguments);
        session.persist(&key)?;
        result
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, session::Session>, CommandError> {
        self.session
            .lock()
            .map_err(|error| CommandError::Internal(error.to_string()))
    }
}

/// Matches Tauri's config directory and bundle identifier, without creating a GUI.
pub fn config_dir() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("OXISORT_CONFIG_DIR").filter(|path| !path.is_empty()) {
        return Ok(path.into());
    }
    let context: tauri::Context<tauri::Wry> = tauri::generate_context!();
    Ok(config_root()?.join(&context.config().identifier))
}

#[cfg(windows)]
fn config_root() -> Result<PathBuf, String> {
    std::env::var_os("APPDATA")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| {
            "APPDATA is unavailable; set OXISORT_CONFIG_DIR to the app's config folder".into()
        })
}

#[cfg(target_os = "macos")]
fn config_root() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support"))
        .ok_or_else(|| "HOME is unavailable; set OXISORT_CONFIG_DIR".into())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn config_root() -> Result<PathBuf, String> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or_else(|| "config directory is unavailable; set OXISORT_CONFIG_DIR".into())
}
