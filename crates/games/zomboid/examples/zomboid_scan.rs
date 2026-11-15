//! Detects the local Project Zomboid install and prints every mod found,
//! without writing anything.
//!
//! cargo run -p oxisort-zomboid --example zomboid_scan

use std::process::ExitCode;
use std::time::Instant;

use oxisort_zomboid::{detect, game_version, scan};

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
    ExitCode::SUCCESS
}
