//! Scans the official mods in `<game>/data` and the user's mods in
//! `<write data>/mods`, zipped or unpacked. A mod that can't be read is a
//! scan issue; the scan goes on.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_adapter_kit::scan::{failed, missing_manifest};
use oxisort_core::{
    Dependency, GamePaths, Mod, ModId, ModRoot, OfficialContent, ScanIssue, ScanReport,
};
use serde_json::json;

use crate::dependency::{DependencyKind, FactorioDependency, Operator};
use crate::info::{ModInfo, parse_info};
use crate::paths::OFFICIAL_SOURCE;
use crate::{archive, game_id};

/// The official mod every game needs.
pub(crate) const BASE: &str = "base";
/// The engine's own folder in `<game>/data`; not a mod.
const CORE: &str = "core";

pub fn scan(paths: &GamePaths) -> ScanReport {
    let mut report = ScanReport::default();
    for root in paths.mod_roots.iter().filter(|root| root.path.is_dir()) {
        scan_root(root, &mut report);
    }
    report.official = official_content(&report.mods);
    report
}

fn scan_root(root: &ModRoot, report: &mut ScanReport) {
    let official = root.label == OFFICIAL_SOURCE;
    let entries = match fs::read_dir(&root.path) {
        Ok(entries) => entries,
        Err(error) => return report.issues.push(failed(&root.path, error.to_string())),
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        match read_entry(&path, official) {
            Some(Ok(info)) => report.mods.push(to_mod(info, &path, &root.label, official)),
            Some(Err(issue)) => report.issues.push(issue),
            None => {}
        }
    }
}

/// The mod at `path`, or `None` for an entry that isn't one (other files,
/// and folders of `data` that aren't mods).
fn read_entry(path: &Path, official: bool) -> Option<Result<ModInfo, ScanIssue>> {
    let text = if path.is_dir() {
        if official && path.file_name().is_some_and(|name| name == CORE) {
            return None;
        }
        let info = path.join("info.json");
        if !info.is_file() {
            return (!official).then(|| Err(missing_manifest(path, "missing info.json")));
        }
        fs::read_to_string(&info).map_err(|e| failed(&info, e.to_string()))
    } else if !official && is_zip(path) {
        archive::read_info(path).map_err(|message| failed(path, message))
    } else {
        return None;
    };
    Some(text.and_then(|text| parse_info(&text).map_err(|e| failed(path, e.to_string()))))
}

fn is_zip(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
}

fn to_mod(info: ModInfo, path: &Path, source: &str, official: bool) -> Mod {
    let extra = json!({
        "official": official,
        "archive": path.is_file(),
        "unordered_requires": names_of(&info.dependencies, DependencyKind::Unordered),
        "version_checks": version_checks(&info.dependencies),
    });
    let thumbnail = path.join("thumbnail.png");
    Mod {
        id: ModId::new(game_id(), info.name.clone()),
        name: info.title.unwrap_or_else(|| info.name.clone()),
        version: Some(info.version),
        description: info.description,
        summary: None,
        url: info.homepage,
        preview: thumbnail.is_file().then_some(thumbnail),
        authors: info.author.into_iter().collect(),
        path: path.to_path_buf(),
        source: source.into(),
        supported_versions: info.factorio_version.into_iter().collect(),
        requires: requires(&info.dependencies),
        alternatives: Default::default(),
        load_after: Vec::new(),
        load_before: Vec::new(),
        incompatible_with: names_of(&info.dependencies, DependencyKind::Incompatible),
        extra,
    }
}

/// Dependencies that load first: required ones and both kinds of optional.
/// Core checks their `>=` constraints; [`version_checks`] keeps the rest.
fn requires(dependencies: &[FactorioDependency]) -> Vec<Dependency> {
    dependencies
        .iter()
        .filter_map(|dep| {
            let optional = match dep.kind {
                DependencyKind::Required => false,
                DependencyKind::Optional | DependencyKind::HiddenOptional => true,
                DependencyKind::Unordered | DependencyKind::Incompatible => return None,
            };
            let required_version = dep
                .constraint
                .as_ref()
                .filter(|c| c.operator == Operator::GreaterOrEqual)
                .map(|c| c.version.clone());
            Some(Dependency {
                id: dep.name.clone(),
                optional,
                required_version,
            })
        })
        .collect()
}

/// Constraints core doesn't check, as `name op version` entries.
fn version_checks(dependencies: &[FactorioDependency]) -> Vec<String> {
    dependencies
        .iter()
        .filter(|dep| dep.kind != DependencyKind::Incompatible)
        .filter_map(|dep| Some((dep, dep.constraint.as_ref()?)))
        .filter(|(dep, c)| {
            c.operator != Operator::GreaterOrEqual || dep.kind == DependencyKind::Unordered
        })
        .map(|(dep, c)| format!("{} {}", dep.name, c.display()))
        .collect()
}

fn names_of(dependencies: &[FactorioDependency], kind: DependencyKind) -> Vec<String> {
    dependencies
        .iter()
        .filter(|dep| dep.kind == kind)
        .map(|dep| dep.name.clone())
        .collect()
}

/// The installed official mods, plus `base` as missing when it isn't.
fn official_content(mods: &[Mod]) -> Vec<OfficialContent> {
    let mut content: Vec<OfficialContent> = mods
        .iter()
        .filter(|found| found.extra["official"] == true)
        .map(|found| OfficialContent {
            id: found.id.id.clone(),
            required: found.id.id == BASE,
            installed: true,
        })
        .collect();
    if !content.iter().any(|c| c.id == BASE) {
        content.push(OfficialContent {
            id: BASE.into(),
            required: true,
            installed: false,
        });
    }
    content
}
