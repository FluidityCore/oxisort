//! Scans Bannerlord module roots in parallel. A broken module becomes a
//! [`ScanIssue`] instead of stopping the scan; multiplayer-only modules are
//! left out, since Oxisort manages the singleplayer list.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{GamePaths, Mod, ModId, OfficialContent, ScanIssue, ScanReport};
use rayon::prelude::*;
use serde_json::json;

use oxisort_adapter_kit::scan::{
    entry_ignoring_case, failed as issue, folder_name, missing_manifest, mod_dirs,
};

use crate::game_id;
use crate::paths::LOCAL_SOURCE;
use crate::submodule::{SubModule, parse_submodule};

/// The official module every singleplayer game needs.
const BASE_MODULE: &str = "Native";

pub fn scan(paths: &GamePaths) -> ScanReport {
    let (dirs, mut issues) = mod_dirs(&paths.mod_roots, |_| true);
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

/// The `SubModule.xml` of the module in `dir`, whatever the case of its name.
pub(crate) fn submodule_xml(dir: &Path) -> Option<PathBuf> {
    Some(dir.join("SubModule.xml"))
        .filter(|path| path.is_file())
        .or_else(|| entry_ignoring_case(dir, "SubModule.xml").filter(|path| path.is_file()))
}

/// The module in `dir`, or `None` if it is multiplayer-only or a Workshop
/// item with no `SubModule.xml`: one that only holds a mod's logs or saves.
fn scan_module(dir: &Path, source: &str) -> Result<Option<Mod>, ScanIssue> {
    let Some(path) = submodule_xml(dir) else {
        return match source {
            "workshop" => Ok(None),
            _ => Err(missing_manifest(dir, "missing SubModule.xml")),
        };
    };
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

    #[test]
    fn a_workshop_item_without_a_module_is_skipped() {
        let tmp = TempDir::new("log-only-item");
        let game = tmp.path().join("steamapps/common/Game");
        let content = tmp.path().join("steamapps/workshop/content/261550");
        // Items that only hold a mod's logs (seen: ExceptionSentry, crashdoctor).
        tmp.write("steamapps/workshop/content/261550/111/crashdoctor.log", "");
        tmp.write("steamapps/workshop/content/261550/222/Log/test.log", "");
        tmp.write(
            "steamapps/workshop/content/261550/333/SubModule.xml",
            "<Mod",
        );
        tmp.write("steamapps/common/Game/Modules/Leftover/readme.txt", "");
        let report = scan(&paths_for_game(game.clone(), None));
        assert!(report.mods.is_empty());
        let mut issues: Vec<_> = report
            .issues
            .iter()
            .map(|found| (found.path.clone(), found.kind))
            .collect();
        issues.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            issues,
            [
                (
                    game.join("Modules/Leftover"),
                    oxisort_core::ScanIssueKind::MissingManifest
                ),
                // A broken SubModule.xml still makes the item a module.
                (
                    content.join("333/SubModule.xml"),
                    oxisort_core::ScanIssueKind::Failed
                ),
            ]
        );
    }
}
