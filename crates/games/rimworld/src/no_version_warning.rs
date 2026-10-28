//! Reads the No Version Warning list (MIT):
//! https://github.com/emipa606/NoVersionWarning
//!
//! Mods reported to work on the current game version although they don't
//! declare it. The repository keeps one `ModIdsToFix.xml` per game version;
//! the URL points at the newest one that has entries.
//!
//! Format: `<ModIdsToFix><li>packageId</li>…</ModIdsToFix>`, with comments
//! naming each mod.

use roxmltree::Document;

pub const NO_VERSION_WARNING_URL: &str =
    "https://raw.githubusercontent.com/emipa606/NoVersionWarning/main/1.6/ModIdsToFix.xml";

/// Parses the list. Ids are lowercased, like everywhere else in RimWorld.
// Adapted from RimSort app/models/metadata/metadata_mediator.py (GPL-3.0).
pub fn parse_no_version_warning(bytes: &[u8]) -> Result<Vec<String>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let document = Document::parse(text).map_err(|error| error.to_string())?;
    let root = document.root_element();
    if root.tag_name().name() != "ModIdsToFix" {
        return Err("missing <ModIdsToFix> element".into());
    }
    Ok(root
        .children()
        .filter(|node| node.has_tag_name("li"))
        .filter_map(|node| node.text())
        .map(|id| id.trim().to_lowercase())
        .filter(|id| !id.is_empty())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>
<ModIdsToFix>
  <!-- Baby muffalo is Muffalump -->
  <li>Baby.Muffalump</li>
  <li>  zilla.fertility </li>
  <li></li>
  <li>Scorpio.OptimizationLeathers</li>
</ModIdsToFix>";

    #[test]
    fn lists_the_ids_lowercased_and_skips_comments_and_empty_entries() {
        assert_eq!(
            parse_no_version_warning(SAMPLE.as_bytes()).unwrap(),
            [
                "baby.muffalump",
                "zilla.fertility",
                "scorpio.optimizationleathers"
            ]
        );
    }

    #[test]
    fn an_empty_list_is_valid() {
        let empty = "<ModIdsToFix>\n</ModIdsToFix>";
        assert!(
            parse_no_version_warning(empty.as_bytes())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn rejects_input_that_is_not_the_list() {
        assert!(parse_no_version_warning(b"<Other><li>a.b</li></Other>").is_err());
        assert!(parse_no_version_warning(b"not xml").is_err());
        assert!(parse_no_version_warning(&[0xff, 0xfe]).is_err());
    }
}
