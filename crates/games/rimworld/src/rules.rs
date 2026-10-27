//! RimWorld load-order tiers.
//!
//! Tier membership adapted from RimSort app/utils/constants.py (GPL-3.0).

use oxisort_core::{Pull, SortRules, Tier};

/// Load-order patchers, Harmony and official content, in the order the game
/// expects them.
pub(crate) const LOAD_FIRST: [&str; 9] = [
    "zetrith.prepatcher",
    "brrainz.harmony",
    "brrainz.visualexceptions",
    "ludeon.rimworld",
    "ludeon.rimworld.royalty",
    "ludeon.rimworld.ideology",
    "ludeon.rimworld.biotech",
    "ludeon.rimworld.anomaly",
    "ludeon.rimworld.odyssey",
];

/// Frameworks many mods build on.
const FRAMEWORKS: [&str; 13] = [
    "adaptive.storage.framework",
    "aoba.framework",
    "aoba.exosuit.framework",
    "ebsg.framework",
    "imranfish.xmlextensions",
    "thesepeople.ritualattachableoutcomes",
    "ohno.asf.ab.local",
    "oskarpotocki.vanillafactionsexpanded.core",
    "owlchemist.cherrypicker",
    "redmattis.betterprerequisites",
    "smashphil.vehicleframework",
    "unlimitedhugs.hugslib",
    "vanillaexpanded.backgrounds",
];

/// Tier names, also used by community rules to place mods.
pub const FRAMEWORKS_TIER: &str = "frameworks";
pub const LOAD_LAST_TIER: &str = "load last";

const DEFAULT_TIER: usize = 2;

pub fn sort_rules() -> SortRules {
    SortRules {
        tiers: vec![
            tier("load first", &LOAD_FIRST, Pull::Dependencies),
            tier(FRAMEWORKS_TIER, &FRAMEWORKS, Pull::Dependencies),
            tier("default", &[], Pull::None),
            // Filled from community rules later.
            tier(LOAD_LAST_TIER, &[], Pull::Dependents),
        ],
        default_tier: DEFAULT_TIER,
    }
}

fn tier(name: &str, members: &[&str], pull: Pull) -> Tier {
    Tier {
        name: name.into(),
        members: members.iter().map(|id| id.to_string()).collect(),
        pull,
    }
}
