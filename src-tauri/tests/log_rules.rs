use std::collections::HashSet;

use oxisort_core::GameAdapter;
use oxisort_rimworld::RimWorld;
use regex::RegexBuilder;

const SAMPLES: [(&str, &str); 8] = [
    (
        "cross_reference",
        "Could not resolve cross-reference: No Verse.ThingDef named MissingWeapon found to give to Verse.RecipeDef Make_MissingWeapon",
    ),
    (
        "config_error",
        "Config error in TestBuilding: has interactionCellOffset but no comp that uses it",
    ),
    (
        "wrong_folder",
        "XML file TestDef.xml is in the wrong folder, expected to find it in Defs",
    ),
    (
        "harmony_patch",
        "HarmonyLib.HarmonyException: Patching exception in method static System.Void Verse.Root::Start()",
    ),
    (
        "missing_texture",
        "Could not load UnityEngine.Texture2D at Things/Item/Resource/Test in any active mod or in base resources.",
    ),
    (
        "null_reference_tick",
        "Exception ticking TestPawn (at (120, 0, 84)): System.NullReferenceException: Object reference not set to an instance of an object",
    ),
    (
        "duplicate_def",
        "Duplicate def: TestWeapon. The same defName is used by more than one def.",
    ),
    (
        "patch_failed",
        "[Oxisort patches (default)] Patch operation Verse.PatchOperationReplace(Defs/ThingDef[defName=\"Gun_Test\"]/statBases/Mass) failed",
    ),
];

#[test]
fn known_issue_patterns_compile_and_match_real_log_messages() {
    let rules = RimWorld.log_rules();
    let mut ids = HashSet::new();
    assert_eq!(rules.known_issues.len(), SAMPLES.len());
    for issue in rules.known_issues {
        assert!(ids.insert(issue.id), "duplicate id: {}", issue.id);
        let regex = RegexBuilder::new(issue.pattern)
            .case_insensitive(true)
            .build()
            .expect(issue.id);
        let sample = SAMPLES
            .iter()
            .find(|(id, _)| *id == issue.id)
            .expect(issue.id)
            .1;
        assert!(
            regex.is_match(sample),
            "{} did not match: {sample}",
            issue.id
        );
        assert!(
            regex.is_match(&sample.to_uppercase()),
            "{} must ignore case",
            issue.id
        );
    }
}
