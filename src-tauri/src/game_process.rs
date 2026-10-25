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

#[cfg(windows)]
fn tasklist_has_image(output: &str, image: &str) -> bool {
    output.lines().any(|line| {
        line.get(..image.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(image))
            && line
                .get(image.len()..)
                .is_some_and(|rest| rest.starts_with(char::is_whitespace))
    })
}

#[cfg(windows)]
fn is_running(image: &str) -> bool {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {image}"), "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    output.is_ok_and(|output| tasklist_has_image(&String::from_utf8_lossy(&output.stdout), image))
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
}
