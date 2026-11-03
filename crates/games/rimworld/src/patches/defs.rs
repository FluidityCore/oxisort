//! A mod's definitions: the XML under its `Defs` folders (any version folder),
//! which patches target and paths are checked against.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use oxisort_core::{DefEntry, PathCheck};

use super::xpath::{Path as XPath, PathError};

/// Every `.xml` file under a `Defs` folder of the mod, sorted.
fn def_files(mod_folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect(mod_folder, false, &mut files, &["Defs"]);
    files.sort();
    files
}

/// Collects `.xml` files under folders named in `wanted`, at any depth.
fn collect(dir: &Path, inside: bool, files: &mut Vec<PathBuf>, wanted: &[&str]) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            let matches = wanted
                .iter()
                .any(|wanted| name.eq_ignore_ascii_case(wanted));
            collect(&path, inside || matches, files, wanted);
        } else if inside && is_xml(&path) {
            files.push(path);
        }
    }
}

fn is_xml(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("xml"))
}

/// The definitions the mod declares: each child of a `<Defs>` with a defName or a Name.
pub fn list(mod_folder: &Path) -> Vec<DefEntry> {
    let mut entries = Vec::new();
    for file in def_files(mod_folder) {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        let Ok(doc) = roxmltree::Document::parse(&text) else {
            continue;
        };
        let relative = file.strip_prefix(mod_folder).unwrap_or(&file).to_path_buf();
        for node in doc
            .root_element()
            .children()
            .filter(|node| node.is_element())
        {
            if let Some(name) = def_name(&node) {
                entries.push(DefEntry {
                    kind: node.tag_name().name().to_string(),
                    name,
                    file: relative.clone(),
                });
            }
        }
    }
    entries
}

fn def_name(node: &roxmltree::Node) -> Option<String> {
    node.children()
        .find(|child| child.has_tag_name("defName"))
        .and_then(|child| child.text())
        .or_else(|| node.attribute("Name"))
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
}

/// The XML of the `kind` definition named `name`, as written in its file.
pub fn read(mod_folder: &Path, kind: &str, name: &str) -> Option<String> {
    def_files(mod_folder).into_iter().find_map(|file| {
        let text = fs::read_to_string(&file).ok()?;
        let doc = roxmltree::Document::parse(&text).ok()?;
        let node = doc
            .root_element()
            .children()
            .find(|node| node.has_tag_name(kind) && def_name(node).as_deref() == Some(name))?;
        Some(text[node.range()].to_string())
    })
}

/// How many nodes `path` finds across the definitions of the mods.
pub fn check(mod_folders: &[PathBuf], path: &str) -> PathCheck {
    let parsed = match XPath::parse(path) {
        Ok(parsed) => parsed,
        Err(PathError::Invalid(message)) => return PathCheck::Invalid(message),
        Err(PathError::Unsupported(message)) => return PathCheck::Unsupported(message),
    };
    let total: usize = mod_folders
        .iter()
        .flat_map(|folder| def_files(folder))
        .filter_map(|file| fs::read_to_string(file).ok())
        .filter_map(|text| {
            let doc = roxmltree::Document::parse(&text).ok()?;
            Some(parsed.count(doc.root()))
        })
        .sum();
    match total {
        0 => PathCheck::NoMatch,
        n => PathCheck::Matches(u32::try_from(n).unwrap_or(u32::MAX)),
    }
}

/// Changes when the mod's About.xml, definitions or patches change (size or time).
pub fn fingerprint(mod_folder: &Path) -> String {
    let mut files = Vec::new();
    collect(mod_folder, false, &mut files, &["Defs", "Patches", "About"]);
    files.sort();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |bytes: &[u8]| {
        for byte in bytes {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for file in &files {
        let relative = file.strip_prefix(mod_folder).unwrap_or(file);
        add(relative.to_string_lossy().as_bytes());
        if let Ok(meta) = fs::metadata(file) {
            add(&meta.len().to_le_bytes());
            let modified = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
            add(&modified.map_or(0, |time| time.as_secs()).to_le_bytes());
        }
    }
    format!("{hash:016x}")
}
