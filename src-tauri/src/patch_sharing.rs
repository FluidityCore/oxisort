//! A shared list can carry the instance's mod patches. They go into the
//! shared document as plain operations over mods named like the list names
//! them, and are installed in the importing instance's own patch mod: a patch
//! whose targets aren't all installed is installed for those that are, and
//! one with none is left out. Both are reported, so the user knows.

use std::fs;
use std::path::Path;

use oxisort_core::{GameAdapter, PatchFormat};
use serde::{Deserialize, Serialize};

use crate::error::CommandError;
use crate::mod_patches::{self, Context, PatchDraft, Store};
use crate::settings::read_json;
use crate::state::AppState;

/// A patch as it travels in a shared list.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SharedPatch {
    pub title: String,
    pub targets: Vec<SharedTarget>,
    pub operations: String,
}

/// A mod a shared patch targets, named by its id in the list.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SharedTarget {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

/// A patch of an import, with the target mods the instance lacks.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ImportedPatch {
    pub title: String,
    pub missing: Vec<String>,
}

/// What importing a list's patches did.
#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
pub struct PatchImport {
    pub installed: Vec<ImportedPatch>,
    /// Not installed: none of their targets is installed, or they are invalid.
    pub skipped: Vec<ImportedPatch>,
    /// Patches the instance already had.
    pub unchanged: u32,
    /// The instance's patch mod, when it now holds patches from the list.
    pub patch_mod_id: Option<String>,
}

/// What a list shares of an instance's patches.
#[derive(Debug, Default)]
pub struct Exported {
    pub patches: Vec<SharedPatch>,
    /// The instance's patch mod, which the receiver makes its own: it is left
    /// out of the shared mods.
    pub patch_mod_id: Option<String>,
}

/// The patches of the instance `key`, or nothing when its game has no patch format.
pub fn export(state: &AppState, key: &str) -> Result<Exported, CommandError> {
    let adapter = state.adapter(key)?;
    let Some(format) = adapter.patches() else {
        return Ok(Exported::default());
    };
    let context = mod_patches::context(state, key)?;
    let folder = mod_patches::patch_folder(format, &context.paths, key);
    let store: Store = read_json(&mod_patches::store_file(&state.config_dir, key));
    let patches = store
        .patches
        .iter()
        .filter_map(|record| {
            let file = format.patch_file(folder.as_deref()?, &record.id);
            let operations = format
                .read_operations(&fs::read_to_string(file).ok()?)
                .ok()?;
            let ids: Vec<String> = record.targets.iter().map(|t| t.mod_id.clone()).collect();
            let named = adapter.mod_list_ids(&ids, &context.mods);
            Some(SharedPatch {
                title: record.title.clone(),
                targets: named
                    .into_iter()
                    .zip(&record.targets)
                    .map(|(id, target)| SharedTarget {
                        id,
                        name: target.name.clone(),
                    })
                    .collect(),
                operations,
            })
        })
        .collect();
    Ok(Exported {
        patches,
        patch_mod_id: Some(format.patch_mod_id(mod_patches::slug(key))),
    })
}

/// Installs `patches` in the patch mod of the loaded instance `key`.
pub fn install_loaded(
    state: &AppState,
    key: &str,
    patches: &[SharedPatch],
) -> Result<PatchImport, CommandError> {
    let adapter = state.adapter(key)?;
    let context = mod_patches::context(state, key)?;
    Ok(install(
        adapter.as_ref(),
        &state.config_dir,
        key,
        &context,
        patches,
    ))
}

/// Installs `patches` in the patch mod of the instance `key` of `base`,
/// against the mods in `context`. Targets are ids as the adapter canonicalises them.
pub fn install(
    adapter: &dyn GameAdapter,
    base: &Path,
    key: &str,
    context: &Context,
    patches: &[SharedPatch],
) -> PatchImport {
    let mut report = PatchImport::default();
    let Some(format) = adapter.patches() else {
        return report;
    };
    for patch in patches {
        install_one(format, base, key, context, patch, &mut report);
    }
    if !report.installed.is_empty() || report.unchanged > 0 {
        report.patch_mod_id = Some(format.patch_mod_id(mod_patches::slug(key)));
    }
    report
}

fn install_one(
    format: &dyn PatchFormat,
    base: &Path,
    key: &str,
    context: &Context,
    patch: &SharedPatch,
    report: &mut PatchImport,
) {
    let (present, absent): (Vec<_>, Vec<_>) = patch
        .targets
        .iter()
        .partition(|target| mod_patches::find(&context.mods, &target.id).is_some());
    let missing: Vec<String> = absent.iter().map(|target| label(target)).collect();
    let title = patch.title.trim().to_string();
    if present.is_empty() {
        return report.skipped.push(ImportedPatch { title, missing });
    }
    if already_installed(format, base, key, context, patch) {
        return report.unchanged += 1;
    }
    let draft = PatchDraft {
        id: None,
        title: patch.title.clone(),
        targets: present.iter().map(|target| target.id.clone()).collect(),
        operations: patch.operations.clone(),
    };
    match mod_patches::save_in(format, base, key, context, draft) {
        Ok(_) => report.installed.push(ImportedPatch { title, missing }),
        Err(_) => report.skipped.push(ImportedPatch {
            title,
            missing: Vec::new(),
        }),
    }
}

fn label(target: &SharedTarget) -> String {
    if target.name.trim().is_empty() {
        target.id.clone()
    } else {
        target.name.clone()
    }
}

/// The instance has a patch with this title and these operations, so
/// importing the same list twice doesn't pile up copies.
fn already_installed(
    format: &dyn PatchFormat,
    base: &Path,
    key: &str,
    context: &Context,
    patch: &SharedPatch,
) -> bool {
    let Some(folder) = mod_patches::patch_folder(format, &context.paths, key) else {
        return false;
    };
    let store: Store = read_json(&mod_patches::store_file(base, key));
    store
        .patches
        .iter()
        .filter(|record| record.title == patch.title.trim())
        .filter_map(|record| fs::read_to_string(format.patch_file(&folder, &record.id)).ok())
        .filter_map(|text| format.read_operations(&text).ok())
        .any(|operations| operations.trim() == patch.operations.trim())
}
