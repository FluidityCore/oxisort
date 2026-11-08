//! Scans Bannerlord module roots in parallel. A broken module becomes a
//! [`ScanIssue`] instead of stopping the scan; multiplayer-only modules are
//! left out, since Oxisort manages the singleplayer list.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{
    GamePaths, Mod, ModId, ModRoot, OfficialContent, ScanIssue, ScanIssueKind, ScanReport,
};
use rayon::prelude::*;
use serde_json::json;

use crate::game_id;
use crate::paths::LOCAL_SOURCE;
use crate::submodule::{SubModule, parse_submodule};

/// The official module every singleplayer game needs.
const BASE_MODULE: &str = "Native";

pub fn scan(paths: &GamePaths) -> ScanReport {
    let (dirs, mut issues) = collect_mod_dirs(&paths.mod_roots);
    let results: Vec<Result<Option<Mod>, ScanIssue>> = dirs
        .par_iter()
        .map(|(dir, source)| scan_module(dir, source))
        .collect();

    let mut mods = Vec::with_capacity(results.len());
    for result in results {
        match result {
            Ok(Some(found)) => mods.push(found),
            Ok(None) => {}
            Err(issue) => issues.push(issue),
        }
    }
    ScanReport {
        official: official_content(&mods),
        mods,
        issues,
    }
}

/// The installed official modules, plus `Native` as missing when it isn't.
/// Only `Native` is required; the rest matter once the list activates them.
fn official_content(mods: &[Mod]) -> Vec<OfficialContent> {
    let mut content: Vec<OfficialContent> = mods
        .iter()
        .filter(|found| found.extra["official"] == true)
        .map(|found| OfficialContent {
            id: found.id.id.clone(),
            required: found.id.id == BASE_MODULE,
            installed: true,
        })
        .collect();
    if !content.iter().any(|c| c.id == BASE_MODULE) {
        content.push(OfficialContent {
            id: BASE_MODULE.into(),
            required: true,
            installed: false,
        });
    }
    content.sort_by(|a, b| a.id.cmp(&b.id));
    content.dedup_by(|a, b| a.id == b.id);
    content
}

/// Every subfolder of every existing root, paired with the root's label.
/// Missing roots (e.g. no Workshop folder) are skipped silently.
// ponytail: copy of RimWorld's collect_mod_dirs without its scenario filter; sharing it is #189.
fn collect_mod_dirs(roots: &[ModRoot]) -> (Vec<(PathBuf, &str)>, Vec<ScanIssue>) {
    let mut dirs = Vec::new();
    let mut issues = Vec::new();
    for root in roots.iter().filter(|root| root.path.is_dir()) {
        match fs::read_dir(&root.path) {
            Ok(entries) => {
                let mut found: Vec<PathBuf> = entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.is_dir())
                    .collect();
                found.sort();
                dirs.extend(found.into_iter().map(|dir| (dir, root.label.as_str())));
            }
            Err(error) => issues.push(issue(&root.path, error.to_string())),
        }
    }
    (dirs, issues)
}

/// The module in `dir`, or `None` if it is multiplayer-only.
fn scan_module(dir: &Path, source: &str) -> Result<Option<Mod>, ScanIssue> {
    let exact = dir.join("SubModule.xml");
    let path = Some(exact)
        .filter(|path| path.is_file())
        .or_else(|| entry_ignoring_case(dir, "SubModule.xml").filter(|path| path.is_file()))
        .ok_or_else(|| missing_manifest(dir))?;
    let xml = fs::read_to_string(&path).map_err(|e| issue(&path, e.to_string()))?;
    let module = parse_submodule(&xml).map_err(|e| issue(&path, e.to_string()))?;
    Ok((!module.multiplayer_only).then(|| to_mod(module, dir, source)))
}

fn to_mod(module: SubModule, dir: &Path, source: &str) -> Mod {
    let extra = json!({
        // Only the game's own Modules folder ships official modules.
        "official": module.official && source == LOCAL_SOURCE,
        "workshop_id": (source == "workshop").then(|| folder_name(dir)),
    });
    Mod {
        id: ModId::new(game_id(), module.id.clone()),
        name: module.name.unwrap_or(module.id),
        version: module.version,
        description: None,
        summary: None,
        url: module.url,
        preview: None,
        authors: Vec::new(),
        path: dir.to_path_buf(),
        source: source.into(),
        supported_versions: Vec::new(),
        requires: module.requires,
        alternatives: Default::default(),
        load_after: Vec::new(),
        load_before: module.load_before,
        incompatible_with: module.incompatible_with,
        extra,
    }
}

fn entry_ignoring_case(dir: &Path, name: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|entry| entry.file_name().eq_ignore_ascii_case(name))
        .map(|entry| entry.path())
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

fn missing_manifest(dir: &Path) -> ScanIssue {
    ScanIssue {
        path: dir.to_path_buf(),
        kind: ScanIssueKind::MissingManifest,
        message: "missing SubModule.xml".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths_for_game;
    use crate::test_support::TempDir;

    #[test]
    fn a_workshop_module_claiming_to_be_official_is_not() {
        let tmp = TempDir::new("fake-official");
        let game = tmp.path().join("steamapps/common/Game");
        tmp.write(
            "steamapps/workshop/content/261550/1/SubModule.xml",
            r#"<Module><Id value="Native"/><ModuleType value="Official"/></Module>"#,
        );
        let report = scan(&paths_for_game(game, None));
        assert_eq!(report.mods[0].extra["official"], false);
        assert!(!report.official[0].installed);
    }

    #[test]
    fn finds_submodule_xml_with_odd_case() {
        let tmp = TempDir::new("odd-case");
        tmp.write(
            "Modules/Odd/submodule.XML",
            r#"<Module><Id value="test.odd"/></Module>"#,
        );
        let report = scan(&paths_for_game(tmp.path().into(), None));
        assert_eq!(report.mods[0].id.id, "test.odd");
    }
}
