//! Local MCP server. Draft load orders are private to this connection.
mod notes;
mod patches;
mod protocol;
mod schema;
mod search;
mod session;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rmcp::ServiceExt;
use serde_json::Value;

use crate::error::CommandError;
use crate::state::AppState;

pub use protocol::McpServer;

impl McpServer {
    pub fn new(config_dir: PathBuf) -> Self {
        Self::from_state(AppState::new(config_dir))
    }

    fn from_state(state: AppState) -> Self {
        Self {
            session: Arc::new(Mutex::new(session::Session::new(state))),
        }
    }

    /// The same dispatcher serves the wire protocol and fixture tests.
    pub fn execute(&self, name: &str, arguments: Value) -> Result<Value, CommandError> {
        let mut session = self
            .session
            .lock()
            .map_err(|error| CommandError::Internal(error.to_string()))?;
        session.execute(name, arguments)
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

pub async fn serve(config_dir: PathBuf) -> Result<(), String> {
    let service = McpServer::new(config_dir)
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|error| error.to_string())?;
    service.waiting().await.map_err(|error| error.to_string())?;
    Ok(())
}
