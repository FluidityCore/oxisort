//! Scans Bannerlord module roots in parallel. A broken module becomes a
//! [`ScanIssue`] instead of stopping the scan; multiplayer-only modules are
//! left out, since Oxisort manages the singleplayer list.

use std::fs;
use std::path::Path;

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

/// Source of the official modules. They share the `Modules` root with local
/// ones, but like other games' official content they are never deleted and a
/// cleared list keeps them.
const OFFICIAL_SOURCE: &str = "official";

/// Official modules that are paid DLC. `SubModule.xml` doesn't tell them
/// apart: `NavalDLC` is `OfficialOptional`, like the free `BirthAndDeath`.
const EXPANSIONS: [&str; 1] = ["NavalDLC"];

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

/// The module in `dir`, or `None` if it is multiplayer-only.
fn scan_module(dir: &Path, source: &str) -> Result<Option<Mod>, ScanIssue> {
    let exact = dir.join("SubModule.xml");
    let path = Some(exact)
        .filter(|path| path.is_file())
        .or_else(|| entry_ignoring_case(dir, "SubModule.xml").filter(|path| path.is_file()))
        .ok_or_else(|| missing_manifest(dir, "missing SubModule.xml"))?;
    let xml = fs::read_to_string(&path).map_err(|e| issue(&path, e.to_string()))?;
    let module = parse_submodule(&xml).map_err(|e| issue(&path, e.to_string()))?;
    Ok((!module.multiplayer_only).then(|| to_mod(module, dir, source)))
}

fn to_mod(module: SubModule, dir: &Path, source: &str) -> Mod {
    // Only the game's own Modules folder ships official modules.
    let official = module.official && source == LOCAL_SOURCE;
    let extra = json!({
        "official": official,
        "expansion": official && EXPANSIONS.contains(&module.id.as_str()),
        "workshop_id": (source == "workshop").then(|| folder_name(dir)),
        "has_code": module.has_code,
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
        source: if official { OFFICIAL_SOURCE } else { source }.into(),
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
        assert_eq!(report.mods[0].source, "workshop");
        assert_eq!(report.mods[0].extra["official"], false);
        assert!(!report.official[0].installed);
    }

    #[test]
    fn official_modules_have_their_own_source_and_naval_dlc_is_an_expansion() {
        let tmp = TempDir::new("official-source");
        for (id, kind) in [
            ("Native", "Official"),
            ("BirthAndDeath", "OfficialOptional"),
            ("NavalDLC", "OfficialOptional"),
            ("test.mine", "Community"),
        ] {
            tmp.write(
                &format!("Modules/{id}/SubModule.xml"),
                &format!(r#"<Module><Id value="{id}"/><ModuleType value="{kind}"/></Module>"#),
            );
        }
        let report = scan(&paths_for_game(tmp.path().into(), None));
        let mut found: Vec<(&str, &str, bool)> = report
            .mods
            .iter()
            .map(|m| {
                (
                    m.id.id.as_str(),
                    m.source.as_str(),
                    m.extra["expansion"] == true,
                )
            })
            .collect();
        found.sort();
        assert_eq!(
            found,
            [
                ("BirthAndDeath", "official", false),
                ("Native", "official", false),
                ("NavalDLC", "official", true),
                ("test.mine", "local", false),
            ]
        );
    }

    #[test]
    fn a_module_with_a_dll_is_a_code_mod() {
        let tmp = TempDir::new("has-code");
        tmp.write(
            "Modules/Code/SubModule.xml",
            r#"<Module><Id value="test.code"/><SubModules><SubModule>
            <DLLName value="Test.dll"/></SubModule></SubModules></Module>"#,
        );
        tmp.write(
            "Modules/Data/SubModule.xml",
            r#"<Module><Id value="test.data"/><SubModules/></Module>"#,
        );
        let report = scan(&paths_for_game(tmp.path().into(), None));
        let has_code = |id: &str| {
            let found = report.mods.iter().find(|m| m.id.id == id).expect(id);
            found.extra["has_code"].clone()
        };
        assert_eq!(has_code("test.code"), true);
        assert_eq!(has_code("test.data"), false);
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
