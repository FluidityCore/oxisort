//! Opens a mod's folder or a log in the text editor the user set up. The UI
//! names a mod or a log; the path comes from the backend's own scan and listing.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use crate::error::CommandError;
use crate::launch_options::split_args;
use crate::process::hide_console;
use crate::settings::AppSettings;
use crate::state::LoadedGame;

/// Where the folder or file goes in the editor's arguments.
const PATH_PLACEHOLDER: &str = "%path%";

/// The editor's command line for `target`: the user's arguments with `%path%`
/// replaced, or with the path added last when they don't mention it.
pub fn editor_command(program: &Path, args: &str, target: &Path) -> Command {
    let target = target.to_string_lossy();
    let mut words = split_args(args);
    if words.iter().any(|word| word.contains(PATH_PLACEHOLDER)) {
        for word in &mut words {
            *word = word.replace(PATH_PLACEHOLDER, &target);
        }
    } else {
        words.push(target.into_owned());
    }
    let mut command = Command::new(program);
    command.args(words);
    command
}

/// Starts the configured editor on `target` and returns at once.
pub fn open(settings: &AppSettings, target: &Path) -> Result<(), CommandError> {
    let program = settings
        .editor_path
        .as_deref()
        .ok_or_else(|| CommandError::Unavailable("no text editor is set up".into()))?;
    let mut command = editor_command(program, &settings.editor_args, target);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_console(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| CommandError::File(format!("{}: {error}", program.display())))?;
    // Reaps the editor once it exits, without making the caller wait for it.
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Folder of the scanned mod `id`. Only scanned mods can be opened, never a path.
pub fn mod_target(game: &LoadedGame, id: &str) -> Result<PathBuf, CommandError> {
    game.mod_folder(id)
        .ok_or_else(|| CommandError::UnknownMod(id.to_string()))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::ffi::OsStr;

    use oxisort_core::{GameId, GamePaths, Mod, ModId};

    use super::*;

    fn args_of(command: &Command) -> Vec<&OsStr> {
        command.get_args().collect()
    }

    fn built(args: &str) -> Command {
        editor_command(Path::new("code"), args, Path::new(r"C:\My Mods\a"))
    }

    #[test]
    fn the_path_goes_last_without_a_placeholder() {
        let command = built("--new-window -r");
        assert_eq!(command.get_program(), "code");
        assert_eq!(args_of(&command), ["--new-window", "-r", r"C:\My Mods\a"]);
    }

    #[test]
    fn no_arguments_means_only_the_path() {
        assert_eq!(args_of(&built("  ")), [r"C:\My Mods\a"]);
    }

    #[test]
    fn the_placeholder_is_replaced_wherever_it_is() {
        let command = built(r#"--goto "%path%" --folder-uri=%path%\About"#);
        assert_eq!(
            args_of(&command),
            [
                "--goto",
                r"C:\My Mods\a",
                r"--folder-uri=C:\My Mods\a\About"
            ]
        );
    }

    #[test]
    fn without_an_editor_nothing_is_started() {
        let settings = AppSettings::default();
        let result = open(&settings, Path::new("a"));
        assert!(matches!(result, Err(CommandError::Unavailable(_))));
    }

    #[test]
    fn a_missing_editor_program_is_a_file_error() {
        let settings = AppSettings {
            editor_path: Some(PathBuf::from("oxisort-no-such-editor")),
            ..AppSettings::default()
        };
        let result = open(&settings, Path::new("a"));
        assert!(matches!(result, Err(CommandError::File(_))));
    }

    fn game_with(id: &str) -> LoadedGame {
        let found = Mod {
            id: ModId::new(GameId::new("testgame"), id),
            name: id.into(),
            version: None,
            description: None,
            summary: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: PathBuf::from("roots").join(id),
            source: "local".into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: HashMap::new(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::Value::Null,
        };
        LoadedGame {
            paths: GamePaths {
                game_dir: PathBuf::from("roots"),
                mod_roots: Vec::new(),
                config_dir: None,
            },
            mods: vec![found],
            version: None,
            rules: None,
        }
    }

    #[test]
    fn only_scanned_mods_resolve_to_a_folder() {
        let game = game_with("known");
        assert_eq!(
            mod_target(&game, "known").expect("scanned mod"),
            PathBuf::from("roots").join("known")
        );
        for unknown in ["unknown", "../known", r"C:\Windows", ""] {
            assert!(matches!(
                mod_target(&game, unknown),
                Err(CommandError::UnknownMod(_))
            ));
        }
    }
}
