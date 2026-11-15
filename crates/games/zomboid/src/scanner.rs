//! Scans Project Zomboid mod roots in parallel. A broken mod becomes a
//! [`ScanIssue`] instead of stopping the scan.
//!
//! `~/Zomboid/mods/<folder>` holds one mod per folder. A Workshop item
//! (`workshop/content/108600/<item>`) holds one or more under `mods/`.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{
    Dependency, GamePaths, Mod, ModId, ModRoot, ScanIssue, ScanIssueKind, ScanReport, summarize,
};
use rayon::prelude::*;
use serde_json::json;

use crate::game_id;
use crate::layout::{self, Layout, MOD_INFO};
use crate::modinfo::{ModInfo, parse_mod_info};
use crate::paths::{WORKSHOP_SOURCE, game_version};
use crate::versions;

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
    let extra = json!({
        "workshop_id": candidate.workshop_id,
        "version_dir": layout.version_dir,
        "builds": layout.builds,
        "maps": layout::maps(&candidate.dir, &layout),
        "version_min": info.version_min,
        "version_max": info.version_max,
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

fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn issue(path: &Path, message: String) -> ScanIssue {
    ScanIssue {
        path: path.to_path_buf(),
        kind: ScanIssueKind::Failed,
        message,
    }
}

fn missing_manifest(dir: &Path, message: &str) -> ScanIssue {
    ScanIssue {
        path: dir.to_path_buf(),
        kind: ScanIssueKind::MissingManifest,
        message: message.into(),
    }
}
