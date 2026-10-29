//! Reads the startup impact report the "Loading Progress" mod saves next to
//! the game's `Config` folder: how long each mod took to load.
//!
//! Format (written by RimWorld's Scribe, timings in milliseconds):
//! `<StartupImpactSession><sessionData><mods><li><modPackageId>…</modPackageId>
//! <totalImpact>…</totalImpact></li>…</mods></sessionData></StartupImpactSession>`.
//! Scribe leaves out values equal to the default, so a mod without
//! `totalImpact` took no time. Entries from older versions of the mod have no
//! `modPackageId` and can't be told apart by id, so they are skipped.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use roxmltree::{Document, Node};

const FILE_NAME: &str = "StartupImpactData.xml";

/// Where the report lives: next to the `Config` folder.
// Adapted from RimSort app/utils/startup_impact.py (GPL-3.0).
pub fn report_path(config_dir: &Path) -> Option<PathBuf> {
    Some(config_dir.parent()?.join(FILE_NAME))
}

/// Milliseconds each mod took to load, by lowercased package id. Empty when
/// the report is missing or unreadable.
pub fn load_times(config_dir: Option<&Path>) -> HashMap<String, u64> {
    config_dir
        .and_then(report_path)
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| parse_load_times(&bytes).ok())
        .unwrap_or_default()
}

// Adapted from RimSort app/utils/startup_impact.py (GPL-3.0).
fn parse_load_times(bytes: &[u8]) -> Result<HashMap<String, u64>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let document = Document::parse(text).map_err(|error| error.to_string())?;
    let root = document.root_element();
    if root.tag_name().name() != "StartupImpactSession" {
        return Err("missing <StartupImpactSession> element".into());
    }
    let mods = child(child(Some(root), "sessionData"), "mods");
    Ok(mods
        .into_iter()
        .flat_map(|node| node.children())
        .filter(|node| node.has_tag_name("li"))
        .filter_map(entry)
        .collect())
}

fn entry(node: Node) -> Option<(String, u64)> {
    let id = text_of(node, "modPackageId")?.to_lowercase();
    let id = id.strip_suffix("_steam").unwrap_or(&id);
    let millis = text_of(node, "totalImpact")
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
        .map_or(0, |value| value.round() as u64);
    (!id.is_empty()).then(|| (id.to_string(), millis))
}

fn child<'a, 'input>(node: Option<Node<'a, 'input>>, name: &str) -> Option<Node<'a, 'input>> {
    node?.children().find(|child| child.has_tag_name(name))
}

fn text_of<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    let text = child(Some(node), name)?.text()?.trim();
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    const SAMPLE: &str = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>
<StartupImpactSession>
  <sessionData>
    <loadingTime>42500.5</loadingTime>
    <mods>
      <li>
        <modName>Core</modName>
        <modPackageId>Ludeon.RimWorld</modPackageId>
        <totalImpact>1230.5</totalImpact>
      </li>
      <li>
        <modName>Fast</modName>
        <modPackageId>Test.Mod.A_steam</modPackageId>
        <totalImpact>12.2</totalImpact>
      </li>
      <li>
        <modName>Free</modName>
        <modPackageId>test.mod.free</modPackageId>
      </li>
      <li>
        <modName>Old report entry</modName>
        <totalImpact>900</totalImpact>
      </li>
    </mods>
  </sessionData>
</StartupImpactSession>";

    #[test]
    fn reads_milliseconds_by_lowercased_id() {
        let times = parse_load_times(SAMPLE.as_bytes()).unwrap();
        assert_eq!(times.len(), 3);
        assert_eq!(times["ludeon.rimworld"], 1231);
        assert_eq!(times["test.mod.a"], 12);
        assert_eq!(times["test.mod.free"], 0);
    }

    #[test]
    fn rejects_other_documents() {
        assert!(parse_load_times(b"<Other/>").is_err());
        assert!(parse_load_times(b"not xml").is_err());
    }

    #[test]
    fn a_report_without_mods_is_empty() {
        let times = parse_load_times(b"<StartupImpactSession/>").unwrap();
        assert!(times.is_empty());
    }

    #[test]
    fn the_report_is_next_to_the_config_folder() {
        let dir = TempDir::new("startup-impact");
        dir.write("StartupImpactData.xml", SAMPLE);
        let config = dir.path().join("Config");
        assert_eq!(load_times(Some(&config)).len(), 3);
    }

    #[test]
    fn a_missing_or_broken_report_is_empty() {
        let dir = TempDir::new("startup-impact-broken");
        let config = dir.path().join("Config");
        assert!(load_times(Some(&config)).is_empty());
        dir.write(
            "StartupImpactData.xml",
            "<StartupImpactSession><sessionData>",
        );
        assert!(load_times(Some(&config)).is_empty());
        assert!(load_times(None).is_empty());
    }
}
