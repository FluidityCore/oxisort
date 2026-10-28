//! Sorts and validates every installed mod as if all were active.
//!
//! cargo run -p oxisort-rimworld --example sort

use std::process::ExitCode;
use std::time::Instant;

use oxisort_core::{GameAdapter, sort, validate};
use oxisort_rimworld::{RimWorld, game_version};

fn main() -> ExitCode {
    let paths = match RimWorld.detect_paths() {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let version = game_version(&paths.game_dir);
    let mods = RimWorld.scan_mods(&paths).mods;

    let started = Instant::now();
    let order = match sort(&mods, &RimWorld.sort_rules()) {
        Ok(order) => order,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    println!("Sorted {} mods in {:?}:", order.len(), started.elapsed());
    for (position, id) in order.iter().enumerate() {
        println!("  {:>3}. {}", position + 1, id.id);
    }

    let sorted: Vec<_> = order
        .iter()
        .filter_map(|id| mods.iter().find(|m| &m.id == id).cloned())
        .collect();
    let issues = validate(&sorted, &mods, version.as_deref(), true);
    println!("\n{} issues:", issues.len());
    for issue in &issues {
        println!(
            "  {:?} {:?} {} → {:?}",
            issue.severity, issue.kind, issue.mod_id.id, issue.related
        );
    }
    ExitCode::SUCCESS
}
