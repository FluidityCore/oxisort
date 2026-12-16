//! Finds the processes showing a window with a given title, with Windows'
//! `tasklist`, and clicks a process's windows. Elsewhere it does neither.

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

/// How long a click holds the button: a game reads it once per frame.
#[cfg(windows)]
const CLICK: std::time::Duration = std::time::Duration::from_millis(300);

/// Clicks every visible window of process `pid` with the left button, near its
/// top left corner. The windows get the messages directly: the pointer doesn't
/// move and none of them takes the focus. Returns whether it has any.
#[cfg(windows)]
pub fn click(pid: u32) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP};

    const LEFT_BUTTON: usize = 1; // MK_LBUTTON
    const POSITION: isize = (50 << 16) | 50;
    let windows = visible_windows(pid);
    let post = |message: u32, buttons: usize| {
        for window in &windows {
            // SAFETY: posting to a window that has closed since only fails.
            unsafe { PostMessageW(*window, message, buttons, POSITION) };
        }
    };
    if !windows.is_empty() {
        post(WM_LBUTTONDOWN, LEFT_BUTTON);
        std::thread::sleep(CLICK);
        post(WM_LBUTTONUP, 0);
    }
    !windows.is_empty()
}

#[cfg(not(windows))]
pub fn click(_pid: u32) -> bool {
    false
}

/// The visible top-level windows of process `pid`.
#[cfg(windows)]
fn visible_windows(pid: u32) -> Vec<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
    };
    use windows_sys::core::BOOL;

    struct Search {
        pid: u32,
        found: Vec<HWND>,
    }
    unsafe extern "system" fn visit(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY: `search` is the `Search` below, which outlives `EnumWindows`.
        let search = unsafe { &mut *(search as *mut Search) };
        let mut owner = 0;
        // SAFETY: `window` comes from `EnumWindows` and `owner` is a live u32.
        let visible = unsafe {
            GetWindowThreadProcessId(window, &mut owner);
            IsWindowVisible(window) != 0
        };
        if visible && owner == search.pid {
            search.found.push(window);
        }
        1
    }
    let mut search = Search {
        pid,
        found: Vec::new(),
    };
    // SAFETY: `visit` only uses `search` while this call runs.
    unsafe { EnumWindows(Some(visit), &raw mut search as LPARAM) };
    search.found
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
    fn a_process_without_windows_gets_no_click() {
        assert!(!click(u32::MAX));
    }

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
