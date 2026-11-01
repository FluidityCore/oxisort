//! Scans RimWorld mod roots in parallel. A broken mod becomes a
//! [`ScanIssue`] instead of stopping the scan.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{
    Dependency, GamePaths, Mod, ModId, ModRoot, ScanIssue, ScanIssueKind, ScanReport, summarize,
};
use rayon::prelude::*;
use serde_json::json;

use crate::about::{About, parse_about};
use crate::assemblies::has_code;
use crate::game_id;
use crate::modsconfig::EXPANSION_PREFIX;
use crate::{mod_ids, modsconfig, official};

pub fn scan(paths: &GamePaths, game_version: Option<&str>) -> ScanReport {
    let (dirs, mut issues) = collect_mod_dirs(&paths.mod_roots);
    let results: Vec<Result<Mod, ScanIssue>> = dirs
        .par_iter()
        .map(|(dir, source)| scan_mod(dir, source, game_version))
        .collect();

    let mut mods = Vec::with_capacity(results.len());
    for result in results {
        match result {
            Ok(found) => mods.push(found),
            Err(issue) => issues.push(issue),
        }
    }
    mod_ids::annotate(&mut mods);
    if let Ok(Some(ids)) = modsconfig::read_entries(paths) {
        mod_ids::prioritize(&mut mods, &ids);
    }
    ScanReport {
        official: official::content(&mods),
        mods,
        issues,
    }
}

/// Every subfolder of every existing root, paired with the root's label.
/// Missing roots (e.g. no local `Mods` folder) are skipped silently.
fn collect_mod_dirs(roots: &[ModRoot]) -> (Vec<(PathBuf, &str)>, Vec<ScanIssue>) {
    let mut dirs = Vec::new();
    let mut issues = Vec::new();
    for root in roots.iter().filter(|root| root.path.is_dir()) {
        match fs::read_dir(&root.path) {
            Ok(entries) => {
                let mut found: Vec<PathBuf> = entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.is_dir() && !is_scenario(path))
                    .collect();
                found.sort();
                dirs.extend(found.into_iter().map(|dir| (dir, root.label.as_str())));
            }
            Err(error) => issues.push(issue(&root.path, error.to_string())),
        }
    }
    (dirs, issues)
}

/// A Workshop scenario: a `.rsc` file and no `About/About.xml`. It isn't a
/// mod, so it is neither scanned nor reported as unreadable.
/// Adapted from RimSort app/models/metadata/metadata_factory.py (GPL-3.0).
fn is_scenario(dir: &Path) -> bool {
    find_about(dir).is_none()
        && fs::read_dir(dir).is_ok_and(|entries| {
            entries.flatten().any(|entry| {
                let path = entry.path();
                path.is_file()
                    && path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("rsc"))
            })
        })
}

fn scan_mod(dir: &Path, source: &str, game_version: Option<&str>) -> Result<Mod, ScanIssue> {
    let about_path = find_about(dir).ok_or_else(|| missing_manifest(dir))?;
    let xml = fs::read_to_string(&about_path).map_err(|e| issue(&about_path, e.to_string()))?;
    let about = parse_about(&xml, game_version).map_err(|e| issue(&about_path, e.to_string()))?;
    Ok(to_mod(about, dir, source))
}

fn to_mod(about: About, dir: &Path, source: &str) -> Mod {
    let extra = json!({
        "package_id": about.package_id,
        "workshop_id": workshop_id(dir, source),
        // C# mods ship assemblies; the rest is XML only.
        "has_code": has_code(dir),
        // Official content that isn't the base game: Royalty, Ideology…
        "expansion": about.package_id.to_lowercase().starts_with(EXPANSION_PREFIX),
    });
    Mod {
        id: ModId::new(game_id(), about.package_id.to_lowercase()),
        name: about.name.unwrap_or_else(|| folder_name(dir)),
        version: about.version,
        summary: about.description.as_deref().and_then(summarize),
        description: about.description,
        url: about.url,
        preview: find_preview(dir),
        authors: about.authors,
        path: dir.to_path_buf(),
        source: source.into(),
        supported_versions: about.supported_versions,
        requires: about
            .requires
            .into_iter()
            .map(Dependency::required)
            .collect(),
        alternatives: about.alternatives,
        load_after: about.load_after,
        load_before: about.load_before,
        incompatible_with: about.incompatible_with,
        extra,
    }
}

/// `About/About.xml`, falling back to a case-insensitive match for mods
/// shipped with odd casing (matters on Linux).
fn find_about(dir: &Path) -> Option<PathBuf> {
    find_in_about(dir, "About.xml")
}

/// `About/Preview.png`, matched like [`find_about`].
fn find_preview(dir: &Path) -> Option<PathBuf> {
    find_in_about(dir, "Preview.png")
}

fn find_in_about(dir: &Path, file: &str) -> Option<PathBuf> {
    let exact = dir.join("About").join(file);
    if exact.is_file() {
        return Some(exact);
    }
    let about_dir = entry_ignoring_case(dir, "about")?;
    entry_ignoring_case(&about_dir, file).filter(|path| path.is_file())
}

fn entry_ignoring_case(dir: &Path, name: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|entry| entry.file_name().eq_ignore_ascii_case(name))
        .map(|entry| entry.path())
}

/// From `About/PublishedFileId.txt`, or the folder name for Workshop mods.
fn workshop_id(dir: &Path, source: &str) -> Option<String> {
    let from_file = fs::read_to_string(dir.join("About").join("PublishedFileId.txt"))
        .ok()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty());
    from_file.or_else(|| (source == "workshop").then(|| folder_name(dir)))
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
        message: "missing About/About.xml".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    fn root_of(tmp: &TempDir) -> GamePaths {
        GamePaths {
            game_dir: tmp.path().to_path_buf(),
            mod_roots: vec![ModRoot {
                label: "workshop".into(),
                path: tmp.path().join("workshop"),
            }],
            config_dir: None,
        }
    }

    #[test]
    fn workshop_scenario_with_only_an_rsc_is_ignored() {
        let tmp = TempDir::new("scanner-scenario");
        tmp.write("workshop/111/Scenario.rsc", "<savedScenario/>");
        tmp.write("workshop/222/Upper.RSC", "<savedScenario/>");
        tmp.write("workshop/333/readme.txt", "no manifest, no scenario");

        let report = scan(&root_of(&tmp), None);
        assert!(report.mods.is_empty());
        let reported: Vec<String> = report.issues.iter().map(|i| folder_name(&i.path)).collect();
        assert_eq!(reported, ["333"]);
    }

    #[test]
    fn a_mod_with_an_rsc_and_an_about_is_still_scanned() {
        let tmp = TempDir::new("scanner-mod-with-rsc");
        tmp.write(
            "workshop/444/About/About.xml",
            "<ModMetaData><packageId>a.b</packageId><name>M</name></ModMetaData>",
        );
        tmp.write("workshop/444/Scenario.rsc", "<savedScenario/>");

        let report = scan(&root_of(&tmp), None);
        assert_eq!(report.mods.len(), 1);
        assert!(report.issues.is_empty());
    }
}
