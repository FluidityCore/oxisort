//! Parses RimWorld's `About/About.xml`.
//!
//! `*ByVersion` handling adapted from RimSort
//! app/models/metadata/metadata_factory.py (GPL-3.0)

use roxmltree::{Document, Node};

use crate::paths::major_minor;

/// The fields of `About.xml` that Oxisort uses. Relation ids are lowercase,
/// because RimWorld compares packageIds case-insensitively.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct About {
    /// As written in the file; lowercase it to compare.
    pub package_id: String,
    pub name: Option<String>,
    pub authors: Vec<String>,
    pub version: Option<String>,
    pub supported_versions: Vec<String>,
    pub requires: Vec<String>,
    pub load_after: Vec<String>,
    pub load_before: Vec<String>,
    pub incompatible_with: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum AboutError {
    #[error("invalid XML: {0}")]
    Xml(#[from] roxmltree::Error),
    #[error("root element is <{0}>, expected <ModMetaData>")]
    WrongRoot(String),
    #[error("missing <packageId>")]
    MissingPackageId,
}

/// Parses `About.xml`. With `game_version` (e.g. `1.7`), a matching
/// `*ByVersion` entry replaces the base list, as the game does.
pub fn parse_about(xml: &str, game_version: Option<&str>) -> Result<About, AboutError> {
    let doc = Document::parse(xml.trim_start_matches('\u{feff}'))?;
    let root = doc.root_element();
    let root_name = root.tag_name().name();
    if !root_name.eq_ignore_ascii_case("ModMetaData") {
        return Err(AboutError::WrongRoot(root_name.into()));
    }
    let package_id = text(root, "packageId").ok_or(AboutError::MissingPackageId)?;
    let relation = |key: &str| lowercase(li_texts(versioned(root, key, game_version)));
    Ok(About {
        package_id,
        name: text(root, "name"),
        authors: authors(root),
        version: text(root, "modVersion"),
        supported_versions: li_texts(child(root, "supportedVersions")),
        requires: dependency_ids(versioned(root, "modDependencies", game_version)),
        load_after: [relation("loadAfter"), relation("forceLoadAfter")].concat(),
        load_before: [relation("loadBefore"), relation("forceLoadBefore")].concat(),
        incompatible_with: relation("incompatibleWith"),
    })
}

/// The `<key>ByVersion` entry for `game_version` if present, else `<key>`.
fn versioned<'a, 'i>(
    root: Node<'a, 'i>,
    key: &str,
    game_version: Option<&str>,
) -> Option<Node<'a, 'i>> {
    let by_version = game_version.and_then(|version| {
        let entries = child(root, &format!("{key}ByVersion"))?;
        entries
            .children()
            .filter(Node::is_element)
            .find(|entry| version_matches(entry.tag_name().name(), version))
    });
    by_version.or_else(|| child(root, key))
}

/// Matches `v1.7`, `1.7` or `v1.7.<build>` against a game version.
fn version_matches(tag: &str, game_version: &str) -> bool {
    let Some(target) = major_minor(game_version) else {
        return false;
    };
    let tag = tag.to_ascii_lowercase();
    tag == format!("v{target}") || tag == target || tag.starts_with(&format!("v{target}."))
}

fn authors(root: Node) -> Vec<String> {
    match text(root, "author") {
        Some(author) => vec![author],
        None => li_texts(child(root, "authors")),
    }
}

/// `<modDependencies><li><packageId>…</packageId></li></modDependencies>`.
fn dependency_ids(node: Option<Node>) -> Vec<String> {
    let ids = list_items(node).filter_map(|li| text(li, "packageId"));
    lowercase(ids.collect())
}

fn li_texts(node: Option<Node>) -> Vec<String> {
    list_items(node).filter_map(trimmed_text).collect()
}

fn list_items<'a, 'i>(node: Option<Node<'a, 'i>>) -> impl Iterator<Item = Node<'a, 'i>> {
    node.into_iter()
        .flat_map(|n| n.children())
        .filter(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case("li"))
}

/// Tag names are matched case-insensitively to tolerate sloppy mods.
fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children()
        .find(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case(name))
}

fn text(node: Node, name: &str) -> Option<String> {
    child(node, name).and_then(trimmed_text)
}

fn trimmed_text(node: Node) -> Option<String> {
    let text = node.text()?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn lowercase(ids: Vec<String>) -> Vec<String> {
    ids.into_iter().map(|id| id.to_lowercase()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<ModMetaData>
  <name>Test Mod A</name>
  <packageId>Test.Mod.A</packageId>
  <authors><li>Alice</li><li>Bob</li></authors>
  <modVersion>1.2.3</modVersion>
  <supportedVersions><li>1.6</li><li>1.7</li></supportedVersions>
  <modDependencies>
    <li><packageId>Test.Mod.B</packageId><displayName>B</displayName></li>
  </modDependencies>
  <loadAfter><li>Test.Mod.B</li></loadAfter>
  <forceLoadAfter><li>test.mod.c</li></forceLoadAfter>
  <loadBefore><li>test.mod.d</li></loadBefore>
  <incompatibleWith><li>test.mod.e</li></incompatibleWith>
</ModMetaData>"#;

    #[test]
    fn parses_all_fields_with_lowercase_relations() {
        let about = parse_about(FULL, None).expect("valid About.xml");
        assert_eq!(about.package_id, "Test.Mod.A");
        assert_eq!(about.name.as_deref(), Some("Test Mod A"));
        assert_eq!(about.authors, ["Alice", "Bob"]);
        assert_eq!(about.version.as_deref(), Some("1.2.3"));
        assert_eq!(about.supported_versions, ["1.6", "1.7"]);
        assert_eq!(about.requires, ["test.mod.b"]);
        assert_eq!(about.load_after, ["test.mod.b", "test.mod.c"]);
        assert_eq!(about.load_before, ["test.mod.d"]);
        assert_eq!(about.incompatible_with, ["test.mod.e"]);
    }

    #[test]
    fn tolerates_bom_and_single_author() {
        let xml = "\u{feff}<ModMetaData><packageId>test.mod.a</packageId><author>Alice</author></ModMetaData>";
        let about = parse_about(xml, None).expect("BOM is skipped");
        assert_eq!(about.authors, ["Alice"]);
        assert_eq!(about.name, None);
    }

    #[test]
    fn by_version_entry_replaces_base_list() {
        let xml = r#"<ModMetaData><packageId>test.mod.a</packageId>
            <loadAfter><li>test.base</li></loadAfter>
            <loadAfterByVersion><v1.7><li>test.only17</li></v1.7></loadAfterByVersion>
        </ModMetaData>"#;
        let on_17 = parse_about(xml, Some("1.7.4985 rev1269")).expect("valid");
        let on_16 = parse_about(xml, Some("1.6")).expect("valid");
        assert_eq!(on_17.load_after, ["test.only17"]);
        assert_eq!(on_16.load_after, ["test.base"]);
    }

    #[test]
    fn empty_by_version_entry_means_no_relations() {
        let xml = r#"<ModMetaData><packageId>test.mod.a</packageId>
            <modDependencies><li><packageId>test.base</packageId></li></modDependencies>
            <modDependenciesByVersion><v1.7 /></modDependenciesByVersion>
        </ModMetaData>"#;
        let about = parse_about(xml, Some("1.7")).expect("valid");
        assert!(about.requires.is_empty());
    }

    #[test]
    fn rejects_broken_xml_wrong_root_and_missing_package_id() {
        assert!(matches!(
            parse_about("<ModMetaData>", None),
            Err(AboutError::Xml(_))
        ));
        assert!(matches!(
            parse_about("<Other><packageId>x</packageId></Other>", None),
            Err(AboutError::WrongRoot(_))
        ));
        assert!(matches!(
            parse_about("<ModMetaData><name>x</name></ModMetaData>", None),
            Err(AboutError::MissingPackageId)
        ));
    }
}
