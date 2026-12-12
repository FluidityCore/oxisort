//! Scans Project Zomboid mod roots in parallel. A broken mod becomes a
//! [`ScanIssue`] instead of stopping the scan.
//!
//! `~/Zomboid/mods/<folder>` holds one mod per folder. A Workshop item
//! (`workshop/content/108600/<item>`) holds one or more under `mods/`, and
//! so does each of the user's own uploads under `Contents/mods/`.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{Dependency, GamePaths, Mod, ModId, ModRoot, ScanIssue, ScanReport, summarize};
use rayon::prelude::*;
use serde_json::json;

use oxisort_adapter_kit::scan::{failed as issue, folder_name, missing_manifest};

use crate::game_id;
use crate::layout::{self, Layout, MOD_INFO};
use crate::modinfo::{ModInfo, parse_mod_info};
use crate::paths::LOCAL_SOURCE;
use crate::paths::{WORKSHOP_SOURCE, game_version};
use crate::{versions, zombie_buddy};

/// A mod folder to scan, with its root's label and Workshop item id.
struct Candidate<'a> {
    dir: PathBuf,
    source: &'a str,
    workshop_id: Option<String>,
}

pub fn scan(paths: &GamePaths) -> ScanReport {
    let version = paths.config_dir.as_deref().and_then(game_version);
    let (in_roots, mut issues) = collect_candidates(&paths.mod_roots);
    let uploads = paths.config_dir.as_deref().map(own_uploads);
    let candidates: Vec<Candidate> = uploads.into_iter().flatten().chain(in_roots).collect();
    let results: Vec<Result<Mod, ScanIssue>> = candidates
        .par_iter()
        .map(|candidate| scan_mod(candidate, version.as_deref()))
        .collect();

    let mut mods = Vec::with_capacity(results.len());
    for result in results {
        match result {
            Ok(found) => mods.push(found),
            Err(issue) => issues.push(issue),
        }
    }
    ScanReport {
        mods,
        issues,
        official: Vec::new(),
    }
}

fn collect_candidates(roots: &[ModRoot]) -> (Vec<Candidate<'_>>, Vec<ScanIssue>) {
    let mut candidates = Vec::new();
    let mut issues = Vec::new();
    for root in roots.iter().filter(|root| root.path.is_dir()) {
        let source = root.label.as_str();
        let dirs = match subfolders(&root.path) {
            Ok(dirs) => dirs,
            Err(issue) => {
                issues.push(issue);
                continue;
            }
        };
        for dir in dirs {
            if source == WORKSHOP_SOURCE {
                workshop_item(dir, source, &mut candidates, &mut issues);
            } else {
                candidates.push(Candidate {
                    dir,
                    source,
                    workshop_id: None,
                });
            }
        }
    }
    (candidates, issues)
}

/// The upload the game creates in `<user folder>/Workshop` as an example.
const MOD_TEMPLATE: &str = "ModTemplate";

/// The user's own Workshop uploads, `<user folder>/Workshop/<item>/Contents/mods/<folder>`,
/// as local mods. The game looks there before subscribed items and `mods/`
/// (`ZomboidFileSystem.getAllModFolders`, order `workshop,steam,mods`), so
/// they come first and are the copy used when an id is also subscribed. An
/// item without `Contents/mods` holds nothing yet, as for the game, and the
/// game's own `ModTemplate` is a template, not a mod.
fn own_uploads(user_dir: &Path) -> Vec<Candidate<'static>> {
    let items = subfolders(&user_dir.join("Workshop")).unwrap_or_default();
    items
        .iter()
        .filter(|item| !item.ends_with(MOD_TEMPLATE))
        .filter_map(|item| subfolders(&item.join("Contents").join("mods")).ok())
        .flatten()
        .map(|dir| Candidate {
            dir,
            source: LOCAL_SOURCE,
            workshop_id: None,
        })
        .collect()
}

/// Adds every mod of a Workshop item; an item without mods is an issue.
fn workshop_item<'a>(
    item: PathBuf,
    source: &'a str,
    candidates: &mut Vec<Candidate<'a>>,
    issues: &mut Vec<ScanIssue>,
) {
    let workshop_id = folder_name(&item);
    match subfolders(&item.join("mods")) {
        Ok(dirs) if !dirs.is_empty() => {
            candidates.extend(dirs.into_iter().map(|dir| Candidate {
                dir,
                source,
                workshop_id: Some(workshop_id.clone()),
            }));
        }
        _ => issues.push(missing_manifest(&item, "Workshop item without mods/")),
    }
}

/// Sorted subfolders of `dir`.
fn subfolders(dir: &Path) -> Result<Vec<PathBuf>, ScanIssue> {
    let entries = fs::read_dir(dir).map_err(|e| issue(dir, e.to_string()))?;
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    Ok(dirs)
}

fn scan_mod(candidate: &Candidate, game_version: Option<&str>) -> Result<Mod, ScanIssue> {
    let dir = &candidate.dir;
    let layout = layout::resolve(dir, game_version)
        .ok_or_else(|| missing_manifest(dir, "missing mod.info"))?;
    let path = layout.manifest_dir.join(MOD_INFO);
    let text = fs::read_to_string(&path).map_err(|e| issue(&path, e.to_string()))?;
    let info = parse_mod_info(&text).map_err(|e| issue(&path, e.to_string()))?;
    Ok(to_mod(info, candidate, layout))
}

/// The `poster` file of the mod in `dir`. Like `mod.info`, it is looked for
/// in the version folder in use, then in `common/`, so a poster named in
/// `common/mod.info` may sit in `42/`. Build 41 keeps it next to `mod.info`.
fn poster_file(dir: &Path, layout: &Layout, poster: &str) -> Option<PathBuf> {
    let folders = match &layout.version_dir {
        Some(version) => vec![dir.join(version), dir.join("common")],
        None => vec![layout.manifest_dir.clone()],
    };
    folders
        .into_iter()
        .map(|folder| folder.join(poster))
        .find(|path| path.is_file())
}

fn to_mod(info: ModInfo, candidate: &Candidate, layout: Layout) -> Mod {
    let preview = info
        .poster
        .as_deref()
        .and_then(|poster| poster_file(&candidate.dir, &layout, poster));
    let java_jar = info
        .java_jar_file
        .as_deref()
        .map(|file| zombie_buddy::jar_in_mod(&candidate.dir, &layout, file));
    let extra = json!({
        "workshop_id": candidate.workshop_id,
        "version_dir": layout.version_dir,
        "builds": layout.builds,
        "maps": layout::maps(&candidate.dir, &layout),
        "version_min": info.version_min,
        "version_max": info.version_max,
        "java_jar": java_jar,
    });
    let summary = info.description.as_deref().and_then(summarize);
    Mod {
        id: ModId::new(game_id(), info.id.clone()),
        name: info.name.unwrap_or(info.id),
        version: info.mod_version,
        description: info.description,
        summary,
        url: info.url,
        preview,
        authors: info.author.into_iter().collect(),
        path: candidate.dir.clone(),
        source: candidate.source.into(),
        supported_versions: versions::supported_majors(&layout.builds),
        requires: info.require.into_iter().map(Dependency::required).collect(),
        alternatives: Default::default(),
        load_after: info.load_after,
        load_before: info.load_before,
        incompatible_with: info.incompatible,
        extra,
    }
}
