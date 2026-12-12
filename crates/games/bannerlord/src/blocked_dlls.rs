//! DLLs Windows blocks as downloaded from the internet. A module downloaded
//! outside Steam (e.g. from Nexus) and extracted with Explorer keeps the mark
//! on each file: an NTFS stream named `Zone.Identifier`. .NET then refuses to
//! load its DLLs and the game crashes at start. Other systems don't mark files.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, Issue, IssueKind, Mod, Severity};
use rayon::prelude::*;
use serde_json::Value;

/// [`IssueKind::GameSpecific`] code, worded by the UI.
pub(crate) const BLOCKED_DLLS: &str = "bannerlord_blocked_dlls";

/// [`Mod::extra`] key with the names of a module's blocked DLLs, only set
/// when it has some.
const EXTRA_KEY: &str = "blocked_dlls";

/// The module folder the game loads its DLLs from: those `SubModule.xml`
/// names (`DLLName`, `Assemblies`) and the ones they use.
const MODULE_BIN: &str = "bin/Win64_Shipping_Client";

/// Records each module's blocked DLLs in its `extra`, checking modules in parallel.
pub(crate) fn record(mods: &mut [Mod]) {
    mods.par_iter_mut().for_each(|found| {
        let names: Vec<Value> = blocked(&found.path)
            .iter()
            .filter_map(|dll| Some(dll.file_name()?.to_string_lossy().into()))
            .collect();
        if let (false, Some(extra)) = (names.is_empty(), found.extra.as_object_mut()) {
            extra.insert(EXTRA_KEY.into(), Value::Array(names));
        }
    });
}

/// Active modules the scan found blocked DLLs in, each naming them.
pub(crate) fn issues(active: &[Mod]) -> Vec<Issue> {
    active
        .iter()
        .filter_map(|found| {
            let names = found.extra[EXTRA_KEY].as_array()?;
            Some(Issue {
                kind: IssueKind::GameSpecific {
                    code: BLOCKED_DLLS.into(),
                },
                severity: Severity::Error,
                mod_id: found.id.clone(),
                related: names
                    .iter()
                    .filter_map(|name| Some(name.as_str()?.to_string()))
                    .collect(),
            })
        })
        .collect()
}

/// Removes the mark from the blocked DLLs of the module in `dir`, checking
/// its files again.
pub(crate) fn unblock(dir: &Path) -> Result<(), AdapterError> {
    for dll in blocked(dir) {
        fs::remove_file(mark(&dll)).map_err(|error| AdapterError::Io {
            path: dll,
            message: error.to_string(),
        })?;
    }
    Ok(())
}

/// The DLLs in the module's [`MODULE_BIN`] that carry the mark. Only checks
/// whether each has the stream, without reading any file.
fn blocked(dir: &Path) -> Vec<PathBuf> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(dir.join(MODULE_BIN)) else {
        return Vec::new();
    };
    let dlls: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("dll"))
        })
        .collect();
    // In parallel too: libraries ship dozens of DLLs (ButterLib, 50).
    let mut dlls: Vec<PathBuf> = dlls
        .into_par_iter()
        .filter(|dll| fs::metadata(mark(dll)).is_ok())
        .collect();
    dlls.sort();
    dlls
}

/// The `Zone.Identifier` stream of `file`.
fn mark(file: &Path) -> PathBuf {
    let mut path = file.as_os_str().to_owned();
    path.push(":Zone.Identifier");
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use oxisort_core::{GameAdapter, GamePaths};

    use super::*;
    use crate::test_support::TempDir;
    use crate::{Bannerlord, paths_for_game};

    const MODULE: &str = "Modules/Test/";
    const BIN: &str = "Modules/Test/bin/Win64_Shipping_Client/";

    /// A game with a module that has a DLL in its bin folder.
    fn install(tmp: &TempDir) -> GamePaths {
        tmp.write(
            &format!("{MODULE}SubModule.xml"),
            r#"<Module><Id value="test.blocked"/><SubModules><SubModule>
            <DLLName value="Test.dll"/></SubModule></SubModules></Module>"#,
        );
        tmp.write(&format!("{BIN}Test.dll"), "");
        paths_for_game(tmp.path().into(), None)
    }

    /// The install issues of every installed module, as the active list.
    fn checked(paths: &GamePaths) -> Vec<Issue> {
        Bannerlord.install_issues(paths, &Bannerlord.scan_mods(paths).mods)
    }

    #[test]
    fn unmarked_dlls_are_no_issue() {
        let tmp = TempDir::new("unblocked-dlls");
        let paths = install(&tmp);
        assert_eq!(checked(&paths), []);
        assert!(unblock(&tmp.path().join(MODULE)).is_ok());
    }

    #[cfg(windows)]
    mod marked {
        use super::*;

        /// What Explorer writes on a file extracted from a downloaded archive.
        const ZONE: &str = "[ZoneTransfer]\r\nZoneId=3\r\n";

        /// Writes `relative` with the mark.
        fn write_marked(tmp: &TempDir, relative: &str) {
            tmp.write(relative, "");
            tmp.write(&format!("{relative}:Zone.Identifier"), ZONE);
        }

        #[test]
        fn a_marked_dll_blocks_its_module_until_unblocked() {
            let tmp = TempDir::new("blocked-dlls");
            let paths = install(&tmp);
            write_marked(&tmp, &format!("{BIN}Test.dll"));
            write_marked(&tmp, &format!("{BIN}Other.DLL"));
            let found = checked(&paths);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].mod_id.id, "test.blocked");
            assert_eq!(found[0].severity, Severity::Error);
            assert_eq!(found[0].related, ["Other.DLL", "Test.dll"]);
            let IssueKind::GameSpecific { code } = &found[0].kind else {
                panic!("not a game issue: {:?}", found[0].kind);
            };
            assert!(Bannerlord.fixable_issues().contains(&code.as_str()));

            let module = &Bannerlord.scan_mods(&paths).mods[0];
            Bannerlord.fix_issue(&paths, module, code).expect("unblock");
            assert_eq!(checked(&paths), []);
            assert!(tmp.path().join(format!("{BIN}Test.dll")).is_file());
        }

        #[test]
        fn only_dlls_the_game_loads_count() {
            let tmp = TempDir::new("blocked-elsewhere");
            let paths = install(&tmp);
            for file in [
                "bin/Win64_Shipping_wEditor/Test.dll",
                "System/Patcher.dll",
                "bin/Win64_Shipping_Client/readme.txt",
            ] {
                write_marked(&tmp, &format!("{MODULE}{file}"));
            }
            assert_eq!(checked(&paths), []);
        }
    }
}
