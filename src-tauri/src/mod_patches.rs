//! The user's patches over other mods, kept in one patch mod per instance so
//! the patched mods are never edited. Each patch remembers a fingerprint of
//! the mods it targets: when one changes (an update), the patch asks for review.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{DefEntry, GamePaths, Mod, PatchFormat, PatchModMeta, PatchSource, PathCheck};
use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::instances;
use crate::settings::{read_json, write_json};
use crate::state::AppState;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Store {
    pub(crate) patches: Vec<PatchRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct PatchRecord {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) targets: Vec<TargetRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct TargetRecord {
    pub(crate) mod_id: String,
    pub(crate) name: String,
    version: Option<String>,
    fingerprint: String,
}

/// How a patch stands against the mods it targets now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum PatchState {
    Ok,
    /// A targeted mod changed since the patch was written or last reviewed.
    Review,
    /// One of its paths finds nothing (or can't be read) in the targeted mods.
    Broken,
    /// None of the targeted mods is installed.
    MissingTargets,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PatchTarget {
    pub mod_id: String,
    pub name: String,
    pub installed: bool,
    /// The mod changed since the patch was written or last reviewed.
    pub changed: bool,
    /// Version recorded then, and the installed one now.
    pub version_then: Option<String>,
    pub version_now: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PatchProblem {
    pub path: String,
    pub check: PathCheck,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PatchInfo {
    pub id: String,
    pub title: String,
    pub targets: Vec<PatchTarget>,
    pub state: PatchState,
    /// Paths that find nothing or can't be evaluated.
    pub problems: Vec<PatchProblem>,
    pub file: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PatchOverview {
    /// The game has a patch format.
    pub supported: bool,
    pub patch_mod_id: Option<String>,
    pub folder: Option<PathBuf>,
    pub patches: Vec<PatchInfo>,
}

/// A patch to create (no id) or replace (its id).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PatchDraft {
    pub id: Option<String>,
    pub title: String,
    pub targets: Vec<String>,
    pub operations: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SavedPatch {
    pub patch: PatchInfo,
    pub patch_mod_id: String,
    /// The patch mod didn't exist before, so it isn't in any list yet.
    pub created: bool,
}

/// What a patch operation needs from the loaded game, taken in one lock.
pub struct Context {
    pub paths: GamePaths,
    pub mods: Vec<Mod>,
    pub version: Option<String>,
}

pub(crate) fn store_file(base: &Path, key: &str) -> PathBuf {
    base.join(key).join("patches.json")
}

pub(crate) fn context(state: &AppState, key: &str) -> Result<Context, CommandError> {
    state.with_game(key, |game| Context {
        paths: game.paths.clone(),
        mods: game.mods.clone(),
        version: game.version.clone(),
    })
}

/// Runs `run` with the game's patch format, or fails when the game has none.
fn with_format<T>(
    state: &AppState,
    key: &str,
    run: impl FnOnce(&dyn PatchFormat) -> Result<T, CommandError>,
) -> Result<T, CommandError> {
    let adapter = state.adapter(key)?;
    let format = adapter
        .patches()
        .ok_or_else(|| CommandError::Unavailable("patches".into()))?;
    run(format)
}

/// The instance's slug: its id, or `default` for the game's default instance.
pub(crate) fn slug(key: &str) -> &str {
    instances::split_key(key)
        .and_then(|(_, id)| id)
        .unwrap_or("default")
}

pub(crate) fn patch_folder(
    format: &dyn PatchFormat,
    paths: &GamePaths,
    key: &str,
) -> Option<PathBuf> {
    format
        .patch_root(paths)
        .map(|root| root.join(format!("OxisortPatches_{}", slug(key))))
}

pub(crate) fn find<'m>(mods: &'m [Mod], id: &str) -> Option<&'m Mod> {
    mods.iter().find(|found| found.id.id == id)
}

fn target_folders(mods: &[Mod], targets: &[String]) -> Vec<PathBuf> {
    targets
        .iter()
        .filter_map(|id| find(mods, id).map(|found| found.path.clone()))
        .collect()
}

/// Every patch of the instance with its state against the mods installed now.
pub fn overview(state: &AppState, key: &str) -> Result<PatchOverview, CommandError> {
    let adapter = state.adapter(key)?;
    let Some(format) = adapter.patches() else {
        return Ok(PatchOverview {
            supported: false,
            patch_mod_id: None,
            folder: None,
            patches: Vec::new(),
        });
    };
    let context = context(state, key)?;
    let folder = patch_folder(format, &context.paths, key);
    let store: Store = read_json(&store_file(&state.config_dir, key));
    let patches = store
        .patches
        .iter()
        .map(|record| describe(format, &context, folder.as_deref(), record))
        .collect();
    Ok(PatchOverview {
        supported: true,
        patch_mod_id: Some(format.patch_mod_id(slug(key))),
        folder,
        patches,
    })
}

fn describe(
    format: &dyn PatchFormat,
    context: &Context,
    folder: Option<&Path>,
    record: &PatchRecord,
) -> PatchInfo {
    let targets: Vec<PatchTarget> = record
        .targets
        .iter()
        .map(|target| target_state(format, &context.mods, target))
        .collect();
    let file = folder
        .map(|folder| format.patch_file(folder, &record.id))
        .unwrap_or_default();
    let ids: Vec<String> = record.targets.iter().map(|t| t.mod_id.clone()).collect();
    let problems = problems(format, &context.mods, &file, &ids);
    PatchInfo {
        id: record.id.clone(),
        title: record.title.clone(),
        state: state_of(&targets, &problems),
        targets,
        problems,
        file,
    }
}

fn target_state(format: &dyn PatchFormat, mods: &[Mod], target: &TargetRecord) -> PatchTarget {
    let installed = find(mods, &target.mod_id);
    PatchTarget {
        mod_id: target.mod_id.clone(),
        name: target.name.clone(),
        installed: installed.is_some(),
        changed: installed
            .is_some_and(|found| format.fingerprint(&found.path) != target.fingerprint),
        version_then: target.version.clone(),
        version_now: installed.and_then(|found| found.version.clone()),
    }
}

/// Paths of the patch's operations that find nothing in its installed targets.
fn problems(
    format: &dyn PatchFormat,
    mods: &[Mod],
    file: &Path,
    targets: &[String],
) -> Vec<PatchProblem> {
    let folders = target_folders(mods, targets);
    if folders.is_empty() {
        return Vec::new();
    }
    let operations = fs::read_to_string(file)
        .map_err(|error| error.to_string())
        .and_then(|text| {
            format
                .read_operations(&text)
                .map_err(|error| error.to_string())
        });
    let paths =
        match operations.and_then(|ops| format.operation_paths(&ops).map_err(|e| e.to_string())) {
            Ok(paths) => paths,
            Err(message) => {
                return vec![PatchProblem {
                    path: file.display().to_string(),
                    check: PathCheck::Invalid(message),
                }];
            }
        };
    paths
        .into_iter()
        .map(|path| PatchProblem {
            check: format.check_path(&folders, &path),
            path,
        })
        .filter(|problem| !matches!(problem.check, PathCheck::Matches(_)))
        .collect()
}

fn state_of(targets: &[PatchTarget], problems: &[PatchProblem]) -> PatchState {
    if !targets.iter().any(|target| target.installed) {
        PatchState::MissingTargets
    } else if problems
        .iter()
        .any(|problem| matches!(problem.check, PathCheck::NoMatch | PathCheck::Invalid(_)))
    {
        PatchState::Broken
    } else if targets.iter().any(|target| target.changed) {
        PatchState::Review
    } else {
        PatchState::Ok
    }
}

/// The draft of a saved patch, to edit it.
pub fn read(state: &AppState, key: &str, id: &str) -> Result<PatchDraft, CommandError> {
    with_format(state, key, |format| {
        let context = context(state, key)?;
        let store: Store = read_json(&store_file(&state.config_dir, key));
        let record = store
            .patches
            .iter()
            .find(|record| record.id == id)
            .ok_or_else(|| CommandError::Unavailable(format!("patch {id}")))?;
        let folder = patch_folder(format, &context.paths, key)
            .ok_or_else(|| CommandError::Unavailable("patch folder".into()))?;
        let file = format.patch_file(&folder, id);
        let text = fs::read_to_string(&file)
            .map_err(|e| CommandError::File(format!("{}: {e}", file.display())))?;
        Ok(PatchDraft {
            id: Some(record.id.clone()),
            title: record.title.clone(),
            targets: record
                .targets
                .iter()
                .map(|target| target.mod_id.clone())
                .collect(),
            operations: format.read_operations(&text)?,
        })
    })
}

/// Writes the patch and the patch mod's metadata, and records the targets as they are now.
pub fn save(state: &AppState, key: &str, draft: PatchDraft) -> Result<SavedPatch, CommandError> {
    with_format(state, key, |format| {
        let context = context(state, key)?;
        save_in(format, &state.config_dir, key, &context, draft)
    })
}

/// [`save`] for the instance `key` of `base`, against the mods in `context`.
pub(crate) fn save_in(
    format: &dyn PatchFormat,
    base: &Path,
    key: &str,
    context: &Context,
    draft: PatchDraft,
) -> Result<SavedPatch, CommandError> {
    let targets = installed_targets(&context.mods, &draft.targets)?;
    let folder = patch_folder(format, &context.paths, key)
        .ok_or_else(|| CommandError::Unavailable("patch folder".into()))?;
    let path = store_file(base, key);
    let mut store: Store = read_json(&path);
    let id = draft
        .id
        .clone()
        .unwrap_or_else(|| unique_id(&store, &draft.title));
    let created = !folder.exists();
    write_patch_file(format, &folder, &id, &draft, &targets)?;
    let record = PatchRecord {
        id: id.clone(),
        title: title_or_id(&draft.title, &id),
        targets: targets
            .iter()
            .map(|found| target_record(format, found))
            .collect(),
    };
    store.patches.retain(|existing| existing.id != id);
    store.patches.push(record.clone());
    write_mod_meta(format, &folder, key, &store, context.version.as_deref())?;
    write_json(&path, &store)?;
    Ok(SavedPatch {
        patch: describe(format, context, Some(&folder), &record),
        patch_mod_id: format.patch_mod_id(slug(key)),
        created,
    })
}

fn installed_targets<'m>(mods: &'m [Mod], ids: &[String]) -> Result<Vec<&'m Mod>, CommandError> {
    if ids.is_empty() {
        return Err(CommandError::Unavailable(
            "a patch needs at least one target mod".into(),
        ));
    }
    ids.iter()
        .map(|id| find(mods, id).ok_or_else(|| CommandError::UnknownMod(id.clone())))
        .collect()
}

fn write_patch_file(
    format: &dyn PatchFormat,
    folder: &Path,
    id: &str,
    draft: &PatchDraft,
    targets: &[&Mod],
) -> Result<(), CommandError> {
    let source = PatchSource {
        id: id.to_string(),
        targets: targets.iter().map(|found| found.id.id.clone()).collect(),
        operations: draft.operations.clone(),
    };
    let names: Vec<String> = targets.iter().map(|found| found.name.clone()).collect();
    let text = format.render_patch(&source, &names)?;
    let file = format.patch_file(folder, id);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| CommandError::File(format!("{}: {e}", parent.display())))?;
    }
    fs::write(&file, text).map_err(|e| CommandError::File(format!("{}: {e}", file.display())))
}

fn target_record(format: &dyn PatchFormat, found: &Mod) -> TargetRecord {
    TargetRecord {
        mod_id: found.id.id.clone(),
        name: found.name.clone(),
        version: found.version.clone(),
        fingerprint: format.fingerprint(&found.path),
    }
}

/// The patch mod loads after every mod any of its patches targets.
fn write_mod_meta(
    format: &dyn PatchFormat,
    folder: &Path,
    key: &str,
    store: &Store,
    version: Option<&str>,
) -> Result<(), CommandError> {
    let mut targets: Vec<String> = Vec::new();
    for target in store.patches.iter().flat_map(|patch| &patch.targets) {
        if !targets.contains(&target.mod_id) {
            targets.push(target.mod_id.clone());
        }
    }
    let meta = PatchModMeta {
        id: format.patch_mod_id(slug(key)),
        name: format!("Oxisort patches ({})", slug(key)),
        targets,
        versions: version.map(major_minor).into_iter().collect(),
    };
    Ok(format.write_patch_mod(folder, &meta)?)
}

/// `1.6.4633 rev1261` → `1.6`, the form games list supported versions in.
fn major_minor(version: &str) -> String {
    version.split('.').take(2).collect::<Vec<_>>().join(".")
}

fn title_or_id(title: &str, id: &str) -> String {
    if title.trim().is_empty() {
        id.to_string()
    } else {
        title.trim().to_string()
    }
}

/// A file-safe id from the title, unique among the instance's patches.
fn unique_id(store: &Store, title: &str) -> String {
    let base: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if base.is_empty() {
        "patch".to_string()
    } else {
        base
    };
    let taken = |id: &str| store.patches.iter().any(|patch| patch.id == id);
    (1..)
        .map(|n| {
            if n == 1 {
                base.clone()
            } else {
                format!("{base}-{n}")
            }
        })
        .find(|id| !taken(id))
        .unwrap_or(base)
}

/// Removes the patch's file and record, and rewrites the patch mod's metadata.
pub fn delete(state: &AppState, key: &str, id: &str) -> Result<(), CommandError> {
    with_format(state, key, |format| {
        let context = context(state, key)?;
        let folder = patch_folder(format, &context.paths, key)
            .ok_or_else(|| CommandError::Unavailable("patch folder".into()))?;
        let path = store_file(&state.config_dir, key);
        let mut store: Store = read_json(&path);
        store.patches.retain(|patch| patch.id != id);
        let file = format.patch_file(&folder, id);
        if file.exists() {
            fs::remove_file(&file)
                .map_err(|e| CommandError::File(format!("{}: {e}", file.display())))?;
        }
        write_mod_meta(format, &folder, key, &store, context.version.as_deref())?;
        write_json(&path, &store)
    })
}

/// Accepts the targets as they are now, after the user checked the patch still fits.
pub fn mark_reviewed(state: &AppState, key: &str, id: &str) -> Result<(), CommandError> {
    with_format(state, key, |format| {
        let context = context(state, key)?;
        let path = store_file(&state.config_dir, key);
        let mut store: Store = read_json(&path);
        let record = store
            .patches
            .iter_mut()
            .find(|record| record.id == id)
            .ok_or_else(|| CommandError::Unavailable(format!("patch {id}")))?;
        for target in &mut record.targets {
            if let Some(found) = find(&context.mods, &target.mod_id) {
                *target = target_record(format, found);
            }
        }
        write_json(&path, &store)
    })
}

/// The definitions of an installed mod, to choose what to patch.
pub fn defs(state: &AppState, key: &str, mod_id: &str) -> Result<Vec<DefEntry>, CommandError> {
    with_format(state, key, |format| {
        let folder = mod_folder(state, key, mod_id)?;
        Ok(format.list_defs(&folder))
    })
}

/// One definition's XML as its mod wrote it.
pub fn def(
    state: &AppState,
    key: &str,
    mod_id: &str,
    kind: &str,
    name: &str,
) -> Result<String, CommandError> {
    with_format(state, key, |format| {
        let folder = mod_folder(state, key, mod_id)?;
        format
            .read_def(&folder, kind, name)
            .ok_or_else(|| CommandError::Unavailable(format!("{kind} {name}")))
    })
}

/// How a path fares against the definitions of the target mods.
pub fn check(
    state: &AppState,
    key: &str,
    path: &str,
    targets: &[String],
) -> Result<PathCheck, CommandError> {
    with_format(state, key, |format| {
        let context = context(state, key)?;
        Ok(format.check_path(&target_folders(&context.mods, targets), path))
    })
}

fn mod_folder(state: &AppState, key: &str, mod_id: &str) -> Result<PathBuf, CommandError> {
    state
        .with_game(key, |game| game.mod_folder(mod_id))?
        .ok_or_else(|| CommandError::UnknownMod(mod_id.into()))
}
