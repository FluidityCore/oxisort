//! The module list of a saved game (`.sav`), with each module's version.
//!
//! A save starts with a 4-byte little-endian length and that many bytes of
//! UTF-8 JSON: `{"List":{"Modules":"Id1;Id2;…","Module_<id>":"v1.4.8",…}}`.
//! Binary game data follows; only the header is read.

use std::cmp::Ordering;

use oxisort_core::Mod;
use serde_json::Value;

use crate::version::compare_versions;

/// Length of the number that starts a save: the size of its JSON header.
const LENGTH_BYTES: usize = 4;

/// Numbers of a version that always count when comparing it with a save's. The
/// save records four, adding the game's build (`v1.4.8.119303` for an official
/// `v1.4.8`) or zeros (`v2.12.0.0` for `v2.12.0`).
const SAVED_PARTS: usize = 3;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SaveError {
    #[error("too short to be a saved game")]
    TooShort,
    #[error("the save header isn't valid JSON: {0}")]
    Json(String),
    #[error("the save header has no module list")]
    NoModules,
}

/// Module ids of the save in `bytes`, in load order. Ids may contain spaces.
pub fn modules(bytes: &[u8]) -> Result<Vec<String>, SaveError> {
    let header = json(bytes)?;
    Ok(ids(&header)?.map(str::to_string).collect())
}

/// Ids of the save's modules that are installed, but with no copy in `mods`
/// at the version the save has (`Module_<id>`). Empty if it can't be read.
pub fn changed_versions(bytes: &[u8], mods: &[Mod]) -> Vec<String> {
    let Ok(header) = json(bytes) else {
        return Vec::new();
    };
    let Ok(ids) = ids(&header) else {
        return Vec::new();
    };
    ids.filter(|id| {
        header["List"][format!("Module_{id}")]
            .as_str()
            .is_some_and(|saved| changed(id, saved, mods))
    })
    .map(str::to_string)
    .collect()
}

/// Whether module `id` is installed, but none of its copies at `saved`.
fn changed(id: &str, saved: &str, mods: &[Mod]) -> bool {
    let mut copies = mods.iter().filter(|found| found.id.id == id).peekable();
    copies.peek().is_some()
        && copies.all(|found| {
            found
                .version
                .as_deref()
                .is_some_and(|installed| differs(installed, saved))
        })
}

/// Whether the `saved` version isn't `installed`. Only the numbers `installed`
/// has count, and at least [`SAVED_PARTS`]; versions that can't be compared
/// don't differ.
fn differs(installed: &str, saved: &str) -> bool {
    let parts = installed.split('.').count().max(SAVED_PARTS);
    let saved: Vec<&str> = saved.split('.').take(parts).collect();
    compare_versions(installed, &saved.join(".")).is_some_and(Ordering::is_ne)
}

/// The ids in the header's `List.Modules`, in order.
fn ids(header: &Value) -> Result<impl Iterator<Item = &str>, SaveError> {
    let list = header["List"]["Modules"]
        .as_str()
        .ok_or(SaveError::NoModules)?;
    Ok(list.split(';').filter(|id| !id.is_empty()))
}

/// The save's JSON header.
fn json(bytes: &[u8]) -> Result<Value, SaveError> {
    serde_json::from_slice(header(bytes)?).map_err(|error| SaveError::Json(error.to_string()))
}

/// The JSON header after the length that starts the save.
fn header(bytes: &[u8]) -> Result<&[u8], SaveError> {
    let length = bytes
        .first_chunk::<LENGTH_BYTES>()
        .map(|length| u32::from_le_bytes(*length))
        .and_then(|length| usize::try_from(length).ok())
        .ok_or(SaveError::TooShort)?;
    let end = LENGTH_BYTES
        .checked_add(length)
        .ok_or(SaveError::TooShort)?;
    bytes.get(LENGTH_BYTES..end).ok_or(SaveError::TooShort)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    /// A save with `json` as its header, followed by binary data.
    fn save(json: &str) -> Vec<u8> {
        let length = u32::try_from(json.len()).expect("small header");
        let mut bytes = length.to_le_bytes().to_vec();
        bytes.extend_from_slice(json.as_bytes());
        bytes.extend_from_slice(&[0x00, 0xff, 0x8b, 0x7b, 0x22]);
        bytes
    }

    #[test]
    fn reads_the_modules_in_load_order() {
        let bytes = save(
            r#"{"List":{"Modules":"TestModA;Native;Test Mod With Spaces;","Module_TestModA":"v1.0.0","CharacterName":"Test"}}"#,
        );
        assert_eq!(
            modules(&bytes),
            Ok(vec![
                "TestModA".to_string(),
                "Native".into(),
                "Test Mod With Spaces".into()
            ])
        );
    }

    /// Modules installed in `Modules/`, by id and `Version`.
    fn installed(tmp: &TempDir, modules: &[(&str, &str)]) -> Vec<Mod> {
        for (id, version) in modules {
            tmp.write(
                &format!("Modules/{id}/SubModule.xml"),
                &format!(r#"<Module><Id value="{id}"/><Version value="{version}"/></Module>"#),
            );
        }
        crate::scan(&crate::paths_for_game(tmp.path().into(), None)).mods
    }

    #[test]
    fn names_the_modules_saved_with_another_version() {
        let tmp = TempDir::new("bl-save-versions");
        let mods = installed(
            &tmp,
            &[
                ("Native", "v1.5.7"),
                ("TestSame", "v2.12.0"),
                ("Test Mod With Spaces", "v1.0.1"),
                ("TestFour", "v1.3.13.1"),
                ("TestShort", "v1.4"),
                ("TestOdd", "$gameversion$"),
            ],
        );
        // The save writes four numbers: the game's build for official modules,
        // zeros for the rest.
        let bytes = save(
            r#"{"List":{"Modules":"Native;TestSame;Test Mod With Spaces;TestFour;TestShort;TestOdd;TestGone;TestNoVersion",
            "Module_Native":"v1.4.8.119303","Module_TestSame":"v2.12.0.0",
            "Module_Test Mod With Spaces":"v1.0.0.0","Module_TestFour":"v1.3.13.0",
            "Module_TestShort":"v1.4.0.0","Module_TestOdd":"v1.0.0.0","Module_TestGone":"v1.0.0.0"}}"#,
        );
        assert_eq!(
            changed_versions(&bytes, &mods),
            ["Native", "Test Mod With Spaces", "TestFour"]
        );
        let same_build = save(r#"{"List":{"Modules":"Native","Module_Native":"v1.5.7.119999"}}"#);
        assert!(changed_versions(&same_build, &mods).is_empty());
        assert!(changed_versions(&[], &mods).is_empty());
    }

    #[test]
    fn a_short_or_cut_file_is_an_error() {
        assert_eq!(modules(&[]), Err(SaveError::TooShort));
        assert_eq!(modules(&[0x10, 0x00]), Err(SaveError::TooShort));
        let mut cut = save(r#"{"List":{"Modules":"TestModA"}}"#);
        cut.truncate(10);
        assert_eq!(modules(&cut), Err(SaveError::TooShort));
        assert_eq!(modules(&[0xff; 8]), Err(SaveError::TooShort));
    }

    #[test]
    fn a_header_that_is_not_json_is_an_error() {
        let bytes = save("<savegame/>");
        assert!(matches!(modules(&bytes), Err(SaveError::Json(_))));
        assert!(matches!(
            modules(b"\x02\x00\x00\x00\xff\xfe"),
            Err(SaveError::Json(_))
        ));
    }

    #[test]
    fn a_header_without_modules_is_an_error() {
        assert_eq!(
            modules(&save(r#"{"List":{"CharacterName":"Test"}}"#)),
            Err(SaveError::NoModules)
        );
        assert_eq!(
            modules(&save(r#"{"List":{"Modules":3}}"#)),
            Err(SaveError::NoModules)
        );
        assert_eq!(modules(&save("[]")), Err(SaveError::NoModules));
    }
}
