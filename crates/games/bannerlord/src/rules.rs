//! Bannerlord load-order tiers: libraries, then the official modules, then the rest.

use oxisort_core::{Pull, SortRules, Tier};

/// Libraries that load before everything, official modules included.
const LIBRARIES: [&str; 4] = [
    "Bannerlord.Harmony",
    "Bannerlord.ButterLib",
    "Bannerlord.UIExtenderEx",
    "Bannerlord.MBOptionScreen",
];

/// Official modules, in the order the launcher writes them.
const OFFICIAL: [&str; 8] = [
    "Native",
    "SandBoxCore",
    "Sandbox",
    "StoryMode",
    "CustomBattle",
    "BirthAndDeath",
    "FastMode",
    "NavalDLC",
];

pub(crate) fn sort_rules() -> SortRules {
    SortRules {
        tiers: vec![
            tier("libraries", &LIBRARIES, Pull::Dependencies),
            tier("official", &OFFICIAL, Pull::Dependencies),
            tier("default", &[], Pull::None),
        ],
        default_tier: 2,
    }
}

fn tier(name: &str, members: &[&str], pull: Pull) -> Tier {
    Tier {
        name: name.into(),
        members: members.iter().map(|id| id.to_string()).collect(),
        pull,
    }
}
