//! RimWorld's patch format: a local mod whose `Patches/*.xml` hold
//! `PatchOperation`s, each file guarded by `PatchOperationFindMod` so it does
//! nothing when the patched mods aren't active.

mod defs;
mod xpath;

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{
    AdapterError, DefEntry, GamePaths, PatchFormat, PatchModMeta, PatchSource, PathCheck,
};

const START: &str = "<!-- oxisort:operations -->";
const END: &str = "<!-- /oxisort:operations -->";

pub struct RimWorldPatches;

impl PatchFormat for RimWorldPatches {
    fn patch_root(&self, paths: &GamePaths) -> Option<PathBuf> {
        paths
            .mod_roots
            .iter()
            .find(|root| root.label == "local")
            .map(|root| root.path.clone())
    }

    fn patch_mod_id(&self, slug: &str) -> String {
        let clean: String = slug.chars().filter(char::is_ascii_alphanumeric).collect();
        format!(
            "oxisort.patches.{}",
            if clean.is_empty() { "default" } else { &clean }
        )
    }

    fn write_patch_mod(&self, folder: &Path, meta: &PatchModMeta) -> Result<(), AdapterError> {
        let about = folder.join("About");
        fs::create_dir_all(&about).map_err(|error| io(&about, &error))?;
        let path = about.join("About.xml");
        fs::write(&path, about_xml(meta)).map_err(|error| io(&path, &error))
    }

    fn patch_file(&self, folder: &Path, id: &str) -> PathBuf {
        folder.join("Patches").join(format!("{id}.xml"))
    }

    fn render_patch(
        &self,
        source: &PatchSource,
        target_names: &[String],
    ) -> Result<String, AdapterError> {
        operation_list(&source.operations)?;
        Ok(patch_xml(source, target_names))
    }

    fn read_operations(&self, text: &str) -> Result<String, AdapterError> {
        let start = text.find(START).map(|at| at + START.len());
        let end = text.find(END);
        match (start, end) {
            (Some(start), Some(end)) if start <= end => Ok(dedent(&text[start..end])),
            _ => Err(malformed("the patch wasn't written by Oxisort")),
        }
    }

    fn operation_paths(&self, operations: &str) -> Result<Vec<String>, AdapterError> {
        let wrapped = format!("<operations>{operations}</operations>");
        let doc =
            roxmltree::Document::parse(&wrapped).map_err(|error| malformed(&error.to_string()))?;
        Ok(doc
            .descendants()
            .filter(|node| node.has_tag_name("xpath"))
            .filter_map(|node| node.text())
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
            .collect())
    }

    fn list_defs(&self, mod_folder: &Path) -> Vec<DefEntry> {
        defs::list(mod_folder)
    }

    fn read_def(&self, mod_folder: &Path, kind: &str, name: &str) -> Option<String> {
        defs::read(mod_folder, kind, name)
    }

    fn check_path(&self, mod_folders: &[PathBuf], path: &str) -> PathCheck {
        defs::check(mod_folders, path)
    }

    fn fingerprint(&self, mod_folder: &Path) -> String {
        defs::fingerprint(mod_folder)
    }
}

fn about_xml(meta: &PatchModMeta) -> String {
    let list = |items: &[String]| -> String {
        items
            .iter()
            .map(|item| format!("    <li>{}</li>\n", escape(item)))
            .collect()
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<ModMetaData>\n  <name>{name}</name>\n  \
         <author>Oxisort</author>\n  <packageId>{id}</packageId>\n  <description>Patches made with \
         Oxisort. Edit them from Oxisort: changes made here by hand can be replaced.</description>\n  \
         <supportedVersions>\n{versions}  </supportedVersions>\n  <loadAfter>\n{targets}  \
         </loadAfter>\n</ModMetaData>\n",
        name = escape(&meta.name),
        id = escape(&meta.id),
        versions = list(&meta.versions),
        targets = list(&meta.targets),
    )
}

fn patch_xml(source: &PatchSource, target_names: &[String]) -> String {
    let mods: String = target_names
        .iter()
        .map(|name| format!("      <li>{}</li>\n", escape(name)))
        .collect();
    let operations = indent(source.operations.trim(), "        ");
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Oxisort patch {id} for {targets}. \
         Edit it from Oxisort. -->\n<Patch>\n  <Operation Class=\"PatchOperationFindMod\">\n    \
         <mods>\n{mods}    </mods>\n    <match Class=\"PatchOperationSequence\">\n      \
         <operations>\n{START}\n{operations}\n{END}\n      </operations>\n    </match>\n  \
         </Operation>\n</Patch>\n",
        id = source.id,
        targets = source.targets.join(", ").replace("--", "- -"),
    )
}

/// Checks that `operations` is a list of `<li Class="PatchOperation…">` items.
fn operation_list(operations: &str) -> Result<(), AdapterError> {
    let wrapped = format!("<operations>{operations}</operations>");
    let doc =
        roxmltree::Document::parse(&wrapped).map_err(|error| malformed(&error.to_string()))?;
    let items: Vec<_> = doc
        .root_element()
        .children()
        .filter(|node| node.is_element())
        .collect();
    if items.is_empty() {
        return Err(malformed("the patch has no operations"));
    }
    match items.iter().find(|item| !is_operation(item)) {
        Some(item) => Err(malformed(&format!(
            "<{}> is not an <li Class=\"PatchOperation…\"> operation",
            item.tag_name().name()
        ))),
        None => Ok(()),
    }
}

fn is_operation(node: &roxmltree::Node) -> bool {
    node.has_tag_name("li")
        && node
            .attribute("Class")
            .is_some_and(|class| class.starts_with("PatchOperation"))
}

fn indent(text: &str, prefix: &str) -> String {
    text.lines()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                format!("{prefix}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Removes the indentation common to every line, so text reads as it was written.
fn dedent(text: &str) -> String {
    let lines: Vec<&str> = text.trim_matches('\n').lines().collect();
    let common = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|line| line.get(common..).unwrap_or("").trim_end())
        .collect::<Vec<_>>()
        .join("\n")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn io(path: &Path, error: &std::io::Error) -> AdapterError {
    AdapterError::Io {
        path: path.to_path_buf(),
        message: error.to_string(),
    }
}

fn malformed(message: &str) -> AdapterError {
    AdapterError::Malformed {
        path: PathBuf::from("patch"),
        message: message.to_string(),
    }
}

#[cfg(test)]
#[path = "patches_tests.rs"]
mod tests;
