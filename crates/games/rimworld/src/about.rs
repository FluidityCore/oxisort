//! Parses RimWorld's `About/About.xml`.
//!
//! `*ByVersion` handling and `alternativePackageIds` adapted from RimSort
//! app/models/metadata/metadata_factory.py (GPL-3.0). `descriptionsByVersion`
//! is adapted from RimSort app/views/mod_info_panel.py (GPL-3.0), except that
//! a matching version wins over `<description>` here, as in the game. Rich
//! text tags in the description are handled after RimSort
//! app/views/description_widget.py (GPL-3.0), which converts them to HTML where
//! Oxisort drops them.

use std::collections::HashMap;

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
    /// Plain text: Unity rich text tags are removed, line breaks kept.
    pub description: Option<String>,
    pub url: Option<String>,
    pub supported_versions: Vec<String>,
    pub requires: Vec<String>,
    /// Required id -> ids that satisfy that requirement too.
    pub alternatives: HashMap<String, Vec<String>>,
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
/// `*ByVersion` entry replaces the base value, as the game does.
pub fn parse_about(xml: &str, game_version: Option<&str>) -> Result<About, AboutError> {
    let doc = Document::parse(xml.trim_start_matches('\u{feff}'))?;
    let root = doc.root_element();
    let root_name = root.tag_name().name();
    if !root_name.eq_ignore_ascii_case("ModMetaData") {
        return Err(AboutError::WrongRoot(root_name.into()));
    }
    let package_id = text(root, "packageId").ok_or(AboutError::MissingPackageId)?;
    let relation = |key: &str| lowercase(li_texts(versioned(root, key, game_version)));
    let (requires, alternatives) = dependencies(versioned(root, "modDependencies", game_version));
    Ok(About {
        package_id,
        name: text(root, "name"),
        authors: authors(root),
        version: text(root, "modVersion"),
        description: description(root, game_version),
        url: text(root, "url"),
        supported_versions: li_texts(child(root, "supportedVersions")),
        requires,
        alternatives,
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
    by_version_entry(root, &format!("{key}ByVersion"), game_version).or_else(|| child(root, key))
}

/// The entry of `<tag>` (a `*ByVersion` element) that matches `game_version`.
fn by_version_entry<'a, 'i>(
    root: Node<'a, 'i>,
    tag: &str,
    game_version: Option<&str>,
) -> Option<Node<'a, 'i>> {
    let version = game_version?;
    child(root, tag)?
        .children()
        .filter(Node::is_element)
        .find(|entry| version_matches(entry.tag_name().name(), version))
}

/// The `descriptionsByVersion` entry for `game_version` when it has text,
/// else `<description>`.
fn description(root: Node, game_version: Option<&str>) -> Option<String> {
    by_version_entry(root, "descriptionsByVersion", game_version)
        .and_then(description_text)
        .or_else(|| child(root, "description").and_then(description_text))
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

/// `<modDependencies><li><packageId>…</packageId>` with an optional
/// `<alternativePackageIds><li>…</li></alternativePackageIds></li></modDependencies>`.
/// Returns the required ids and, for those that list any, their alternatives.
fn dependencies(node: Option<Node>) -> (Vec<String>, HashMap<String, Vec<String>>) {
    let mut requires = Vec::new();
    let mut alternatives = HashMap::new();
    for li in list_items(node) {
        let Some(id) = text(li, "packageId").map(|id| id.to_lowercase()) else {
            continue;
        };
        let alts = lowercase(li_texts(child(li, "alternativePackageIds")));
        if !alts.is_empty() {
            alternatives.insert(id.clone(), alts);
        }
        requires.push(id);
    }
    (requires, alternatives)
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

/// All the text under `<description>`, tags included when they are written
/// as child elements instead of escaped text, with the rich text tags removed.
fn description_text(node: Node) -> Option<String> {
    let raw: String = node
        .descendants()
        .filter(Node::is_text)
        .filter_map(|n| n.text())
        .collect();
    let plain = strip_rich_text(&raw);
    let plain = plain.trim();
    (!plain.is_empty()).then(|| plain.to_string())
}

/// Tags Unity's rich text supports and mod authors use in descriptions.
const RICH_TEXT_TAGS: [&str; 6] = ["b", "i", "color", "size", "material", "quad"];

/// Removes `<b>`, `<i>`, `<color=…>`, `<size=…>` and their closing tags, keeping
/// the text between them. Any other `<` is kept as written.
fn strip_rich_text(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        plain.push_str(&rest[..start]);
        let after = &rest[start..];
        match after
            .find('>')
            .filter(|&end| is_rich_text_tag(&after[1..end]))
        {
            Some(end) => rest = &after[end + 1..],
            None => {
                plain.push('<');
                rest = &after[1..];
            }
        }
    }
    plain.push_str(rest);
    plain
}

/// `inner` is what sits between `<` and `>`: `b`, `/b`, `color=#fff`…
fn is_rich_text_tag(inner: &str) -> bool {
    let name = inner.trim_start_matches('/');
    let name = name.split('=').next().unwrap_or_default().trim();
    RICH_TEXT_TAGS
        .iter()
        .any(|tag| name.eq_ignore_ascii_case(tag))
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
    fn reads_alternative_package_ids_of_each_dependency() {
        let xml = r#"<ModMetaData><packageId>test.mod.a</packageId>
            <modDependencies>
              <li><packageId>Test.Base</packageId>
                <alternativePackageIds><li>Test.Base.Dev</li><li MayRequire="x">test.base.fork</li></alternativePackageIds>
              </li>
              <li><packageId>test.plain</packageId></li>
            </modDependencies>
            <modDependenciesByVersion><v1.7>
              <li><packageId>test.only17</packageId>
                <alternativePackageIds><li>test.alt17</li></alternativePackageIds>
              </li>
            </v1.7></modDependenciesByVersion>
        </ModMetaData>"#;
        let base = parse_about(xml, Some("1.6")).expect("valid");
        assert_eq!(base.requires, ["test.base", "test.plain"]);
        assert_eq!(base.alternatives.len(), 1);
        assert_eq!(
            base.alternatives["test.base"],
            ["test.base.dev", "test.base.fork"]
        );
        let on_17 = parse_about(xml, Some("1.7")).expect("valid");
        assert_eq!(on_17.requires, ["test.only17"]);
        assert_eq!(on_17.alternatives["test.only17"], ["test.alt17"]);
    }

    #[test]
    fn descriptions_by_version_win_over_the_base_description() {
        let xml = r#"<ModMetaData><packageId>a.b</packageId>
            <description>Base</description>
            <descriptionsByVersion>
              <v1.6>Old &lt;b&gt;text&lt;/b&gt;</v1.6>
              <v1.7>New text</v1.7>
              <v1.8 />
            </descriptionsByVersion>
        </ModMetaData>"#;
        let description = |version| parse_about(xml, version).expect("valid").description;
        assert_eq!(
            description(Some("1.7.4985 rev1269")).as_deref(),
            Some("New text")
        );
        assert_eq!(description(Some("1.6")).as_deref(), Some("Old text"));
        assert_eq!(description(Some("1.8")).as_deref(), Some("Base"));
        assert_eq!(description(Some("1.5")).as_deref(), Some("Base"));
        assert_eq!(description(None).as_deref(), Some("Base"));
    }

    #[test]
    fn descriptions_by_version_work_without_a_base_description() {
        let xml = "<ModMetaData><packageId>a.b</packageId><descriptionsByVersion><v1.7>Only</v1.7></descriptionsByVersion></ModMetaData>";
        assert_eq!(
            parse_about(xml, Some("1.7"))
                .expect("valid")
                .description
                .as_deref(),
            Some("Only")
        );
        assert_eq!(
            parse_about(xml, Some("1.6")).expect("valid").description,
            None
        );
    }

    #[test]
    fn reads_description_and_url_without_rich_text_tags() {
        let xml = concat!(
            "<ModMetaData><packageId>a.b</packageId>",
            "<url> https://example.test/a </url>",
            "<description>&lt;b&gt;Bold&lt;/b&gt; and &lt;color=#ff0000&gt;red&lt;/color&gt;\n",
            "&lt;size=20&gt;big&lt;/size&gt; &lt;i&gt;it&lt;/i&gt; 1 &lt; 2</description>",
            "</ModMetaData>"
        );
        let about = parse_about(xml, None).expect("valid");
        assert_eq!(about.url.as_deref(), Some("https://example.test/a"));
        assert_eq!(
            about.description.as_deref(),
            Some("Bold and red\nbig it 1 < 2")
        );
    }

    #[test]
    fn description_keeps_text_of_child_elements_and_cdata() {
        let xml = concat!(
            "<ModMetaData><packageId>a.b</packageId>",
            "<description>Hello <b>world</b><![CDATA[<i>!</i>]]></description></ModMetaData>"
        );
        let about = parse_about(xml, None).expect("valid");
        assert_eq!(about.description.as_deref(), Some("Hello world!"));
    }

    #[test]
    fn missing_or_blank_description_and_url_are_none() {
        let xml = "<ModMetaData><packageId>a.b</packageId><description> <b></b> </description></ModMetaData>";
        let about = parse_about(xml, None).expect("valid");
        assert_eq!(about.description, None);
        assert_eq!(about.url, None);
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
