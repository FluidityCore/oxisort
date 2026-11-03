use super::*;
use crate::test_support::TempDir;

const OPERATIONS: &str = r#"<li Class="PatchOperationReplace">
  <xpath>Defs/ThingDef[defName="Gun_Revolver"]/statBases/MarketValue</xpath>
  <value><MarketValue>300</MarketValue></value>
</li>"#;

const DEFS: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Defs>
  <ThingDef Name="BaseGun" Abstract="True" />
  <ThingDef ParentName="BaseGun">
    <defName>Gun_Revolver</defName>
    <statBases><MarketValue>270</MarketValue></statBases>
  </ThingDef>
</Defs>"#;

fn source(operations: &str) -> PatchSource {
    PatchSource {
        id: "revolver-price".into(),
        targets: vec!["ludeon.rimworld".into()],
        operations: operations.into(),
    }
}

fn gun_mod(name: &str) -> TempDir {
    let dir = TempDir::new(name);
    dir.write("1.6/Defs/Weapons.xml", DEFS);
    dir.write(
        "About/About.xml",
        "<ModMetaData><packageId>a.b</packageId></ModMetaData>",
    );
    dir
}

#[test]
fn the_patch_mod_id_keeps_only_letters_and_digits() {
    assert_eq!(
        RimWorldPatches.patch_mod_id("medieval-run"),
        "oxisort.patches.medievalrun"
    );
    assert_eq!(
        RimWorldPatches.patch_mod_id("--"),
        "oxisort.patches.default"
    );
}

#[test]
fn the_patch_mod_loads_after_its_targets_and_declares_its_versions() {
    let dir = TempDir::new("patch-mod-about");
    let meta = PatchModMeta {
        id: "oxisort.patches.default".into(),
        name: "Patches <Default>".into(),
        targets: vec!["ludeon.rimworld".into(), "a.b".into()],
        versions: vec!["1.6".into()],
    };
    RimWorldPatches.write_patch_mod(dir.path(), &meta).unwrap();
    let about = fs::read_to_string(dir.path().join("About/About.xml")).unwrap();
    let doc = roxmltree::Document::parse(&about).unwrap();
    let texts = |tag: &str| -> Vec<String> {
        let node = doc.descendants().find(|n| n.has_tag_name(tag)).unwrap();
        node.children()
            .filter(|li| li.has_tag_name("li"))
            .filter_map(|li| li.text())
            .map(String::from)
            .collect()
    };
    assert_eq!(texts("loadAfter"), ["ludeon.rimworld", "a.b"]);
    assert_eq!(texts("supportedVersions"), ["1.6"]);
    assert!(about.contains("Patches &lt;Default&gt;"));
}

#[test]
fn a_rendered_patch_is_guarded_and_gives_back_its_operations() {
    let text = RimWorldPatches
        .render_patch(&source(OPERATIONS), &["Core".into()])
        .unwrap();
    let doc = roxmltree::Document::parse(&text).unwrap();
    let operation = doc
        .descendants()
        .find(|n| n.has_tag_name("Operation"))
        .unwrap();
    assert_eq!(operation.attribute("Class"), Some("PatchOperationFindMod"));
    assert!(doc.descendants().any(|n| n.text() == Some("Core")));
    assert_eq!(RimWorldPatches.read_operations(&text).unwrap(), OPERATIONS);
}

#[test]
fn operations_must_be_patch_operation_items() {
    for bad in [
        "",
        "<li>no class</li>",
        "<Operation Class=\"PatchOperationAdd\"/>",
        "<li",
    ] {
        assert!(
            RimWorldPatches.render_patch(&source(bad), &[]).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn the_paths_of_the_operations_are_listed() {
    let paths = RimWorldPatches.operation_paths(OPERATIONS).unwrap();
    assert_eq!(
        paths,
        [r#"Defs/ThingDef[defName="Gun_Revolver"]/statBases/MarketValue"#]
    );
}

#[test]
fn definitions_are_listed_and_read_from_any_version_folder() {
    let dir = gun_mod("patch-defs");
    let defs = RimWorldPatches.list_defs(dir.path());
    let names: Vec<_> = defs
        .iter()
        .map(|def| (def.kind.as_str(), def.name.as_str()))
        .collect();
    assert_eq!(
        names,
        [("ThingDef", "BaseGun"), ("ThingDef", "Gun_Revolver")]
    );
    let xml = RimWorldPatches
        .read_def(dir.path(), "ThingDef", "Gun_Revolver")
        .unwrap();
    assert!(xml.starts_with("<ThingDef") && xml.contains("<MarketValue>270"));
    assert!(
        RimWorldPatches
            .read_def(dir.path(), "RecipeDef", "Gun_Revolver")
            .is_none()
    );
}

#[test]
fn a_path_is_checked_against_the_target_definitions() {
    let dir = gun_mod("patch-check");
    let folders = [dir.path().to_path_buf()];
    let path = r#"Defs/ThingDef[defName="Gun_Revolver"]/statBases/MarketValue"#;
    assert_eq!(
        RimWorldPatches.check_path(&folders, path),
        PathCheck::Matches(1)
    );
    assert_eq!(
        RimWorldPatches.check_path(&folders, "Defs/RecipeDef"),
        PathCheck::NoMatch
    );
    assert!(matches!(
        RimWorldPatches.check_path(&folders, "Defs/["),
        PathCheck::Invalid(_)
    ));
}

#[test]
fn the_fingerprint_changes_when_the_definitions_change() {
    let dir = gun_mod("patch-fingerprint");
    let before = RimWorldPatches.fingerprint(dir.path());
    assert_eq!(before, RimWorldPatches.fingerprint(dir.path()));
    dir.write("1.6/Defs/Weapons.xml", &DEFS.replace("270", "999999"));
    assert_ne!(before, RimWorldPatches.fingerprint(dir.path()));
}
