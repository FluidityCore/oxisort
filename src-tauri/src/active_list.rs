//! Instance-owned active orders and publication receipts shared by the UI and the CLI.
use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GameAdapter, GamePaths, Mod};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::error::CommandError;
use crate::instances;
use crate::settings::{self, write_json};

const LIST: &str = "active-list.json";
const RECEIPT: &str = ".oxisort-active.json";

#[derive(Serialize, Deserialize)]
pub(crate) struct ActiveList {
    pub ids: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    instance: String,
    owner: PathBuf,
    hash: String,
}

pub(crate) fn saved(base: &Path, key: &str) -> Result<Option<ActiveList>, CommandError> {
    read_optional(&base.join(key).join(LIST))
}

fn read_optional<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, CommandError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(CommandError::File(format!("{}: {error}", path.display()))),
    };
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| CommandError::File(format!("{}: {error}", path.display())))
}

pub(crate) fn lock(paths: &GamePaths) -> Result<fs::File, CommandError> {
    let dir = paths
        .config_dir
        .as_ref()
        .ok_or_else(|| CommandError::Unavailable("no game config directory".into()))?;
    crate::file_lock::exclusive(&dir.join(".oxisort-active.lock"))
}

pub(crate) fn load(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
) -> Result<Option<Vec<String>>, CommandError> {
    let _lock = paths.config_dir.as_ref().map(|_| lock(paths)).transpose()?;
    load_unlocked(base, key, adapter, paths)
}

/// Reconciles only changes attributable to this instance's last publication.
pub(crate) fn load_unlocked(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
) -> Result<Option<Vec<String>>, CommandError> {
    Ok(load_entries_unlocked(base, key, adapter, paths)?.map(|ids| canonical_ids(adapter, &ids)))
}

pub(crate) fn canonical_ids(adapter: &dyn GameAdapter, ids: &[String]) -> Vec<String> {
    ids.iter().map(|id| adapter.canonical_mod_id(id)).collect()
}

/// Keep copy selectors on disk while exposing stable ids to the UI and the CLI.
fn load_entries_unlocked(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
) -> Result<Option<Vec<String>>, CommandError> {
    let own = saved(base, key)?;
    let receipt = publication(paths)?;
    let authored = receipt
        .as_ref()
        .is_some_and(|receipt| receipt.instance == key && receipt.owner == base);
    if own.is_some() && !authored {
        return Ok(own.and_then(|own| own.ids));
    }
    let game = adapter.read_active(paths)?;
    let external = authored
        && receipt
            .as_ref()
            .is_some_and(|receipt| receipt.hash != hash(&game));
    if own.is_none() || external {
        let entries = game
            .as_ref()
            .map(|ids| adapter.mod_list_ids(ids, &adapter.scan_mods(paths).mods));
        store(base, key, entries.clone())?;
        if external {
            record(base, key, paths, &game)?;
        }
        return Ok(entries);
    }
    Ok(own.and_then(|own| own.ids))
}

fn publication(paths: &GamePaths) -> Result<Option<Receipt>, CommandError> {
    Ok(paths
        .config_dir
        .as_ref()
        .map(|dir| read_optional::<Receipt>(&dir.join(RECEIPT)))
        .transpose()?
        .flatten())
}

fn store(base: &Path, key: &str, ids: Option<Vec<String>>) -> Result<(), CommandError> {
    write_json(&base.join(key).join(LIST), &ActiveList { ids })
}

/// Caller holds the shared game-config lock throughout save/conflict checking.
pub(crate) fn write_unlocked(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    ids: &[String],
) -> Result<(), CommandError> {
    adapter.write_active(paths, ids).map_err(damaged)?;
    publish(base, key, adapter, paths, ids)
}

/// Like `write_unlocked`, but a game file that can't be parsed is first kept
/// as a timestamped `.bak` beside it and then created again by the adapter.
/// Only call it after the user chose to regenerate.
pub(crate) fn regenerate_unlocked(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    ids: &[String],
) -> Result<(), CommandError> {
    match adapter.write_active(paths, ids) {
        Err(AdapterError::Malformed { path, .. }) if path.is_file() => {
            let kept = set_aside(&path)?;
            if let Err(error) = adapter.write_active(paths, ids) {
                // Leave the file where it was if it couldn't be created again.
                let _ = fs::rename(&kept, &path);
                return Err(error.into());
            }
        }
        other => other.map_err(damaged)?,
    }
    publish(base, key, adapter, paths, ids)
}

fn publish(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
    ids: &[String],
) -> Result<(), CommandError> {
    store(base, key, Some(ids.to_vec()))?;
    record(base, key, paths, &adapter.read_active(paths)?)
}

/// A game file that exists but can't be parsed is something the user can
/// resolve; a malformed path that isn't a file (no config folder) is not.
fn damaged(error: AdapterError) -> CommandError {
    match error {
        AdapterError::Malformed { path, message } if path.is_file() => {
            CommandError::DamagedGameFile {
                path: path.display().to_string(),
                message,
            }
        }
        other => other.into(),
    }
}

/// Moves `path` to `<name>.<millis>.bak` next to it, the naming adapters use
/// for their own backups so they prune it with the rest.
fn set_aside(path: &Path) -> Result<PathBuf, CommandError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy())
        .unwrap_or_default();
    let kept = path.with_file_name(format!("{name}.{stamp}.bak"));
    fs::rename(path, &kept)
        .map_err(|error| CommandError::File(format!("{}: {error}", kept.display())))?;
    Ok(kept)
}

/// Called immediately before launching, using the persisted order, never a
/// draft. Returns the ids the game's list got, and the installed mods.
pub(crate) fn synchronize(
    base: &Path,
    key: &str,
    adapter: &dyn GameAdapter,
    paths: &GamePaths,
) -> Result<(Vec<String>, Vec<Mod>), CommandError> {
    let _lock = lock(paths)?;
    let active = load_entries_unlocked(base, key, adapter, paths)?.unwrap_or_default();
    let mut mods = adapter.scan_mods(paths).mods;
    let published = adapter
        .read_active(paths)?
        .map(|ids| adapter.mod_list_ids(&ids, &mods));
    crate::mod_copies::apply_entries(adapter, &active, &mut mods);
    crate::mod_copies::apply_saved(base, key, &mut mods);
    let external = adapter.mod_list_ids(&canonical_ids(adapter, &active), &mods);
    if published.as_deref() != Some(external.as_slice()) {
        write_unlocked(base, key, adapter, paths, &external)?;
    }
    Ok((external, mods))
}

fn record(
    base: &Path,
    key: &str,
    paths: &GamePaths,
    ids: &Option<Vec<String>>,
) -> Result<(), CommandError> {
    let Some(dir) = &paths.config_dir else {
        return Ok(());
    };
    write_json(
        &dir.join(RECEIPT),
        &Receipt {
            instance: key.into(),
            owner: base.into(),
            hash: hash(ids),
        },
    )
}

/// Stable FNV-1a over length-prefixed UTF-8 ids, including absence and order.
fn hash(ids: &Option<Vec<String>>) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    let mut add = |bytes: &[u8]| {
        for byte in bytes {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3);
        }
    };
    add(&[u8::from(ids.is_some())]);
    for id in ids.iter().flatten() {
        add(&(id.len() as u64).to_le_bytes());
        add(id.as_bytes());
    }
    format!("{hash:016x}")
}

/// Gives `key` its own list, as saving one would.
pub(crate) fn assign(base: &Path, key: &str, ids: Vec<String>) -> Result<(), CommandError> {
    store(base, key, Some(ids))
}

pub(crate) fn seed(base: &Path, from: &str, key: &str) -> Result<(), CommandError> {
    if let Some(own) = saved(base, from)? {
        store(base, key, own.ids)?;
    }
    Ok(())
}

/// Whether another instance of the same game keeps its list in `key`'s game config folder.
pub(crate) fn shares_config(base: &Path, adapter: &dyn GameAdapter, key: &str) -> bool {
    let Some((game_id, _)) = instances::split_key(key) else {
        return false;
    };
    let config_of = |instance: &str| {
        settings::resolve_paths(adapter, &settings::load(base, instance))
            .ok()
            .and_then(|paths| paths.config_dir)
    };
    let Some(own) = config_of(key) else {
        return false;
    };
    instances::list(base, game_id)
        .iter()
        .any(|other| other.key != key && config_of(&other.key).as_ref() == Some(&own))
}

/// Separate marker so acknowledging a notice cannot race with an active save.
pub(crate) fn take_notice(base: &Path, key: &str) -> Result<bool, CommandError> {
    if saved(base, key)?.is_none() {
        return Ok(false);
    }
    let path = base.join(key).join("independent-list-notice");
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(CommandError::File(format!("{}: {error}", path.display()))),
    }
}

#[cfg(test)]
#[path = "active_list_tests.rs"]
mod tests;
