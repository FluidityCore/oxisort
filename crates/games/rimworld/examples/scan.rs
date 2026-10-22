//! Detects the local RimWorld install and prints every mod found.
//!
//! cargo run -p oxisort-rimworld --example scan

use std::process::ExitCode;
use std::time::Instant;

use oxisort_core::GameAdapter;
use oxisort_rimworld::{RimWorld, game_version};

fn main() -> ExitCode {
    let paths = match RimWorld.detect_paths() {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    println!("Game:    {}", paths.game_dir.display());
    println!(
        "Version: {}",
        game_version(&paths.game_dir).unwrap_or_else(|| "unknown".into())
    );
    for root in &paths.mod_roots {
        println!("Root:    {:<9} {}", root.label, root.path.display());
    }
    if let Some(config) = &paths.config_dir {
        println!(
            "Config:  {} (exists: {})",
            config.display(),
            config.is_dir()
        );
    }

    let started = Instant::now();
    let report = RimWorld.scan_mods(&paths);
    println!("\n{} mods in {:?}", report.mods.len(), started.elapsed());
    for found in &report.mods {
        println!("  [{:<8}] {:<40} {}", found.source, found.name, found.id.id);
    }
    for issue in &report.issues {
        println!("  ! {}: {}", issue.path.display(), issue.message);
    }
    ExitCode::SUCCESS
}
