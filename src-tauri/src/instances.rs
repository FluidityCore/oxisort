//! Game instances: a named set of a game's paths with its own settings,
//! history, lists, notes, rules and caches.
//!
//! An instance is addressed by a key. The Default instance's key is the game id
//! (`rimworld`) and its folder is the one every user already has, so nothing
//! is migrated. Any other instance has the key `<game id>@<instance id>` and
//! the folder `<config dir>/<key>/`. The modules that keep per-game files in
//! `base.join(game_id)` therefore work per instance when given the key, and
//! [`split_key`] gives back the game for the adapter.
//!
//! Everything here touches Oxisort's own config folder only, never the game's.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use oxisort_core::GameAdapter;
use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::process::{create_zip, extract_archive};
use crate::settings::{self, GameSettings, read_json, write_json};

/// Name of the Default instance, which can't be renamed or deleted.
pub const DEFAULT_NAME: &str = "Default";

const SEPARATOR: char = '@';
const MANIFEST: &str = "instance.json";
/// Where a backup is unpacked before it becomes an instance.
const SCRATCH: &str = ".restore";
/// Left out of clones and backups: the game's saves backups are big and belong
/// to the installation, not to the instance's setup.
const NOT_COPIED: &[&str] = &[
    "backups",
    "instance-order.json",
    ".playtime.json",
    crate::instance_import::PENDING,
];
const MAX_NAME_CHARS: usize = 40;
const MAX_ID_CHARS: usize = 30;

/// An instance as listed in the instance selector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Instance {
    /// What to pass as `game_id` to every command to work in this instance.
    pub key: String,
    pub name: String,
    pub is_default: bool,
}

/// Card details, read separately so the instance selector stays cheap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct InstanceSummary {
    #[serde(flatten)]
    pub instance: Instance,
    pub game_version: Option<String>,
    pub active_mod_count: Option<u32>,
    /// Last selection, as an ISO 8601 UTC date.
    pub last_used: Option<String>,
    pub last_played: Option<String>,
    pub played_seconds: u64,
    pub has_cover: bool,
}

/// Reads card details without scanning mods or changing game files.
pub fn summaries(base: &Path, adapter: &dyn GameAdapter) -> Vec<InstanceSummary> {
    list(base, adapter.id().as_str())
        .into_iter()
        .map(|instance| summary(base, adapter, instance))
        .collect()
}

fn summary(base: &Path, adapter: &dyn GameAdapter, instance: Instance) -> InstanceSummary {
    let history = crate::playtime::Playtime::load(&base.join(&instance.key));
    let paths = settings::resolve_paths(adapter, &settings::load(base, &instance.key)).ok();
    let game_version = paths.as_ref().and_then(|paths| adapter.game_version(paths));
    let active_mod_count = summary_active(base, adapter, &instance.key, paths.as_ref())
        .and_then(|ids| u32::try_from(ids.len()).ok());
    InstanceSummary {
        last_used: last_used(base, &instance.key),
        played_seconds: history.total_seconds(),
        last_played: history.last_played,
        has_cover: cover_path(base, &instance.key).is_some(),
        instance,
        game_version,
        active_mod_count,
    }
}

fn summary_active(
    base: &Path,
    adapter: &dyn GameAdapter,
    key: &str,
    paths: Option<&oxisort_core::GamePaths>,
) -> Option<Vec<String>> {
    match crate::active_list::saved(base, key) {
        Ok(Some(own)) => own.ids,
        Ok(None) => paths.and_then(|paths| adapter.read_active(paths).ok().flatten()),
        Err(_) => None,
    }
}

const COVER_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp"];
const MAX_COVER_BYTES: u64 = 10 * 1024 * 1024;

pub fn cover_path(base: &Path, key: &str) -> Option<PathBuf> {
    COVER_EXTENSIONS
        .iter()
        .map(|ext| base.join(key).join(format!("cover.{ext}")))
        .find(|path| path.is_file())
}

fn checked_instance(base: &Path, key: &str) -> Result<(), CommandError> {
    let (game, _) = split_key(key).ok_or_else(|| CommandError::UnknownGame(key.into()))?;
    existing_of(base, game, key).map(drop)
}

/// Copies the selected image into the instance, including Default.
pub fn set_cover(base: &Path, key: &str, source: &Path) -> Result<(), CommandError> {
    checked_instance(base, key)?;
    let ext = source
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if !COVER_EXTENSIONS.contains(&ext.as_str()) {
        return Err(CommandError::Unavailable(
            "cover must be PNG, JPG, JPEG or WebP".into(),
        ));
    }
    let bytes = cover_bytes(source)?;
    let dir = base.join(key);
    fs::create_dir_all(&dir).map_err(io_error(&dir))?;
    let destination = dir.join(format!("cover.{ext}"));
    let temporary = dir.join(".cover-upload");
    fs::write(&temporary, bytes).map_err(io_error(&temporary))?;
    fs::rename(&temporary, &destination).map_err(io_error(&destination))?;
    remove_covers(base, key, Some(&destination))
}

fn cover_bytes(path: &Path) -> Result<Vec<u8>, CommandError> {
    use std::io::Read;
    let file = fs::File::open(path).map_err(io_error(path))?;
    let mut bytes = Vec::new();
    file.take(MAX_COVER_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(io_error(path))?;
    if bytes.len() as u64 > MAX_COVER_BYTES {
        return Err(CommandError::Unavailable(
            "cover image exceeds the 10 MB limit".into(),
        ));
    }
    Ok(bytes)
}

pub fn read_cover(base: &Path, key: &str) -> Result<Vec<u8>, CommandError> {
    checked_instance(base, key)?;
    let path = cover_path(base, key)
        .ok_or_else(|| CommandError::Unavailable("this instance has no cover".into()))?;
    cover_bytes(&path)
}

pub fn clear_cover(base: &Path, key: &str) -> Result<(), CommandError> {
    checked_instance(base, key)?;
    remove_covers(base, key, None)
}

fn remove_covers(base: &Path, key: &str, keep: Option<&Path>) -> Result<(), CommandError> {
    for ext in COVER_EXTENSIONS {
        let path = base.join(key).join(format!("cover.{ext}"));
        if Some(path.as_path()) != keep && path.is_file() {
            fs::remove_file(&path).map_err(io_error(&path))?;
        }
    }
    Ok(())
}

pub fn last_used(base: &Path, key: &str) -> Option<String> {
    read_json(&base.join(key).join("last-used.json"))
}

/// Records selection for Default and named instances in their own folders.
pub fn mark_used(base: &Path, key: &str) -> Result<(), CommandError> {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    write_json(
        &base.join(key).join("last-used.json"),
        &crate::dates::iso_utc(seconds),
    )
}

/// How a new instance starts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(tag = "kind")]
pub enum Seed {
    /// Nothing is set: the game is auto-detected.
    Empty,
    /// A separate installation with data owned by the new instance.
    Separate {
        from: String,
        game_dir: PathBuf,
        copy_config: bool,
    },
    /// The game and config folders of the instance with this key.
    Paths { from: String },
    /// Everything of the instance with this key: settings, history, lists…
    Clone { from: String },
}

/// What an instance's folder says about it. Part of every backup.
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(default)]
struct Manifest {
    game: String,
    name: String,
}

/// The game id and the instance id (`None` for Default) in `key`, or `None`
/// if it isn't a key. Instance ids are lowercase ASCII words joined by dashes,
/// so a key never leaves the config folder.
pub fn split_key(key: &str) -> Option<(&str, Option<&str>)> {
    match key.split_once(SEPARATOR) {
        None => (!key.is_empty()).then_some((key, None)),
        Some((game, id)) => (!game.is_empty() && is_instance_id(id)).then_some((game, Some(id))),
    }
}

fn is_instance_id(id: &str) -> bool {
    !id.is_empty()
        && id.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

fn key_of(game_id: &str, instance_id: &str) -> String {
    format!("{game_id}{SEPARATOR}{instance_id}")
}

/// Whether `key` names the Default instance or an instance that exists.
pub fn exists(base: &Path, key: &str) -> bool {
    match split_key(key) {
        Some((_, None)) => true,
        Some(_) => base.join(key).join(MANIFEST).is_file(),
        None => false,
    }
}

/// Saved order, or Default first and then by name when no order has been saved.
pub fn list(base: &Path, game_id: &str) -> Vec<Instance> {
    let prefix = key_of(game_id, "");
    let mut others: Vec<Instance> = fs::read_dir(base)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let key = entry.file_name().into_string().ok()?;
            key.starts_with(&prefix).then_some(())?;
            let name = read_manifest(&entry.path())?.name;
            Some(Instance {
                key,
                name,
                is_default: false,
            })
        })
        .collect();
    others.sort_by_key(|instance| instance.name.to_lowercase());
    let default = Instance {
        key: game_id.to_string(),
        name: DEFAULT_NAME.to_string(),
        is_default: true,
    };
    let mut instances: Vec<_> = std::iter::once(default).chain(others).collect();
    let path = base.join(game_id).join("instance-order.json");
    if path.is_file() {
        apply_order(&mut instances, &read_json::<Vec<String>>(&path));
    }
    instances
}

fn apply_order(instances: &mut [Instance], keys: &[String]) {
    instances.sort_by_key(|instance| {
        (
            keys.iter()
                .position(|key| key == &instance.key)
                .unwrap_or(keys.len()),
            instance.name.to_lowercase(),
        )
    });
}

/// Keeps only existing keys, once each; newly discovered instances follow by name.
pub fn reorder(base: &Path, game_id: &str, keys: &[String]) -> Result<(), CommandError> {
    let mut instances = list(base, game_id);
    apply_order(&mut instances, keys);
    let ordered: Vec<_> = instances.into_iter().map(|instance| instance.key).collect();
    write_json(&base.join(game_id).join("instance-order.json"), &ordered)
}

/// Makes a new instance of `game_id` named `name`, started as `seed` says.
pub fn create(
    base: &Path,
    game_id: &str,
    name: &str,
    seed: &Seed,
) -> Result<Instance, CommandError> {
    let name = checked_name(base, game_id, name, None)?;
    let key = key_of(game_id, &free_id(base, game_id, &name));
    let dir = base.join(&key);
    let made = fs::create_dir_all(&dir)
        .map_err(io_error(&dir))
        .and_then(|()| fill(base, game_id, &key, seed))
        .and_then(|()| write_manifest(&dir, game_id, &name));
    if let Err(error) = made {
        // The folder was created by this call, so nothing else is lost.
        let _ = fs::remove_dir_all(&dir);
        return Err(error);
    }
    Ok(Instance {
        key,
        name,
        is_default: false,
    })
}

fn fill(base: &Path, game_id: &str, key: &str, seed: &Seed) -> Result<(), CommandError> {
    match seed {
        Seed::Empty => Ok(()),
        Seed::Separate { .. } => Err(CommandError::Unavailable(
            "use the adapter to create a separate instance".into(),
        )),
        Seed::Paths { from } => {
            let source = settings::load(base, existing_of(base, game_id, from)?);
            let paths = GameSettings {
                game_dir: source.game_dir,
                config_dir: source.config_dir,
                ..GameSettings::default()
            };
            settings::save(base, key, &paths)?;
            crate::active_list::seed(base, from, key)
        }
        Seed::Clone { from } => copy_dir(
            &base.join(existing_of(base, game_id, from)?),
            &base.join(key),
        ),
    }
}

/// `key` if it is an existing instance of `game_id`.
fn existing_of<'a>(base: &Path, game_id: &str, key: &'a str) -> Result<&'a str, CommandError> {
    match split_key(key) {
        Some((game, _)) if game == game_id && exists(base, key) => Ok(key),
        _ => Err(CommandError::UnknownGame(key.to_string())),
    }
}

/// Changes the name of the instance `key`. Default keeps its name.
pub fn rename(base: &Path, key: &str, name: &str) -> Result<Instance, CommandError> {
    let (game_id, dir) = non_default(base, key, "renamed")?;
    let name = checked_name(base, game_id, name, Some(key))?;
    write_manifest(&dir, game_id, &name)?;
    Ok(Instance {
        key: key.to_string(),
        name,
        is_default: false,
    })
}

/// Deletes the instance `key` with all its settings, history and lists. The
/// Default instance and the game's own files are never touched.
pub fn delete(base: &Path, key: &str) -> Result<(), CommandError> {
    let (_, dir) = non_default(base, key, "deleted")?;
    fs::remove_dir_all(&dir).map_err(io_error(&dir))
}

/// The game id and folder of `key`, if it is an existing instance other than Default.
fn non_default<'a>(
    base: &Path,
    key: &'a str,
    action: &str,
) -> Result<(&'a str, PathBuf), CommandError> {
    match split_key(key) {
        Some((_, None)) => Err(CommandError::Unavailable(format!(
            "the {DEFAULT_NAME} instance can't be {action}"
        ))),
        Some((game_id, Some(_))) if exists(base, key) => Ok((game_id, base.join(key))),
        _ => Err(CommandError::UnknownGame(key.to_string())),
    }
}

/// Packs the instance `key` into the zip `archive`.
pub fn backup(base: &Path, key: &str, archive: &Path) -> Result<(), CommandError> {
    let (game_id, _) = split_key(key).ok_or_else(|| CommandError::UnknownGame(key.into()))?;
    if !exists(base, key) {
        return Err(CommandError::UnknownGame(key.to_string()));
    }
    let dir = base.join(key);
    if archive.starts_with(&dir) {
        return Err(CommandError::Unavailable(
            "a backup can't be saved inside the instance it backs up".into(),
        ));
    }
    let name = list(base, game_id)
        .into_iter()
        .find(|instance| instance.key == key)
        .map_or_else(|| DEFAULT_NAME.to_string(), |instance| instance.name);
    write_manifest(&dir, game_id, &name)?;
    create_zip(archive, &dir, &backed_up_names(&dir)?)
}

fn backed_up_names(dir: &Path) -> Result<Vec<OsString>, CommandError> {
    let entries = fs::read_dir(dir).map_err(io_error(dir))?;
    Ok(entries
        .flatten()
        .map(|entry| entry.file_name())
        .filter(|name| !NOT_COPIED.iter().any(|skipped| name == skipped))
        .collect())
}

/// Makes a new instance from a backup made by [`backup`]. It gets the backup's
/// name, or the next free variant of it. `is_game` tells which games exist.
pub fn restore(
    base: &Path,
    archive: &Path,
    is_game: impl Fn(&str) -> bool,
) -> Result<Instance, CommandError> {
    let scratch = base.join(SCRATCH);
    // A leftover from an interrupted restore.
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(&scratch).map_err(io_error(&scratch))?;
    let restored = extract_archive(archive, &scratch, "the instance backup")
        .and_then(|()| adopt(base, &scratch, is_game));
    let _ = fs::remove_dir_all(&scratch);
    restored
}

fn adopt(
    base: &Path,
    unpacked: &Path,
    is_game: impl Fn(&str) -> bool,
) -> Result<Instance, CommandError> {
    let manifest = read_manifest(unpacked)
        .filter(|manifest| is_game(&manifest.game))
        .ok_or_else(|| CommandError::File("this isn't an Oxisort instance backup".into()))?;
    let name = available_name(base, &manifest.game, &manifest.name);
    let key = key_of(&manifest.game, &free_id(base, &manifest.game, &name));
    let dir = base.join(&key);
    fs::rename(unpacked, &dir).map_err(io_error(&dir))?;
    write_manifest(&dir, &manifest.game, &name)?;
    Ok(Instance {
        key,
        name,
        is_default: false,
    })
}

fn read_manifest(dir: &Path) -> Option<Manifest> {
    let manifest: Manifest = read_json(&dir.join(MANIFEST));
    (!manifest.name.is_empty()).then_some(manifest)
}

fn write_manifest(dir: &Path, game_id: &str, name: &str) -> Result<(), CommandError> {
    let manifest = Manifest {
        game: game_id.to_string(),
        name: name.to_string(),
    };
    write_json(&dir.join(MANIFEST), &manifest)
}

/// The trimmed `name`, if it is usable: not empty, not too long, and not the
/// name of another instance of the game (`except` is the key being renamed).
fn checked_name(
    base: &Path,
    game_id: &str,
    name: &str,
    except: Option<&str>,
) -> Result<String, CommandError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err(CommandError::Unavailable(format!(
            "an instance name has 1 to {MAX_NAME_CHARS} characters"
        )));
    }
    if name_taken(base, game_id, name, except) {
        return Err(CommandError::Unavailable(format!(
            "an instance named {name} already exists"
        )));
    }
    Ok(name.to_string())
}

fn name_taken(base: &Path, game_id: &str, name: &str, except: Option<&str>) -> bool {
    list(base, game_id)
        .iter()
        .filter(|instance| Some(instance.key.as_str()) != except)
        .any(|instance| instance.name.to_lowercase() == name.to_lowercase())
}

/// `name`, or `name (2)`, `name (3)`… when it is taken.
fn available_name(base: &Path, game_id: &str, name: &str) -> String {
    let name = name.trim();
    let mut candidate = name.to_string();
    let mut number = 2;
    while name_taken(base, game_id, &candidate, None) {
        candidate = format!("{name} ({number})");
        number += 1;
    }
    candidate
}

/// An instance id made from `name` that no folder of the game uses yet.
fn free_id(base: &Path, game_id: &str, name: &str) -> String {
    let slug = slug(name);
    let mut id = slug.clone();
    let mut number = 2;
    while base.join(key_of(game_id, &id)).exists() {
        id = format!("{slug}-{number}");
        number += 1;
    }
    id
}

fn slug(name: &str) -> String {
    let words: Vec<String> = name
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect();
    let slug: String = words.join("-").chars().take(MAX_ID_CHARS).collect();
    match slug.trim_end_matches('-') {
        "" => "instance".to_string(),
        trimmed => trimmed.to_string(),
    }
}

/// Copies the folder `from` to `to`, leaving out [`NOT_COPIED`] at the top.
fn copy_dir(from: &Path, to: &Path) -> Result<(), CommandError> {
    let Ok(entries) = fs::read_dir(from) else {
        // The instance never saved anything: there is nothing to copy.
        return Ok(());
    };
    fs::create_dir_all(to).map_err(io_error(to))?;
    for entry in entries.flatten() {
        if NOT_COPIED
            .iter()
            .any(|skipped| entry.file_name() == *skipped)
        {
            continue;
        }
        copy_entry(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

fn copy_entry(from: &Path, to: &Path) -> Result<(), CommandError> {
    if from.is_dir() {
        fs::create_dir_all(to).map_err(io_error(to))?;
        for entry in fs::read_dir(from).map_err(io_error(from))?.flatten() {
            copy_entry(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    fs::copy(from, to).map(drop).map_err(io_error(from))
}

fn io_error(path: &Path) -> impl Fn(io::Error) -> CommandError + '_ {
    move |error| CommandError::File(format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &str = "rimworld";

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-instances-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make(base: &Path, name: &str) -> Instance {
        create(base, GAME, name, &Seed::Empty).unwrap()
    }

    fn listed_keys(base: &Path, game: &str) -> Vec<String> {
        list(base, game)
            .into_iter()
            .map(|instance| instance.key)
            .collect()
    }

    #[test]
    fn no_saved_order_keeps_default_first_then_names() {
        let base = temp("order-default");
        let zebra = make(&base, "Zebra");
        let alpha = make(&base, "Alpha");
        assert_eq!(listed_keys(&base, GAME), [GAME, &alpha.key, &zebra.key]);
    }

    #[test]
    fn play_history_travels_with_clones_and_backups_but_selection_is_independent() {
        let base = temp("play-history-copy");
        let mut history = crate::playtime::Playtime::default();
        history.begin(100);
        history.observe(145);
        history.save(&base.join(GAME)).unwrap();
        mark_used(&base, GAME).unwrap();
        let named = create(&base, GAME, "Copy", &Seed::Clone { from: GAME.into() }).unwrap();
        let archive = base.join("backup.zip");
        backup(&base, GAME, &archive).unwrap();
        let restored = restore(&base, &archive, |game| game == GAME).unwrap();
        for key in [GAME, &named.key, &restored.key] {
            let history = crate::playtime::Playtime::load(&base.join(key));
            assert_eq!(history.total_seconds(), 45);
            assert_eq!(history.last_played, Some(crate::dates::iso_utc(100)));
        }
        let cards = summaries(&base, &oxisort_rimworld::RimWorld);
        assert!(cards.iter().all(|card| card.played_seconds == 45));
        assert!(cards.iter().all(|card| card.last_played != card.last_used));
    }

    #[test]
    fn saved_order_survives_renaming_and_applies_to_summaries() {
        let base = temp("order-persist");
        let game = crate::test_support::EXAMPLE_ID;
        let named = create(&base, game, "Work", &Seed::Empty).unwrap();
        reorder(&base, game, &[named.key.clone(), game.into()]).unwrap();
        rename(&base, &named.key, "Zebra").unwrap();
        assert_eq!(listed_keys(&base, game), [named.key.as_str(), game]);
        let cards = summaries(&base, &crate::test_support::ExampleGame);
        assert_eq!(cards[0].instance.key, named.key);
        assert!(base.join(game).join("instance-order.json").is_file());
    }

    #[test]
    fn ordering_ignores_unknown_duplicate_and_deleted_keys_and_appends_new_names() {
        let base = temp("order-keys");
        let zebra = make(&base, "Zebra");
        let alpha = make(&base, "Alpha");
        let other = create(&base, "other", "Other", &Seed::Empty).unwrap();
        reorder(
            &base,
            GAME,
            &[
                zebra.key.clone(),
                "missing".into(),
                zebra.key.clone(),
                other.key,
            ],
        )
        .unwrap();
        assert_eq!(
            listed_keys(&base, GAME),
            [zebra.key.as_str(), &alpha.key, GAME]
        );
        delete(&base, &zebra.key).unwrap();
        let beta = make(&base, "Beta");
        assert_eq!(
            listed_keys(&base, GAME),
            [alpha.key.as_str(), GAME, &beta.key]
        );
        assert_eq!(listed_keys(&base, "other"), ["other", "other@other"]);
    }

    #[test]
    fn instance_order_does_not_travel_with_clones_or_backups() {
        let base = temp("order-copy");
        reorder(&base, GAME, &[GAME.into()]).unwrap();
        let named = create(&base, GAME, "Copy", &Seed::Clone { from: GAME.into() }).unwrap();
        assert!(!base.join(&named.key).join("instance-order.json").exists());
        let archive = base.join("backup.zip");
        backup(&base, GAME, &archive).unwrap();
        let restored = restore(&base, &archive, |game| game == GAME).unwrap();
        assert!(
            !base
                .join(&restored.key)
                .join("instance-order.json")
                .exists()
        );
    }

    #[test]
    fn covers_set_replace_clear_and_report_in_summaries() {
        let base = temp("covers");
        let adapter = crate::test_support::ExampleGame;
        let game = crate::test_support::EXAMPLE_ID;
        let named = create(&base, game, "Work", &Seed::Empty).unwrap();
        let png = base.join("selected.png");
        let jpg = base.join("selected.JPG");
        fs::write(&png, b"png").unwrap();
        fs::write(&jpg, b"jpg").unwrap();
        for key in [game, named.key.as_str()] {
            assert!(read_cover(&base, key).is_err());
            set_cover(&base, key, &png).unwrap();
            assert_eq!(read_cover(&base, key).unwrap(), b"png");
            assert!(
                summaries(&base, &adapter)
                    .iter()
                    .find(|s| s.instance.key == key)
                    .unwrap()
                    .has_cover
            );
            set_cover(&base, key, &jpg).unwrap();
            assert!(!base.join(key).join("cover.png").exists());
            assert_eq!(read_cover(&base, key).unwrap(), b"jpg");
            clear_cover(&base, key).unwrap();
            clear_cover(&base, key).unwrap();
            assert!(
                !summaries(&base, &adapter)
                    .iter()
                    .find(|s| s.instance.key == key)
                    .unwrap()
                    .has_cover
            );
        }
    }

    #[test]
    fn rejected_cover_preserves_the_previous_image() {
        let base = temp("cover-limit");
        let source = base.join("image.png");
        fs::write(&source, b"original").unwrap();
        set_cover(&base, GAME, &source).unwrap();
        fs::File::create(&source)
            .unwrap()
            .set_len(MAX_COVER_BYTES + 1)
            .unwrap();
        assert!(
            matches!(set_cover(&base, GAME, &source), Err(CommandError::Unavailable(message)) if message.contains("10 MB"))
        );
        let invalid = base.join("image.txt");
        fs::write(&invalid, b"text").unwrap();
        assert!(set_cover(&base, GAME, &invalid).is_err());
        assert_eq!(read_cover(&base, GAME).unwrap(), b"original");
        assert!(set_cover(&base, "rimworld@missing", &source).is_err());
    }

    #[test]
    fn cover_travels_with_clone_and_backup() {
        let base = temp("cover-copy");
        let image = base.join("image.webp");
        fs::write(&image, b"cover").unwrap();
        set_cover(&base, GAME, &image).unwrap();
        let copied = create(&base, GAME, "Copy", &Seed::Clone { from: GAME.into() }).unwrap();
        assert_eq!(read_cover(&base, &copied.key).unwrap(), b"cover");
        let archive = base.join("cover-backup.zip");
        backup(&base, GAME, &archive).unwrap();
        let restored = restore(&base, &archive, |game| game == GAME).unwrap();
        assert_eq!(read_cover(&base, &restored.key).unwrap(), b"cover");
        let paths = create(&base, GAME, "Paths", &Seed::Paths { from: GAME.into() }).unwrap();
        assert_eq!(cover_path(&base, &paths.key), None);
    }

    #[test]
    fn unresolved_instances_remain_in_summaries_with_null_details() {
        let base = temp("summary-unresolved");
        let adapter = crate::test_support::ExampleGame;
        let game = crate::test_support::EXAMPLE_ID;
        create(&base, game, "Work", &Seed::Empty).unwrap();
        mark_used(&base, game).unwrap();
        let listed = summaries(&base, &adapter);
        assert_eq!(listed.len(), 2);
        for item in listed {
            assert_eq!(item.game_version, None);
            assert_eq!(item.active_mod_count, None);
            assert_eq!(item.last_used, last_used(&base, &item.instance.key));
            assert_eq!(item.last_used.is_some(), item.instance.is_default);
        }
    }

    #[test]
    fn summaries_read_each_instances_active_list_without_changing_it() {
        let base = temp("summary-resolved");
        let game = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld",
        );
        let named = make(&base, "Work");
        for (key, ids, count) in [(GAME, "<li>a</li>", 1), (named.key.as_str(), "", 0)] {
            let config = base.join(key).join("config");
            fs::create_dir_all(&config).unwrap();
            let xml = format!("<ModsConfigData><activeMods>{ids}</activeMods></ModsConfigData>");
            fs::write(config.join("ModsConfig.xml"), &xml).unwrap();
            let options = GameSettings {
                game_dir: Some(game.clone()),
                config_dir: Some(config.clone()),
                ..GameSettings::default()
            };
            settings::save(&base, key, &options).unwrap();
            let item = summaries(&base, &oxisort_rimworld::RimWorld)
                .into_iter()
                .find(|item| item.instance.key == key)
                .unwrap();
            assert_eq!(item.game_version.as_deref(), Some("1.7"));
            assert_eq!(item.active_mod_count, Some(count));
            assert_eq!(
                fs::read_to_string(config.join("ModsConfig.xml")).unwrap(),
                xml
            );
        }
    }

    #[test]
    fn default_instance_is_the_legacy_game_folder() {
        let base = temp("default");
        settings::save(&base, GAME, &GameSettings::default()).unwrap();
        assert_eq!(split_key(GAME), Some((GAME, None)));
        assert!(exists(&base, GAME));
        assert!(base.join(GAME).join("settings.json").is_file());
        let listed = list(&base, GAME);
        assert_eq!(listed.len(), 1);
        assert!(listed[0].is_default);
        assert_eq!(listed[0].key, GAME);
    }

    #[test]
    fn each_instance_has_its_own_folder_next_to_the_default() {
        let base = temp("paths");
        let work = make(&base, "Work setup");
        assert_eq!(work.key, "rimworld@work-setup");
        assert_eq!(split_key(&work.key), Some((GAME, Some("work-setup"))));
        assert!(base.join(&work.key).join(MANIFEST).is_file());
        assert!(!base.join(GAME).exists());
        let keys: Vec<_> = list(&base, GAME).into_iter().map(|i| i.key).collect();
        assert_eq!(keys, [GAME, "rimworld@work-setup"]);
    }

    #[test]
    fn keys_cannot_leave_the_config_folder() {
        for key in [
            "",
            "@x",
            "rimworld@",
            "rimworld@..",
            "rimworld@a/b",
            "rimworld@A",
            "rimworld@a--b",
        ] {
            assert_eq!(split_key(key), None, "{key}");
        }
    }

    #[test]
    fn names_are_unique_per_game_and_never_default() {
        let base = temp("names");
        make(&base, "Work");
        for name in ["work", " WORK ", "default", "", &"x".repeat(41)] {
            assert!(create(&base, GAME, name, &Seed::Empty).is_err(), "{name:?}");
        }
        let other = create(&base, "zomboid", "Work", &Seed::Empty).unwrap();
        assert_eq!(other.key, "zomboid@work");
    }

    #[test]
    fn same_slug_gets_a_free_id() {
        let base = temp("slugs");
        let first = make(&base, "A b");
        let second = make(&base, "A-b");
        assert_eq!(
            (first.key.as_str(), second.key.as_str()),
            ("rimworld@a-b", "rimworld@a-b-2")
        );
        assert_eq!(make(&base, "!!!").key, "rimworld@instance");
    }

    #[test]
    fn creating_from_current_paths_copies_only_the_paths() {
        let base = temp("from-paths");
        let source = GameSettings {
            game_dir: Some("game".into()),
            config_dir: Some("config".into()),
            launch_args: "-fast".into(),
            ..GameSettings::default()
        };
        settings::save(&base, GAME, &source).unwrap();
        let seed = Seed::Paths { from: GAME.into() };
        let copy = create(&base, GAME, "Paths", &seed).unwrap();
        let loaded = settings::load(&base, &copy.key);
        assert_eq!(loaded.game_dir, source.game_dir);
        assert_eq!(loaded.config_dir, source.config_dir);
        assert_eq!(loaded.launch_args, "");
    }

    #[test]
    fn cloning_copies_settings_history_and_lists_but_not_saves_backups() {
        let base = temp("clone");
        let source = base.join(GAME);
        fs::create_dir_all(source.join("history")).unwrap();
        fs::create_dir_all(source.join("backups")).unwrap();
        fs::write(source.join("settings.json"), r#"{"launch_args":"-x"}"#).unwrap();
        fs::write(source.join("history").join("1.json"), "[]").unwrap();
        fs::write(source.join("backups").join("Saves.zip"), "zip").unwrap();
        let seed = Seed::Clone { from: GAME.into() };
        let copy = create(&base, GAME, "Copy", &seed).unwrap();
        let dir = base.join(&copy.key);
        assert_eq!(settings::load(&base, &copy.key).launch_args, "-x");
        assert!(dir.join("history").join("1.json").is_file());
        assert!(!dir.join("backups").exists());
        assert!(source.join("backups").join("Saves.zip").is_file());
    }

    #[test]
    fn a_failed_create_leaves_no_folder() {
        let base = temp("failed");
        let seed = Seed::Clone {
            from: "rimworld@missing".into(),
        };
        assert!(create(&base, GAME, "Nope", &seed).is_err());
        assert!(list(&base, GAME).len() == 1);
        assert!(!base.join("rimworld@nope").exists());
    }

    #[test]
    fn rename_changes_the_name_not_the_key() {
        let base = temp("rename");
        let work = make(&base, "Work");
        make(&base, "Play");
        let renamed = rename(&base, &work.key, "Job").unwrap();
        assert_eq!(
            (renamed.key.as_str(), renamed.name.as_str()),
            (work.key.as_str(), "Job")
        );
        assert!(rename(&base, &work.key, "play").is_err());
        assert!(rename(&base, &work.key, "Job").is_ok());
        assert!(rename(&base, GAME, "Other").is_err());
        let names: Vec<_> = list(&base, GAME).into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["Default", "Job", "Play"]);
    }

    #[test]
    fn delete_removes_only_that_instance_and_never_the_default() {
        let base = temp("delete");
        settings::save(&base, GAME, &GameSettings::default()).unwrap();
        let work = make(&base, "Work");
        let play = make(&base, "Play");
        assert!(delete(&base, GAME).is_err());
        assert!(delete(&base, "rimworld@missing").is_err());
        delete(&base, &work.key).unwrap();
        assert!(!base.join(&work.key).exists());
        assert!(base.join(&play.key).is_dir());
        assert!(base.join(GAME).join("settings.json").is_file());
        assert!(!exists(&base, &work.key));
    }

    #[test]
    fn backup_and_restore_round_trip() {
        let base = temp("round-trip");
        let work = make(&base, "Work");
        let settings = GameSettings {
            launch_args: "-work".into(),
            ..GameSettings::default()
        };
        settings::save(&base, &work.key, &settings).unwrap();
        fs::create_dir_all(base.join(&work.key).join("history")).unwrap();
        fs::write(base.join(&work.key).join("history").join("1.json"), "[1]").unwrap();
        let archive = base.join("work.zip");
        backup(&base, &work.key, &archive).unwrap();
        assert!(archive.is_file());

        delete(&base, &work.key).unwrap();
        let restored = restore(&base, &archive, |game| game == GAME).unwrap();
        assert_eq!(
            (restored.key.as_str(), restored.name.as_str()),
            (work.key.as_str(), "Work")
        );
        assert_eq!(settings::load(&base, &restored.key).launch_args, "-work");
        let history = base.join(&restored.key).join("history").join("1.json");
        assert_eq!(fs::read_to_string(history).unwrap(), "[1]");
        assert!(!base.join(SCRATCH).exists());
    }

    #[test]
    fn restoring_next_to_the_original_picks_another_name() {
        let base = temp("restore-twice");
        let work = make(&base, "Work");
        let archive = base.join("work.zip");
        backup(&base, &work.key, &archive).unwrap();
        let copy = restore(&base, &archive, |game| game == GAME).unwrap();
        assert_eq!(
            (copy.key.as_str(), copy.name.as_str()),
            ("rimworld@work-2", "Work (2)")
        );
    }

    #[test]
    fn the_default_instance_can_be_backed_up_and_restored_as_a_new_one() {
        let base = temp("default-backup");
        let settings = GameSettings {
            launch_args: "-default".into(),
            ..GameSettings::default()
        };
        settings::save(&base, GAME, &settings).unwrap();
        let archive = base.join("default.zip");
        backup(&base, GAME, &archive).unwrap();
        let copy = restore(&base, &archive, |game| game == GAME).unwrap();
        assert_eq!(copy.name, "Default (2)");
        assert_eq!(settings::load(&base, &copy.key).launch_args, "-default");
    }

    #[test]
    fn restore_refuses_other_zips_and_games_that_are_not_registered() {
        let base = temp("restore-bad");
        let work = make(&base, "Work");
        let archive = base.join("work.zip");
        backup(&base, &work.key, &archive).unwrap();
        assert!(restore(&base, &archive, |_| false).is_err());
        let other = base.join("other.zip");
        fs::write(base.join("note.txt"), "x").unwrap();
        create_zip(&other, &base, &[OsString::from("note.txt")]).unwrap();
        assert!(restore(&base, &other, |_| true).is_err());
        assert_eq!(list(&base, GAME).len(), 2);
    }

    #[test]
    fn a_backup_cannot_be_saved_inside_its_instance() {
        let base = temp("backup-inside");
        let work = make(&base, "Work");
        let inside = base.join(&work.key).join("work.zip");
        assert!(backup(&base, &work.key, &inside).is_err());
    }

    #[test]
    fn each_instance_resolves_its_own_game_and_config_folders() {
        let game = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld",
        );
        let base = temp("resolve");
        let alt_config = base.join("alt-config");
        let default = GameSettings {
            game_dir: Some(game.clone()),
            ..GameSettings::default()
        };
        settings::save(&base, GAME, &default).unwrap();
        let alt = make(&base, "Alt");
        let own = GameSettings {
            config_dir: Some(alt_config.clone()),
            ..default.clone()
        };
        settings::save(&base, &alt.key, &own).unwrap();

        let adapter = oxisort_rimworld::RimWorld;
        let resolve = |key: &str| settings::resolve_paths(&adapter, &settings::load(&base, key));
        let (main, other) = (resolve(GAME).unwrap(), resolve(&alt.key).unwrap());

        assert_eq!(other.config_dir, Some(alt_config));
        assert_ne!(main.config_dir, other.config_dir);
        assert_eq!(main.game_dir, other.game_dir);
    }
}
