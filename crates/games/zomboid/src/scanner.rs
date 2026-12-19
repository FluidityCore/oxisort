//! Scans Project Zomboid mod roots in parallel. A broken mod becomes a
//! [`ScanIssue`] instead of stopping the scan.
//!
//! `~/Zomboid/mods/<folder>` holds one mod per folder. A Workshop item
//! (`workshop/content/108600/<item>`) holds one or more under `mods/`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{Dependency, GamePaths, Mod, ModId, ModRoot, ScanIssue, ScanReport, summarize};
use rayon::prelude::*;
use serde_json::json;

use oxisort_adapter_kit::scan::{failed as issue, folder_name, missing_manifest};

use crate::game_id;
use crate::layout::{self, Layout, MOD_INFO};
use crate::modinfo::{ModInfo, parse_mod_info};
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
    let (candidates, mut issues) = collect_candidates(&paths.mod_roots);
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
    use_new_ids(&mut mods);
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

fn to_mod(info: ModInfo, candidate: &Candidate, layout: Layout) -> Mod {
    let preview = info
        .poster
        .as_ref()
        .map(|poster| layout.manifest_dir.join(poster))
        .filter(|path| path.is_file());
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
        "renamed_from": info.renamed_from,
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

/// Like the game (`ChooseGameInfo.getModDetails`, build 42.23), an old id a
/// mod declares with `renamedFromId` means that mod, unless an installed mod
/// still has that id. Replaces such ids in what each mod requires, is
/// incompatible with, or loads after or before.
fn use_new_ids(mods: &mut [Mod]) {
    let installed: HashSet<String> = mods.iter().map(|found| found.id.id.clone()).collect();
    let renames: HashMap<String, String> = mods
        .iter()
        .flat_map(|found| old_ids(found).map(move |old| (old, found.id.id.clone())))
        .filter(|(old, _)| !installed.contains(old))
        .collect();
    if renames.is_empty() {
        return;
    }
    for found in mods {
        let deps = found.requires.iter_mut().map(|dep| &mut dep.id);
        let others = [
            &mut found.load_after,
            &mut found.load_before,
            &mut found.incompatible_with,
        ];
        for id in deps.chain(others.into_iter().flatten()) {
            if let Some(new) = renames.get(id.as_str()) {
                id.clone_from(new);
            }
        }
    }
}

fn old_ids(found: &Mod) -> impl Iterator<Item = String> + '_ {
    let old = found.extra["renamed_from"].as_array().into_iter().flatten();
    old.filter_map(|id| id.as_str()).map(String::from)
}
