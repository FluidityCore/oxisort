//! The arguments todds is run with.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum Preset {
    /// Encode PNG textures as DDS.
    Optimize,
    /// Delete the DDS files todds made.
    Clean,
}

/// todds' arguments for `preset` over the paths listed in `input`, only
/// touching files whose path contains `folder` (the game's texture folder).
/// A dry run lists what would be done instead of doing it.
pub fn build(
    preset: Preset,
    folder: &str,
    overwrite: bool,
    dry_run: bool,
    input: &Path,
) -> Vec<String> {
    let mut args = match preset {
        Preset::Optimize => vec!["-f", "BC1", "-af", "BC7"],
        Preset::Clean => vec!["-cl"],
    };
    // `-on` only redoes textures that changed. Cleaning always overwrites.
    match (preset, overwrite) {
        (Preset::Optimize, false) => args.push("-on"),
        _ => args.push("-o"),
    }
    if preset == Preset::Optimize {
        args.extend(["-vf", "-fs"]);
    }
    let mut args: Vec<String> = args.into_iter().map(str::to_string).collect();
    args.extend(["-ss".into(), folder.into()]);
    let tail: &[&str] = if dry_run {
        &["-v", "-dr"]
    } else {
        &["-t", "-p"]
    };
    args.extend(tail.iter().map(|arg| arg.to_string()));
    args.push(input.display().to_string());
    args
}

/// The user's own `custom` arguments over the paths listed in `input`. A `-p`
/// of theirs is dropped: todds is told to process (or, in a dry run, only list)
/// what `input` names, as with the built-in presets.
pub fn build_custom(custom: &[String], dry_run: bool, input: &Path) -> Vec<String> {
    let mut args: Vec<String> = custom.iter().filter(|arg| *arg != "-p").cloned().collect();
    let tail: &[&str] = if dry_run { &["-v", "-dr"] } else { &["-p"] };
    args.extend(tail.iter().map(|arg| arg.to_string()));
    args.push(input.display().to_string());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(preset: Preset, overwrite: bool, dry_run: bool) -> String {
        build(
            preset,
            "Textures",
            overwrite,
            dry_run,
            Path::new("paths.txt"),
        )
        .join(" ")
    }

    #[test]
    fn optimizing_encodes_new_and_changed_textures() {
        assert_eq!(
            args(Preset::Optimize, false, false),
            "-f BC1 -af BC7 -on -vf -fs -ss Textures -t -p paths.txt"
        );
    }

    #[test]
    fn overwriting_redoes_every_texture() {
        assert_eq!(
            args(Preset::Optimize, true, false),
            "-f BC1 -af BC7 -o -vf -fs -ss Textures -t -p paths.txt"
        );
    }

    #[test]
    fn cleaning_always_overwrites() {
        let expected = "-cl -o -ss Textures -t -p paths.txt";
        assert_eq!(args(Preset::Clean, false, false), expected);
        assert_eq!(args(Preset::Clean, true, false), expected);
    }

    #[test]
    fn a_dry_run_lists_files_instead_of_showing_progress() {
        assert_eq!(
            args(Preset::Optimize, false, true),
            "-f BC1 -af BC7 -on -vf -fs -ss Textures -v -dr paths.txt"
        );
        assert_eq!(
            args(Preset::Clean, false, true),
            "-cl -o -ss Textures -v -dr paths.txt"
        );
    }

    fn custom(args: &[&str], dry_run: bool) -> String {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        build_custom(&args, dry_run, Path::new("paths.txt")).join(" ")
    }

    #[test]
    fn a_custom_preset_gets_the_input_after_its_arguments() {
        assert_eq!(
            custom(&["-f", "BC7", "-o"], false),
            "-f BC7 -o -p paths.txt"
        );
    }

    #[test]
    fn a_custom_preset_does_not_repeat_its_own_input_flag() {
        assert_eq!(custom(&["-t", "-p"], false), "-t -p paths.txt");
    }

    #[test]
    fn a_custom_dry_run_lists_files_instead() {
        assert_eq!(
            custom(&["-f", "BC7", "-p"], true),
            "-f BC7 -v -dr paths.txt"
        );
    }
}
