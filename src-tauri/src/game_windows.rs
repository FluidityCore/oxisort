//! Finds the processes showing a window with a given title, with Windows'
//! `tasklist` (no Windows API crate). Elsewhere it finds none.

/// A process showing a window: its image name (e.g. `Bannerlord.exe`) and id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowOwner {
    pub image: String,
    pub pid: u32,
}

/// The processes with a window whose title starts with `title`, ignoring case.
#[cfg(windows)]
pub fn owners(title: &str) -> Vec<WindowOwner> {
    use std::process::{Command, Stdio};

    let mut command = Command::new("tasklist");
    let filter = format!("WINDOWTITLE eq {title}*");
    command
        .args(["/FI", &filter, "/FO", "CSV", "/NH"])
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    crate::process::hide_console(&mut command);
    command
        .output()
        .map(|output| parse(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or_default()
}

#[cfg(not(windows))]
pub fn owners(_title: &str) -> Vec<WindowOwner> {
    Vec::new()
}

/// The rows of `tasklist /FO CSV /NH`, `"image","pid",…`. The line it prints
/// when nothing matches (in the system's language) has no quotes.
#[cfg(any(windows, test))]
fn parse(output: &str) -> Vec<WindowOwner> {
    output
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix('"')?;
            let (image, rest) = rest.split_once("\",\"")?;
            let (pid, _) = rest.split_once('"')?;
            Some(WindowOwner {
                image: image.to_string(),
                pid: pid.parse().ok()?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_give_each_owner_and_the_no_match_message_none() {
        let output = "\r\n\"Bannerlord.BLSE.Standalone.exe\",\"31892\",\"Console\",\"1\",\"2.345.678 KB\"\r\n\
                      \"node.exe\",\"4242\",\"Console\",\"1\",\"45,120 K\"\r\n";
        assert_eq!(
            parse(output),
            [
                WindowOwner {
                    image: "Bannerlord.BLSE.Standalone.exe".into(),
                    pid: 31892,
                },
                WindowOwner {
                    image: "node.exe".into(),
                    pid: 4242,
                },
            ]
        );
        let none = "INFORMACIÓN: no hay tareas ejecutándose que coincidan con los criterios especificados.\r\n";
        assert!(parse(none).is_empty());
        assert!(parse("INFO: No tasks are running which match the specified criteria.").is_empty());
    }
}
