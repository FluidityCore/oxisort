//! The module list of a saved game (`.sav`).
//!
//! A save starts with a 4-byte little-endian length and that many bytes of
//! UTF-8 JSON: `{"List":{"Modules":"Id1;Id2;…","Module_<id>":"v1.4.8",…}}`.
//! Binary game data follows; only the header is read.

use serde_json::Value;

/// Length of the number that starts a save: the size of its JSON header.
const LENGTH_BYTES: usize = 4;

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
    let header: Value = serde_json::from_slice(header(bytes)?)
        .map_err(|error| SaveError::Json(error.to_string()))?;
    let list = header["List"]["Modules"]
        .as_str()
        .ok_or(SaveError::NoModules)?;
    Ok(list
        .split(';')
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .collect())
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
