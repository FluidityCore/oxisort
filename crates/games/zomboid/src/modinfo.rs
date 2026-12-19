//! Parses `mod.info`, a `key=value` file with one key per line.
//!
//! Keys checked against the game's own reader (`ChooseGameInfo`, build 42.21).

use thiserror::Error;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModInfo {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub author: Option<String>,
    pub mod_version: Option<String>,
    pub url: Option<String>,
    /// First `poster=` line; a mod may list several.
    pub poster: Option<String>,
    pub require: Vec<String>,
    pub incompatible: Vec<String>,
    pub load_after: Vec<String>,
    pub load_before: Vec<String>,
    pub version_min: Option<String>,
    pub version_max: Option<String>,
    /// The mod's Java code, which ZombieBuddy loads.
    pub java_jar_file: Option<String>,
    /// Ids the mod had before (`renamedFromId`).
    pub renamed_from: Vec<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ModInfoError {
    #[error("mod.info has no id")]
    MissingId,
}

pub fn parse_mod_info(text: &str) -> Result<ModInfo, ModInfoError> {
    let mut info = ModInfo::default();
    let lines = text.trim_start_matches('\u{feff}').lines();
    for (key, value) in lines.filter_map(|line| line.split_once('=')) {
        apply(&mut info, key.trim(), value.trim());
    }
    if info.id.is_empty() {
        return Err(ModInfoError::MissingId);
    }
    Ok(info)
}

fn apply(info: &mut ModInfo, key: &str, value: &str) {
    match key {
        "id" => info.id = value.into(),
        "name" => set(&mut info.name, value),
        "description" => set(&mut info.description, value),
        "author" => set(&mut info.author, value),
        "modversion" => set(&mut info.mod_version, value),
        "url" => set(&mut info.url, value),
        "poster" if info.poster.is_none() => set(&mut info.poster, value),
        "require" => info.require = id_list(value),
        "incompatible" => info.incompatible = id_list(value),
        "loadModAfter" => info.load_after = id_list(value),
        "loadModBefore" => info.load_before = id_list(value),
        "versionMin" => set(&mut info.version_min, value),
        "versionMax" => set(&mut info.version_max, value),
        "javaJarFile" => set(&mut info.java_jar_file, value),
        "renamedFromId" => info.renamed_from = id_list(value),
        _ => {}
    }
}

fn set(field: &mut Option<String>, value: &str) {
    *field = Some(value.to_string()).filter(|v| !v.is_empty());
}

/// Comma-separated ids. Build 42 mods often write `\ModId`; the backslash
/// is not part of the id.
fn id_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|id| id.trim().trim_start_matches('\\').trim())
        .filter(|id| !id.is_empty())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_known_key() {
        let text = "\u{feff}name=Test Mod A\nid=TestModA\nauthor=Tester\nmodversion=1.2\n\
            url=https://example.com\nposter=poster.png\nposter=poster2.png\n\
            require=\\TestLib, \\TestCore\nincompatible=TestBad\nloadModAfter=TestLib\n\
            loadModBefore=TestLast\nversionMin=42.0.0\nversionMax=42.99.0\n\
            javaJarFile=media/java/client/Test.jar\ndescription=Fake mod = for tests\npack=ignored\n\
            renamedFromId=TestOldA, \\TestOldB\n";
        let info = parse_mod_info(text).expect("valid mod.info");
        assert_eq!(info.id, "TestModA");
        assert_eq!(info.name.as_deref(), Some("Test Mod A"));
        assert_eq!(info.poster.as_deref(), Some("poster.png"));
        assert_eq!(info.require, ["TestLib", "TestCore"]);
        assert_eq!(info.incompatible, ["TestBad"]);
        assert_eq!(info.load_after, ["TestLib"]);
        assert_eq!(info.load_before, ["TestLast"]);
        assert_eq!(info.version_min.as_deref(), Some("42.0.0"));
        assert_eq!(
            info.java_jar_file.as_deref(),
            Some("media/java/client/Test.jar")
        );
        assert_eq!(info.description.as_deref(), Some("Fake mod = for tests"));
        assert_eq!(info.renamed_from, ["TestOldA", "TestOldB"]);
    }

    #[test]
    fn handles_crlf_and_blank_values() {
        let info = parse_mod_info("id=TestB\r\nname=\r\nrequire=,\r\n").expect("valid");
        assert_eq!(info.id, "TestB");
        assert_eq!(info.name, None);
        assert!(info.require.is_empty());
    }

    #[test]
    fn missing_id_is_an_error() {
        assert_eq!(parse_mod_info("name=No Id\n"), Err(ModInfoError::MissingId));
    }
}
