//! Sorts and validates the fixture install with RimWorld's tiers.

use std::path::Path;

use oxisort_core::{GameAdapter, IssueKind, sort, validate};
use oxisort_rimworld::{RimWorld, paths_for_game};

#[test]
fn official_content_loads_first_and_dependencies_before_dependents() {
    let game_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/steam-library/steamapps/common/RimWorld");
    let mods = RimWorld.scan_mods(&paths_for_game(game_dir, None)).mods;

    let order = sort(&mods, &RimWorld.sort_rules()).expect("fixture has no cycles");
    let ids: Vec<&str> = order.iter().map(|id| id.id.as_str()).collect();
    let position = |id: &str| ids.iter().position(|x| *x == id).expect("mod sorted");

    assert_eq!(&ids[..2], ["ludeon.rimworld", "ludeon.rimworld.biotech"]);
    assert!(position("test.mod.workshop") < position("test.mod.a"));

    let sorted: Vec<_> = order
        .iter()
        .filter_map(|id| mods.iter().find(|m| &m.id == id).cloned())
        .collect();
    let issues = validate(&sorted, &mods, Some("1.7"), true);
    assert!(
        issues
            .iter()
            .all(|i| !matches!(i.kind, IssueKind::OrderViolation { .. })),
        "sorted order must not violate its own rules: {issues:?}"
    );
}
