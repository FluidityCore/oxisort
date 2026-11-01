use super::*;

const DEFS: &str = r#"<Defs>
  <ThingDef Name="BaseGun" Abstract="True"><category>Item</category></ThingDef>
  <ThingDef ParentName="BaseGun">
    <defName>Gun_Revolver</defName>
    <statBases><MarketValue>270</MarketValue><Mass>1.4</Mass></statBases>
    <weaponTags><li>SimpleGun</li><li>Revolver</li></weaponTags>
  </ThingDef>
  <ThingDef ParentName="BaseGun">
    <defName>Gun_Autopistol</defName>
    <statBases><MarketValue>380</MarketValue></statBases>
  </ThingDef>
  <RecipeDef><defName>Make_Revolver</defName></RecipeDef>
</Defs>"#;

fn count(path: &str) -> usize {
    let doc = roxmltree::Document::parse(DEFS).unwrap();
    Path::parse(path).unwrap().count(doc.root())
}

#[test]
fn absolute_and_relative_paths_select_the_same_nodes() {
    assert_eq!(count("Defs/ThingDef"), 3);
    assert_eq!(count("/Defs/ThingDef"), 3);
}

#[test]
fn a_def_is_found_by_its_def_name() {
    assert_eq!(
        count(r#"Defs/ThingDef[defName="Gun_Revolver"]/statBases/MarketValue"#),
        1
    );
    assert_eq!(count("Defs/ThingDef[defName='Gun_Missing']"), 0);
}

#[test]
fn descendants_attributes_and_wildcards_work() {
    assert_eq!(count("//MarketValue"), 2);
    assert_eq!(count(r#"Defs/ThingDef[@Name="BaseGun"]"#), 1);
    assert_eq!(count("Defs/*[defName]"), 3);
    assert_eq!(count("Defs/ThingDef/@ParentName"), 2);
}

#[test]
fn conditions_combine_with_and_or_not_and_contains() {
    assert_eq!(
        count(r#"Defs/ThingDef[defName="Gun_Revolver" or defName="Gun_Autopistol"]"#),
        2
    );
    assert_eq!(
        count(r#"Defs/ThingDef[@ParentName="BaseGun" and not(weaponTags)]"#),
        1
    );
    assert_eq!(count(r#"Defs/ThingDef[contains(defName, "Revolver")]"#), 1);
    assert_eq!(
        count(r#"Defs/ThingDef[defName!="Gun_Revolver"]/defName"#),
        1
    );
}

#[test]
fn list_items_are_matched_by_text_and_position() {
    assert_eq!(
        count(r#"Defs/ThingDef/weaponTags/li[text()="Revolver"]"#),
        1
    );
    assert_eq!(count("Defs/ThingDef/weaponTags/li[1]"), 1);
}

#[test]
fn syntax_the_checker_does_not_evaluate_is_unsupported_not_wrong() {
    for path in [
        "Defs/ThingDef | Defs/RecipeDef",
        "Defs/ancestor::ThingDef",
        "Defs/ThingDef[last()]",
    ] {
        assert!(
            matches!(Path::parse(path), Err(PathError::Unsupported(_))),
            "{path}"
        );
    }
}

#[test]
fn broken_paths_are_invalid() {
    for path in [
        "",
        "Defs/ThingDef[defName=\"x\"",
        "Defs//",
        "Defs/Thing Def",
    ] {
        assert!(
            matches!(Path::parse(path), Err(PathError::Invalid(_))),
            "{path}"
        );
    }
}
