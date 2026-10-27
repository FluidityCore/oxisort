//! Tells whether a mod ships code: a `.dll` inside an `Assemblies` folder.

use std::fs;
use std::path::Path;

/// How many folders below the mod root an `Assemblies` folder can sit: the root
/// itself, a version folder (`1.5/Assemblies`) or a `LoadFolders.xml` path
/// (`Compat/Foo/Assemblies`).
const MAX_DEPTH: usize = 2;

/// Folders of mod content that never hold assemblies; skipping them keeps the scan cheap.
const CONTENT_FOLDERS: [&str; 7] = [
    "about",
    "defs",
    "languages",
    "patches",
    "sounds",
    "source",
    "textures",
];

/// Whether `dir` or a folder up to [`MAX_DEPTH`] levels below it has an `Assemblies`
/// folder with a `.dll`.
pub fn has_code(dir: &Path) -> bool {
    search(dir, 0)
}

fn search(dir: &Path, depth: usize) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if name == "assemblies" {
            if holds_dll(&path) {
                return true;
            }
        } else if depth < MAX_DEPTH
            && !CONTENT_FOLDERS.contains(&name.as_str())
            && search(&path, depth + 1)
        {
            return true;
        }
    }
    false
}

fn holds_dll(assemblies: &Path) -> bool {
    fs::read_dir(assemblies).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("dll"))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    fn mod_with(name: &str, files: &[&str]) -> TempDir {
        let dir = TempDir::new(name);
        for file in files {
            dir.write(file, "");
        }
        dir
    }

    #[test]
    fn a_dll_in_the_root_assemblies_folder_counts() {
        let dir = mod_with("code-root", &["About/About.xml", "Assemblies/Mod.dll"]);
        assert!(has_code(dir.path()));
    }

    #[test]
    fn a_dll_in_a_version_folder_counts() {
        let dir = mod_with("code-version", &["1.5/Assemblies/Mod.DLL"]);
        assert!(has_code(dir.path()));
    }

    #[test]
    fn a_dll_in_a_nested_load_folder_counts() {
        let dir = mod_with("code-nested", &["Compat/Other/Assemblies/Mod.dll"]);
        assert!(has_code(dir.path()));
    }

    #[test]
    fn a_mod_with_only_xml_has_no_code() {
        let dir = mod_with("code-xml", &["About/About.xml", "Defs/Things.xml"]);
        assert!(!has_code(dir.path()));
    }

    #[test]
    fn an_assemblies_folder_without_a_dll_has_no_code() {
        let dir = mod_with(
            "code-no-dll",
            &["Assemblies/readme.txt", "1.5/Assemblies/a.pdb"],
        );
        assert!(!has_code(dir.path()));
    }

    #[test]
    fn content_folders_are_not_searched() {
        let dir = mod_with("code-skipped", &["Textures/Assemblies/Mod.dll"]);
        assert!(!has_code(dir.path()));
    }

    #[test]
    fn a_missing_folder_has_no_code() {
        let dir = TempDir::new("code-missing");
        assert!(!has_code(&dir.path().join("nope")));
    }
}
