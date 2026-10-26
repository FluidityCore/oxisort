//! Helpers for running external programs.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Console programs shouldn't flash a console window when the app starts them.
#[cfg(windows)]
pub fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub fn hide_console(_command: &mut Command) {}

/// The `tar` that reads zip archives too.
///
/// On Windows that is bsdtar in System32; a `tar` earlier in `PATH` (e.g. GNU
/// tar from Git Bash) can't read zips. Elsewhere the `tar` in `PATH` is used.
pub fn tar_program() -> PathBuf {
    let system_root = std::env::var_os("SystemRoot");
    let system_tar = choose_tar(cfg!(windows), system_root.as_deref());
    if system_tar.is_file() {
        system_tar
    } else {
        PathBuf::from("tar")
    }
}

fn choose_tar(windows: bool, system_root: Option<&OsStr>) -> PathBuf {
    match system_root {
        Some(root) if windows => Path::new(root).join("System32").join("tar.exe"),
        _ => PathBuf::from("tar"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_uses_the_system32_tar() {
        let tar = choose_tar(true, Some(OsStr::new(r"C:\Windows")));
        assert_eq!(
            tar,
            Path::new(r"C:\Windows").join("System32").join("tar.exe")
        );
    }

    #[test]
    fn other_systems_use_tar_from_path() {
        assert_eq!(
            choose_tar(false, Some(OsStr::new("/root"))),
            Path::new("tar")
        );
    }

    #[test]
    fn windows_without_system_root_uses_tar_from_path() {
        assert_eq!(choose_tar(true, None), Path::new("tar"));
    }
}
