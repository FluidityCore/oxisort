//! Reads the Use This Instead database (MIT):
//! https://github.com/emipa606/UseThisInstead
//!
//! Format: gzipped JSON `{ "rules": [ { "oldPackageId", "newPackageId",
//! "newName", "newWorkshopId", … } ] }`. Unknown fields are ignored.

use std::io::Read;

use flate2::read::GzDecoder;
use oxisort_core::Replacement;
use serde_json::Value;

pub const REPLACEMENTS_URL: &str =
    "https://raw.githubusercontent.com/emipa606/UseThisInstead/main/replacements.json.gz";

/// Parses the gzipped database. Ids are lowercased, like everywhere else in
/// RimWorld; entries without an outdated packageId can't match an installed
/// mod and are skipped.
// Adapted from RimSort app/models/metadata/metadata_mediator.py (GPL-3.0).
pub fn parse_replacements(bytes: &[u8]) -> Result<Vec<Replacement>, String> {
    let mut json = Vec::new();
    GzDecoder::new(bytes)
        .read_to_end(&mut json)
        .map_err(|error| format!("not a gzip file: {error}"))?;
    let json = json.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&json);
    let root: Value = serde_json::from_slice(json).map_err(|error| error.to_string())?;
    let rules = root
        .get("rules")
        .and_then(Value::as_array)
        .ok_or("missing \"rules\" array")?;
    Ok(rules.iter().filter_map(replacement).collect())
}

/// One rule, or `None` when it names no outdated packageId or replacement.
fn replacement(rule: &Value) -> Option<Replacement> {
    let old = text(rule, "oldPackageId")?;
    let name = text(rule, "newName")?;
    Some(Replacement {
        mod_id: old.to_lowercase(),
        replacement_id: text(rule, "newPackageId")
            .unwrap_or_default()
            .to_lowercase(),
        name: name.to_string(),
        remote_id: text(rule, "newWorkshopId").map(str::to_string),
    })
}

/// `rule[key]` as a non-empty string.
fn text<'a>(rule: &'a Value, key: &str) -> Option<&'a str> {
    rule.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::{Compression, write::GzEncoder};

    use super::*;

    fn gzip(text: &str) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(text.as_bytes()).unwrap();
        encoder.finish().unwrap()
    }

    const SAMPLE: &str = "\u{feff}{\"rules\": [
      {\"oldWorkshopId\": \"1\", \"oldPackageId\": \"Orion.Therapy\", \"newWorkshopId\": \"35\",
       \"newName\": \"Therapy (Continued)\", \"newPackageId\": \"Mlie.Therapy\", \"extra\": [1]},
      {\"oldPackageId\": \"\", \"newName\": \"No old id\", \"newPackageId\": \"A.B\"},
      {\"oldPackageId\": \"Old.NoSteam\", \"newName\": \"Local\", \"newPackageId\": \"New.Local\",
       \"newWorkshopId\": \"\"}
    ]}";

    #[test]
    fn maps_entries_lowercasing_package_ids() {
        let found = parse_replacements(&gzip(SAMPLE)).unwrap();
        assert_eq!(
            found,
            vec![
                Replacement {
                    mod_id: "orion.therapy".into(),
                    replacement_id: "mlie.therapy".into(),
                    name: "Therapy (Continued)".into(),
                    remote_id: Some("35".into()),
                },
                Replacement {
                    mod_id: "old.nosteam".into(),
                    replacement_id: "new.local".into(),
                    name: "Local".into(),
                    remote_id: None,
                },
            ]
        );
    }

    #[test]
    fn rejects_input_that_is_not_gzip_or_not_the_database() {
        assert!(parse_replacements(b"{\"rules\": []}").is_err());
        assert!(parse_replacements(&gzip("{\"nope\": 1}")).is_err());
    }
}
