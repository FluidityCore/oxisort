//! Best-effort detection of a game process started outside Oxisort.

use std::path::Path;
use std::process::Command;

pub fn image_name(executable: &Path) -> Option<String> {
    image_name_for(executable, cfg!(target_os = "macos"))
}

fn image_name_for(executable: &Path, macos: bool) -> Option<String> {
    let name = executable.file_name()?.to_str()?;
    if macos && name.ends_with(".app") {
        return name
            .strip_suffix(".app")
            .filter(|name| !name.is_empty())
            .map(str::to_owned);
    }
    (!name.is_empty()).then(|| name.to_owned())
}

/// The part of the `tasklist` row for `image` that follows its name.
#[cfg(windows)]
fn tasklist_row<'a>(output: &'a str, image: &str) -> Option<&'a str> {
    output.lines().find_map(|line| {
        let prefix = line.get(..image.len())?;
        let rest = line.get(image.len()..)?;
        (prefix.eq_ignore_ascii_case(image) && rest.starts_with(char::is_whitespace))
            .then_some(rest)
    })
}

#[cfg(windows)]
fn tasklist_has_image(output: &str, image: &str) -> bool {
    tasklist_row(output, image).is_some()
}

/// The process id in the first `tasklist` row for `image`.
#[cfg(windows)]
fn tasklist_pid(output: &str, image: &str) -> Option<u32> {
    tasklist_row(output, image)?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

#[cfg(windows)]
fn tasklist(image: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {image}"), "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(windows)]
fn is_running(image: &str) -> bool {
    tasklist(image).is_some_and(|output| tasklist_has_image(&output, image))
}

#[cfg(not(windows))]
fn is_running(image: &str) -> bool {
    Command::new("pgrep")
        .args(["-x", image])
        .status()
        .is_ok_and(|status| status.success())
}

pub fn executable_is_running(executable: &Path) -> bool {
    let Some(image) = image_name(executable) else {
        return false;
    };
    // Debug builds enable a deterministic stand-in for desktop e2e tests.
    #[cfg(debug_assertions)]
    if std::env::var("OXISORT_RUNNING_GAMES").is_ok_and(|names| {
        names
            .split(',')
            .any(|name| name.trim().eq_ignore_ascii_case(&image))
    }) {
        return true;
    }
    is_running(&image)
}

/// Process id of the game running from `executable`, where it can be told.
/// Only Windows reports one: memory isn't read elsewhere yet.
#[cfg(windows)]
pub fn running_pid(executable: &Path) -> Option<u32> {
    let image = image_name(executable)?;
    tasklist_pid(&tasklist(&image)?, &image)
}

#[cfg(not(windows))]
pub fn running_pid(_executable: &Path) -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn image_name_uses_executable_file_name() {
        assert_eq!(
            image_name(Path::new("C:/Games/RimWorldWin64.exe")),
            Some("RimWorldWin64.exe".into())
        );
        assert_eq!(
            image_name(Path::new("/games/RimWorld")),
            Some("RimWorld".into())
        );
        assert_eq!(
            image_name_for(Path::new("/games/RimWorld.app"), true),
            Some("RimWorld".into())
        );
    }

    #[cfg(windows)]
    #[test]
    fn tasklist_output_requires_an_exact_image_name() {
        let output = "RimWorldWin64.exe     1234 Console  1  42,000 K\r\n";
        assert!(tasklist_has_image(output, "rimworldwin64.exe"));
        assert!(!tasklist_has_image(output, "RimWorldWin.exe"));
        assert!(!tasklist_has_image(
            "INFO: No tasks are running",
            "RimWorldWin64.exe"
        ));
    }

    #[cfg(windows)]
    #[test]
    fn tasklist_output_gives_the_process_id() {
        let output = "Other.exe     7 Console  1  1 K
RimWorldWin64.exe     1234 Console  1  42,000 K
";
        assert_eq!(tasklist_pid(output, "rimworldwin64.exe"), Some(1234));
        assert_eq!(tasklist_pid(output, "RimWorldWin.exe"), None);
        assert_eq!(tasklist_pid("INFO: No tasks are running", "a.exe"), None);
    }
}
