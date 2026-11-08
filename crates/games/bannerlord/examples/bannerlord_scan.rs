//! Detects the local Bannerlord install and prints every module found,
//! without writing anything.
//!
//! cargo run -p oxisort-bannerlord --example bannerlord_scan

use std::process::ExitCode;
use std::time::Instant;

use oxisort_bannerlord::{detect, game_version, scan};

fn main() -> ExitCode {
    let paths = match detect() {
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

    let started = Instant::now();
    let report = scan(&paths);
    println!("\n{} modules in {:?}", report.mods.len(), started.elapsed());
    for found in &report.mods {
        println!("  [{:<8}] {:<40} {}", found.source, found.name, found.id.id);
    }
    for content in &report.official {
        println!(
            "  official {:<20} required: {:<5} installed: {}",
            content.id, content.required, content.installed
        );
    }
    for issue in &report.issues {
        println!("  ! {}: {}", issue.path.display(), issue.message);
    }
    ExitCode::SUCCESS
}
