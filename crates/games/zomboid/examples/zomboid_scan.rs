//! Detects the local Project Zomboid install, prints every mod found and the
//! active list, without writing anything.
//!
//! cargo run -p oxisort-zomboid --example zomboid_scan

use std::process::ExitCode;
use std::time::Instant;

use oxisort_core::GameAdapter;
use oxisort_zomboid::{Zomboid, detect, game_version, scan};

fn main() -> ExitCode {
    let paths = match detect() {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    println!("Game:    {}", paths.game_dir.display());
    let version = paths.config_dir.as_deref().and_then(game_version);
    println!("Version: {}", version.unwrap_or_else(|| "unknown".into()));
    for root in &paths.mod_roots {
        println!("Root:    {:<9} {}", root.label, root.path.display());
    }

    let started = Instant::now();
    let report = scan(&paths);
    println!("\n{} mods in {:?}", report.mods.len(), started.elapsed());
    for found in &report.mods {
        println!(
            "  [{:<8}] {:<40} {:<30} {}",
            found.source, found.name, found.id.id, found.extra["version_dir"]
        );
    }
    for issue in &report.issues {
        println!("  ! {}: {}", issue.path.display(), issue.message);
    }
    match Zomboid.read_active(&paths) {
        Ok(Some(active)) => println!("\n{} active in default.txt: {active:?}", active.len()),
        Ok(None) => println!("\nNo default.txt yet"),
        Err(error) => println!("\n! {error}"),
    }
    ExitCode::SUCCESS
}
