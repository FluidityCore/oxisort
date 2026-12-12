//! Parses a module's `SubModule.xml`.
//!
//! Relations come from the game's own tags (`DependedModules`,
//! `ModulesToLoadAfterThis`, `IncompatibleModules`) and from the community
//! `DependedModuleMetadatas` read by BLSE and the BUTR launcher.

use std::cmp::Ordering;

use oxisort_core::Dependency;
use roxmltree::{Document, Node};

use crate::version::compare_versions;

/// The fields of `SubModule.xml` that Oxisort uses. Ids keep their case: the
/// game compares them as written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubModule {
    pub id: String,
    pub name: Option<String>,
    /// As written, e.g. `v2.12.0`.
    pub version: Option<String>,
    /// Shipped by TaleWorlds (`ModuleType` `Official` or `OfficialOptional`).
    pub official: bool,
    /// Only for multiplayer, so not part of the singleplayer mod list.
    pub multiplayer_only: bool,
    /// Names a DLL to load (`SubModules/SubModule/DLLName`); without one the
    /// module is only data, e.g. `SandBoxCore`.
    pub has_code: bool,
    pub url: Option<String>,
    /// Modules that load before this one; core's `requires` means "loads
    /// first", and `optional` ones only matter when active.
    pub requires: Vec<Dependency>,
    pub load_before: Vec<String>,
    pub incompatible_with: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum SubModuleError {
    #[error("invalid XML: {0}")]
    Xml(#[from] roxmltree::Error),
    #[error("root element is <{0}>, expected <Module>")]
    WrongRoot(String),
    #[error("missing <Id>")]
    MissingId,
}

pub fn parse_submodule(xml: &str) -> Result<SubModule, SubModuleError> {
    let doc = Document::parse(xml.trim_start_matches('\u{feff}'))?;
    let root = doc.root_element();
    let root_name = root.tag_name().name();
    if !root_name.eq_ignore_ascii_case("Module") {
        return Err(SubModuleError::WrongRoot(root_name.into()));
    }
    let id = value(root, "Id").ok_or(SubModuleError::MissingId)?;
    let mut module = SubModule {
        id,
        name: value(root, "Name").map(|name| without_localization_key(&name)),
        version: value(root, "Version"),
        official: is_official(root),
        multiplayer_only: is_multiplayer_only(root),
        has_code: entries(root, "SubModules").any(|sub| value(sub, "DLLName").is_some()),
        url: value(root, "Url"),
        ..SubModule::default()
    };
    add_game_relations(&mut module, root);
    add_metadata_relations(&mut module, root);
    drop_contradicted_requirements(&mut module);
    Ok(module)
}

/// A module that loads after this one, or can't run with it, is never also
/// required, whatever order the tags come in: requiring it would make a false
/// cycle (libraries list `Native` as loading after them) or a module both
/// missing and incompatible.
fn drop_contradicted_requirements(module: &mut SubModule) {
    let SubModule {
        requires,
        load_before,
        incompatible_with,
        ..
    } = module;
    requires.retain(|d| !load_before.contains(&d.id) && !incompatible_with.contains(&d.id));
}

/// `{=Xy12AbCd}Calradia Expanded` → `Calradia Expanded`: the game's
/// localization key isn't part of the name.
fn without_localization_key(name: &str) -> String {
    name.strip_prefix("{=")
        .and_then(|rest| rest.split_once('}'))
        .map_or(name, |(_, text)| text)
        .trim()
        .to_string()
}

/// `DependedModules` load before this module (`Optional` and
/// `DependentVersion` carried over); `ModulesToLoadAfterThis` load after it.
fn add_game_relations(module: &mut SubModule, root: Node) {
    for entry in entries(root, "DependedModules") {
        if let Some(id) = attr(entry, "Id") {
            let optional = is_true(attr(entry, "Optional"));
            add_requirement(module, id, optional, attr(entry, "DependentVersion"));
        }
    }
    for id in entries(root, "ModulesToLoadAfterThis").filter_map(|e| attr(e, "Id")) {
        push_unique(&mut module.load_before, id);
    }
    for id in entries(root, "IncompatibleModules").filter_map(|e| attr(e, "Id")) {
        push_unique(&mut module.incompatible_with, id);
    }
}

/// `DependedModuleMetadatas` entries: `incompatible`, or a module that loads
/// before (`LoadBeforeThis`, the default) or after (`LoadAfterThis`) this one.
/// A `LoadAfterThis` entry only sets the order, even when not `optional`.
fn add_metadata_relations(module: &mut SubModule, root: Node) {
    for entry in entries(root, "DependedModuleMetadatas") {
        let Some(id) = attr(entry, "id") else {
            continue;
        };
        if is_true(attr(entry, "incompatible")) {
            push_unique(&mut module.incompatible_with, id);
        } else if attr(entry, "order").is_some_and(|o| o.eq_ignore_ascii_case("LoadAfterThis")) {
            push_unique(&mut module.load_before, id);
        } else {
            let optional = is_true(attr(entry, "optional"));
            add_requirement(module, id, optional, attr(entry, "version"));
        }
    }
}

/// Adds `id` to `requires`, or merges it with an earlier mention: required
/// if either says so, keeping the stricter minimum version (the first one
/// when they can't be compared).
fn add_requirement(module: &mut SubModule, id: &str, optional: bool, version: Option<&str>) {
    let version = version.filter(|v| !v.is_empty()).map(str::to_string);
    match module.requires.iter_mut().find(|d| d.id == id) {
        Some(existing) => {
            existing.optional &= optional;
            let stricter = match (&existing.required_version, &version) {
                (None, _) => true,
                (Some(old), Some(new)) => compare_versions(new, old) == Some(Ordering::Greater),
                (Some(_), None) => false,
            };
            if stricter {
                existing.required_version = version;
            }
        }
        None => module.requires.push(Dependency {
            id: id.to_string(),
            optional,
            required_version: version,
        }),
    }
}

/// `ModuleType` since game 1.8; older modules use `<Official value="true"/>`.
fn is_official(root: Node) -> bool {
    match value(root, "ModuleType") {
        Some(kind) => kind.to_ascii_lowercase().starts_with("official"),
        None => is_true(value(root, "Official").as_deref()),
    }
}

/// `ModuleCategory` since game 1.8 (anything but `Singleplayer…`, e.g.
/// `Multiplayer` or a server category, stays out); older modules use the
/// `SingleplayerModule` / `MultiplayerModule` flags.
fn is_multiplayer_only(root: Node) -> bool {
    match value(root, "ModuleCategory") {
        Some(category) => !category.to_ascii_lowercase().starts_with("singleplayer"),
        None => {
            is_true(value(root, "MultiplayerModule").as_deref())
                && !is_true(value(root, "SingleplayerModule").as_deref())
        }
    }
}

/// The element children of `<key>`, e.g. each `<DependedModule>`.
fn entries<'a, 'i>(root: Node<'a, 'i>, key: &str) -> impl Iterator<Item = Node<'a, 'i>> {
    child(root, key)
        .into_iter()
        .flat_map(|list| list.children().filter(Node::is_element))
}

fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children()
        .find(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case(name))
}

/// `<key value="..."/>`, trimmed; empty counts as missing.
fn value(root: Node, key: &str) -> Option<String> {
    child(root, key)
        .and_then(|node| attr(node, "value"))
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

/// An attribute by name, ignoring case (`Optional` and `optional` both occur).
fn attr<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|a| a.name().eq_ignore_ascii_case(name))
        .map(|a| a.value().trim())
}

fn is_true(text: Option<&str>) -> bool {
    text.is_some_and(|t| t.eq_ignore_ascii_case("true"))
}

fn push_unique(list: &mut Vec<String>, id: &str) {
    if !list.iter().any(|existing| existing == id) {
        list.push(id.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMUNITY: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Module>
  <Id value="test.mod.a" />
  <Name value="Test Mod A" />
  <Version value="v1.2.0" />
  <ModuleType value="Community"/>
  <ModuleCategory value="Singleplayer" />
  <Url value="https://example.com/a" />
  <DependedModules>
    <DependedModule Id="test.lib" DependentVersion="v2.0.0" />
    <DependedModule Id="test.extra" Optional="true" />
  </DependedModules>
  <ModulesToLoadAfterThis>
    <Module Id="test.mod.b" />
  </ModulesToLoadAfterThis>
  <IncompatibleModules>
    <Module Id="test.rival" />
  </IncompatibleModules>
  <DependedModuleMetadatas>
    <DependedModuleMetadata id="test.lib" order="LoadBeforeThis" version="v2.1.0" />
    <DependedModuleMetadata id="test.extra" order="LoadBeforeThis" />
    <DependedModuleMetadata id="test.optional" order="LoadBeforeThis" optional="true" />
    <DependedModuleMetadata id="Native" order="LoadAfterThis" version="v1.0.0.*" />
    <DependedModuleMetadata id="test.old" incompatible="true" />
  </DependedModuleMetadatas>
</Module>"#;

    fn dependency(id: &str, optional: bool, version: Option<&str>) -> Dependency {
        Dependency {
            id: id.into(),
            optional,
            required_version: version.map(str::to_string),
        }
    }

    #[test]
    fn reads_fields() {
        let module = parse_submodule(COMMUNITY).expect("valid SubModule.xml");
        assert_eq!(module.id, "test.mod.a");
        assert_eq!(module.name.as_deref(), Some("Test Mod A"));
        assert_eq!(module.version.as_deref(), Some("v1.2.0"));
        assert_eq!(module.url.as_deref(), Some("https://example.com/a"));
        assert!(!module.official);
        assert!(!module.multiplayer_only);
    }

    #[test]
    fn merges_game_and_metadata_relations() {
        let module = parse_submodule(COMMUNITY).expect("valid SubModule.xml");
        assert_eq!(
            module.requires,
            [
                dependency("test.lib", false, Some("v2.1.0")),
                dependency("test.extra", false, None),
                dependency("test.optional", true, None),
            ]
        );
        assert_eq!(module.load_before, ["test.mod.b", "Native"]);
        assert_eq!(module.incompatible_with, ["test.rival", "test.old"]);
    }

    #[test]
    fn a_module_loading_after_this_one_is_never_required() {
        // ButterLib names Native in both places; requiring it would be a cycle.
        let module = parse_submodule(
            r#"<Module><Id value="Bannerlord.ButterLib"/>
            <DependedModules><DependedModule Id="Native"/></DependedModules>
            <DependedModuleMetadatas>
              <DependedModuleMetadata id="Native" order="LoadAfterThis"/>
            </DependedModuleMetadatas></Module>"#,
        )
        .expect("valid");
        assert!(module.requires.is_empty());
        assert_eq!(module.load_before, ["Native"]);
    }

    #[test]
    fn contradictions_resolve_the_same_in_any_order() {
        let module = parse_submodule(
            r#"<Module><Id value="test.mod"/>
            <DependedModules><DependedModule Id="test.rival"/></DependedModules>
            <DependedModuleMetadatas>
              <DependedModuleMetadata id="test.lib" order="LoadAfterThis"/>
              <DependedModuleMetadata id="test.lib" order="LoadBeforeThis"/>
              <DependedModuleMetadata id="test.rival" incompatible="true"/>
            </DependedModuleMetadatas></Module>"#,
        )
        .expect("valid");
        assert!(module.requires.is_empty());
        assert_eq!(module.load_before, ["test.lib"]);
        assert_eq!(module.incompatible_with, ["test.rival"]);
    }

    #[test]
    fn names_drop_the_localization_key() {
        let module = parse_submodule(
            r#"<Module><Id value="x"/><Name value="{=Xy12AbCd}Calradia Expanded"/></Module>"#,
        )
        .expect("valid");
        assert_eq!(module.name.as_deref(), Some("Calradia Expanded"));
        assert_eq!(
            without_localization_key("Plain {=not} key"),
            "Plain {=not} key"
        );
    }

    #[test]
    fn official_and_multiplayer_from_new_and_old_tags() {
        let official = parse_submodule(
            "\u{feff}<Module><Id value=\"Native\"/><ModuleType value=\"Official\"/></Module>",
        )
        .expect("valid");
        assert!(official.official);

        let optional_dlc = parse_submodule(
            r#"<Module><Id value="NavalDLC"/><ModuleType value="OfficialOptional"/></Module>"#,
        )
        .expect("valid");
        assert!(optional_dlc.official);

        let old = parse_submodule(
            r#"<Module><Id value="test.old"/><Official value="false"/>
            <SingleplayerModule value="false"/><MultiplayerModule value="true"/></Module>"#,
        )
        .expect("valid");
        assert!(!old.official);
        assert!(old.multiplayer_only);

        let multiplayer = parse_submodule(
            r#"<Module><Id value="Multiplayer"/><ModuleCategory value="Multiplayer"/></Module>"#,
        )
        .expect("valid");
        assert!(multiplayer.multiplayer_only);

        let server = parse_submodule(
            r#"<Module><Id value="DedicatedCustomServerHelper"/><ModuleCategory value="Server"/></Module>"#,
        )
        .expect("valid");
        assert!(server.multiplayer_only);
    }

    #[test]
    fn a_module_naming_a_dll_has_code() {
        let has_code = |sub_modules: &str| {
            parse_submodule(&format!(r#"<Module><Id value="x"/>{sub_modules}</Module>"#))
                .expect("valid")
                .has_code
        };
        assert!(has_code(
            r#"<SubModules><SubModule><Name value="Main"/><DLLName value="Test.dll"/>
            <SubModuleClassType value="Test.Main"/></SubModule></SubModules>"#
        ));
        assert!(!has_code("<SubModules />"));
        assert!(!has_code(
            r#"<SubModules><SubModule><DLLName value=""/></SubModule></SubModules>"#
        ));
        assert!(!has_code(""));
    }

    #[test]
    fn rejects_broken_files() {
        assert!(matches!(
            parse_submodule("<Module><Id value=\"x\"></Module>"),
            Err(SubModuleError::Xml(_))
        ));
        assert!(matches!(
            parse_submodule("<ModMetaData/>"),
            Err(SubModuleError::WrongRoot(_))
        ));
        assert!(matches!(
            parse_submodule("<Module><Id value=\"\"/></Module>"),
            Err(SubModuleError::MissingId)
        ));
    }
}
