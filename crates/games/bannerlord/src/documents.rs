//! The user's Documents folder, where Bannerlord keeps `Configs/` and its saves.
//!
//! Windows can redirect and localize it (seen: `OneDrive\Documentos`), so it
//! comes from the shell's own setting, never `~/Documents`.

use std::path::PathBuf;

use oxisort_steam::home;

/// The Documents folder. With `OXISORT_HOME` set (tests, the e2e sandbox) it is
/// `<home>/Documents`, so nothing outside that home is ever touched.
pub(crate) fn documents_dir() -> Option<PathBuf> {
    let sandboxed = std::env::var_os("OXISORT_HOME").is_some_and(|home| !home.is_empty());
    if !sandboxed && let Some(dir) = shell_documents() {
        return Some(dir);
    }
    Some(home()?.join("Documents"))
}

/// The `Personal` shell folder from the registry, with `%VAR%`s expanded.
#[cfg(windows)]
fn shell_documents() -> Option<PathBuf> {
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";
    let mut command = std::process::Command::new("reg");
    command.args(["query", key, "/v", "Personal"]);
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().ok().filter(|o| o.status.success())?;
    let value = registry_value(&String::from_utf8_lossy(&output.stdout))?;
    Some(PathBuf::from(expand_env(&value)))
}

#[cfg(not(windows))]
fn shell_documents() -> Option<PathBuf> {
    None
}

#[cfg(any(windows, test))]
/// The data of a `reg query` line: `    Personal    REG_EXPAND_SZ    C:\Users\x\Documents`.
fn registry_value(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("Personal")?;
        let (_, value) = rest.trim_start().split_once(char::is_whitespace)?;
        Some(value.trim().to_string()).filter(|value| !value.is_empty())
    })
}

#[cfg(any(windows, test))]
/// `%USERPROFILE%\Documents` → `C:\Users\x\Documents`; unknown variables stay as written.
fn expand_env(text: &str) -> String {
    let mut expanded = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        let Some(len) = rest[start + 1..].find('%') else {
            break;
        };
        let name = &rest[start + 1..start + 1 + len];
        expanded.push_str(&rest[..start]);
        match std::env::var(name) {
            Ok(value) if !name.is_empty() => expanded.push_str(&value),
            _ => expanded.push_str(&rest[start..start + len + 2]),
        }
        rest = &rest[start + len + 2..];
    }
    expanded.push_str(rest);
    expanded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_registry_line() {
        let output = "\r\nHKEY_CURRENT_USER\\Software\\...\\User Shell Folders\r\n    Personal    REG_EXPAND_SZ    C:\\Users\\test\\OneDrive\\Documentos\r\n\r\n";
        assert_eq!(
            registry_value(output).as_deref(),
            Some("C:\\Users\\test\\OneDrive\\Documentos")
        );
        assert_eq!(registry_value("nothing here"), None);
    }

    #[test]
    fn expands_known_variables_only() {
        let path = std::env::var("PATH").unwrap_or_default();
        assert_eq!(expand_env("%PATH%\\x"), format!("{path}\\x"));
        assert_eq!(
            expand_env("%OXISORT_NO_SUCH_VAR%\\Docs"),
            "%OXISORT_NO_SUCH_VAR%\\Docs"
        );
        assert_eq!(expand_env("C:\\plain"), "C:\\plain");
    }
}
